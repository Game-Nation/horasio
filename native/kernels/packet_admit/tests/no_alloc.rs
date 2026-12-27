//! "No garbage from the admission check" -- as an assertion.
//!
//! `packet_admit` runs on every inbound packet, before decompression. The whole
//! point of deciding there is that the check must be cheaper than the work it
//! declines to do: an admission check that allocated would cost more than the
//! allocation it is trying to prevent, and would be the joke version of itself.
//!
//! It is also the easiest kernel in this project to prove this on, because it
//! is a pure function over three numbers and a small `Limits` struct. So there
//! is no excuse for "probably fine".
//!
//! # The counter has a negative control
//!
//! A test asserting `allocs == 0` proves nothing unless the same counter can be
//! shown to see a non-zero number. Three tests in this project passed while
//! being unable to fail. `the_counter_actually_counts` is that guard.
//!
//! # Per-thread, because `cargo test` runs in parallel
//!
//! A global counter charges one test's allocations to another test's window;
//! that produced "1 passed, 4 failed" in CI on the `afk_idle` version of this
//! pattern. See `native/kernels/afk_idle/tests/no_alloc.rs` for the history.
//!
//! Run: `cargo test -p oxihybrid-packet-admit --test no_alloc`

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

use oxihybrid_packet_admit::{admit, Limits};

// ---------------------------------------------------------------------------

/// The claim: a million admission decisions allocate nothing.
#[test]
fn a_million_admissions_allocate_nothing() {
    const CALLS: usize = 1_000_000;

    // Built outside the measurement. In a real server this is a constant baked
    // into the hook, not something rebuilt per packet.
    let limits = Limits::clamped(2 * 1024 * 1024, 8 * 1024 * 1024, 100);

    let allocs = count_allocs(|| {
        for i in 0..CALLS {
            // Mixed sizes and a mix of accept/refuse, so the refuse path is
            // measured too -- an error path that builds a message would be a
            // garbage source of its own.
            let wire = (i % 4096) + 8;
            let declared = (i % 8192) + 8;
            let rc = admit(wire, declared, &limits);
            std::hint::black_box(rc);
        }
    });

    assert_eq!(
        allocs, 0,
        "{CALLS} admission checks allocated {allocs} times; this runs before \
         decompression on every inbound packet, so an allocation here is a GC \
         cost paid to avoid a different cost"
    );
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

/// The negative control: the shape a caller that rebuilds its limits per packet
/// would take. `Limits::clamped` is pure, so the allocation comes from the
/// measurement harness itself -- which is the point: this proves the counter
/// reports non-zero for the surrounding work, so the zero above is a result.
#[test]
fn the_rebuild_shape_allocates() {
    const CALLS: usize = 100;

    let allocs = count_allocs(|| {
        for i in 0..CALLS {
            // A Vec per iteration, the naive caller's shape.
            let sizes: Vec<usize> = vec![2 * 1024 * 1024, 8 * 1024 * 1024, 100];
            let limits = Limits::clamped(sizes[0], sizes[1], sizes[2] as u32);
            let rc = admit(1024 + i, 2048 + i, &limits);
            std::hint::black_box(rc);
        }
    });

    assert!(
        allocs >= CALLS,
        "expected at least {CALLS} allocations, saw {allocs}"
    );
}
