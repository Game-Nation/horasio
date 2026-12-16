//! "Staging packets does not allocate" -- as an assertion.
//!
//! `net_stage` collects a tick's worth of outbound frames into one buffer so
//! they can be written with one call. The reason it exists is that per-packet
//! writes mean per-packet allocations on the Java side; a Rust replacement that
//! allocated per packet would have the same cost with more moving parts.
//!
//! So this file measures the whole cycle -- `begin_tick`, several `stage`,
//! `bytes` -- across many ticks, and asserts the allocator is never asked.
//!
//! # `begin_tick` is the interesting call, and it is why this test exists
//!
//! `begin_tick` does `buf.clear()` then `buf.resize(capacity, 0)`. That looks
//! like it might reallocate, and in a naive reading it would be the obvious
//! suspect for per-tick garbage. `clear()` keeps the capacity, and `resize` to
//! the length it already had writes no new memory, so the pair is free -- but
//! "it is free" is exactly the kind of claim this project has been wrong about
//! before. So it is measured, not argued.
//!
//! # The counter has a negative control
//!
//! Three tests in this project passed while being unable to fail.
//! `the_counter_actually_counts` guards the zero below, and the counter is
//! per-thread because `cargo test` runs tests in parallel.
//!
//! Run: `cargo test -p oxihybrid-net-stage --test no_alloc`

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static WATCHING: Cell<bool> = const { Cell::new(false) };
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
}

#[inline]
fn count_one() {
    let _ = WATCHING.try_with(|w| {
        if w.get() {
            let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        }
    });
}

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count_one();
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        count_one();
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn count_allocs<F: FnOnce()>(f: F) -> usize {
    ALLOCS.with(|a| a.set(0));
    WATCHING.with(|w| w.set(true));
    f();
    WATCHING.with(|w| w.set(false));
    ALLOCS.with(|a| a.get())
}

use oxihybrid_net_stage::PacketSink;

// ---------------------------------------------------------------------------

/// The claim: a full tick of staging, repeated, does not touch the allocator.
#[test]
fn a_full_tick_of_staging_allocates_nothing() {
    const CAPACITY: usize = 64 * 1024;
    const PACKETS: usize = 40;
    const TICKS: usize = 2_000;

    // Allocated outside the measurement: the stage's own buffer, and the
    // payload the caller frames from. In a server both live across ticks.
    let mut stage = PacketSink::new(CAPACITY);
    let payload = vec![0xABu8; 64];

    // One warm tick so the first call is not counted -- it is the one that may
    // legitimately touch lazy internals.
    stage.begin_tick();
    for _ in 0..PACKETS {
        assert!(stage.stage(&payload).is_ok());
    }
    let _ = stage.bytes();
    let cap = stage.capacity();

    let allocs = count_allocs(|| {
        for _ in 0..TICKS {
            stage.begin_tick();
            for _ in 0..PACKETS {
                let at = stage.stage(&payload);
                std::hint::black_box(at);
            }
            std::hint::black_box(stage.bytes().len());
        }
    });

    assert_eq!(
        allocs, 0,
        "{TICKS} ticks of staging allocated {allocs} times; this exists so a \
         tick's packets are framed without per-packet allocation, and an \
         allocating frame is the cost it was written to remove"
    );
    assert_eq!(stage.capacity(), cap, "capacity changed under fixed load");
}

/// The counter must be able to see allocations at all.
#[test]
fn the_counter_actually_counts() {
    let allocs = count_allocs(|| {
        let mut v: Vec<Vec<u8>> = Vec::new();
        for _ in 0..100 {
            v.push(vec![0u8; 64]);
        }
        std::hint::black_box(&v);
    });
    assert!(allocs >= 100, "counter saw only {allocs} of 100 allocations");
}

/// The negative control: the shape the Java side would use if it framed each
/// packet into a fresh array -- which is what this kernel replaces.
#[test]
fn the_fresh_buffer_shape_allocates() {
    const TICKS: usize = 100;

    let payload = vec![0xABu8; 64];

    let allocs = count_allocs(|| {
        for _ in 0..TICKS {
            // A new Vec per tick, the naive caller's shape.
            let mut fresh: Vec<u8> = Vec::with_capacity(64 * 1024);
            for _ in 0..40 {
                fresh.extend_from_slice(&(payload.len() as u32).to_le_bytes());
                fresh.extend_from_slice(&payload);
                fresh.push(0);
            }
            std::hint::black_box(&fresh);
        }
    });

    assert!(
        allocs >= TICKS,
        "expected at least {TICKS} allocations, saw {allocs}"
    );
}

/// A tick that stages nothing, and a tick that overflows, must both be free.
/// The overflow path is a `Result::Err` and an error path that allocated would
/// be a garbage source of its own.
#[test]
fn the_empty_and_overflow_paths_do_not_allocate() {
    let mut stage = PacketSink::new(256);
    let big = vec![0u8; 512];

    // Establish that the overflow really overflows, outside the measurement.
    stage.begin_tick();
    assert!(stage.stage(&big).is_err());

    let allocs = count_allocs(|| {
        for _ in 0..1_000 {
            stage.begin_tick();
            std::hint::black_box(stage.bytes().len());
            std::hint::black_box(stage.stage(&big).is_err());
        }
    });

    assert_eq!(
        allocs, 0,
        "the empty and overflow paths allocated {allocs} times"
    );
}
