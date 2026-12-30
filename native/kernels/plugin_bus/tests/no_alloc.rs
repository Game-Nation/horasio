//! The claim "the plugin bus dispatch generates no garbage" as an
//! assertion.
//!
//! The flat slot rebuild DOES allocate (the `Vec<PluginSlot>`) — that is a
//! deliberate, documented cost of the flat JNI surface. The measured window
//! is therefore the DISPATCH over a REBUILT table, proving the per-pass
//! work itself touches nothing; the rebuild allocation is booked once per
//! call, not per event, and the control below proves the counter sees it.
//!
//! THREADS: the counter is `thread_local!` because `cargo test` runs tests
//! in parallel and a global counter charges one test's work to another's
//! window (this is how "1 passed, 4 failed" happened before).
//!
//! Run: `cargo test --test no_alloc`

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static WATCHING: Cell<bool> = const { Cell::new(false) };
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
    static FREES: Cell<usize> = const { Cell::new(0) };
}

#[inline]
fn count_one(cell: &'static std::thread::LocalKey<Cell<usize>>) {
    let _ = WATCHING.try_with(|w| {
        if w.get() {
            let _ = cell.try_with(|c| c.set(c.get() + 1));
        }
    });
}

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count_one(&ALLOCS);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        count_one(&FREES);
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        count_one(&ALLOCS);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn count_allocs<F: FnOnce()>(f: F) -> usize {
    ALLOCS.with(|a| a.set(0));
    FREES.with(|f_| f_.set(0));
    WATCHING.with(|w| w.set(true));
    f();
    WATCHING.with(|w| w.set(false));
    ALLOCS.with(|a| a.get())
}

use oxihybrid_plugin_bus::{dispatch, tick_reset, EventIn, PluginSlot};

const PASSES: usize = 10_000;
const PLUGINS: usize = 64;

/// Steady state: one slot table allocated OUTSIDE the measurement; ten
/// thousand dispatch passes touch the allocator zero times.
#[test]
fn a_warm_dispatch_allocates_nothing() {
    // Everything that allocates happens outside the measurement.
    let mut slots: Vec<PluginSlot> = (0..PLUGINS)
        .map(|i| PluginSlot {
            abi: 1,
            disabled: i % 11 == 0,
            ..Default::default()
        })
        .collect();
    let event = EventIn {
        kind: 1,
        flags: oxihybrid_plugin_bus::EV_CANCELABLE,
    };
    let elapsed = vec![0.25f32; PLUGINS];
    let mut cancelled = vec![0u8; PLUGINS];
    let mut out = vec![0u8; PLUGINS];

    // One warm-up pass, so lazy internals are not counted.
    assert_eq!(dispatch(&mut slots, &event, &elapsed, &mut cancelled, &mut out), oxihybrid_plugin_bus::OK);

    let allocs = count_allocs(|| {
        for _ in 0..PASSES {
            tick_reset(&mut slots);
            let rc = dispatch(&mut slots, &event, &elapsed, &mut cancelled, &mut out);
            std::hint::black_box(rc);
            let last = out[PLUGINS - 1];
            std::hint::black_box(last);
        }
    });

    assert_eq!(
        allocs, 0,
        "{PASSES} dispatch passes allocated {allocs} times; the dispatch is a \
         loop over caller-owned tables, so something started allocating"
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

/// The negative control: a fresh slot table per pass — exactly what the JNI
/// rebuild does once per call — must allocate.
#[test]
fn a_fresh_table_per_pass_allocates() {
    let allocs = count_allocs(|| {
        for _ in 0..100 {
            let mut slots: Vec<PluginSlot> = (0..PLUGINS)
                .map(|i| PluginSlot {
                    abi: 1,
                    disabled: false,
                    ..Default::default()
                })
                .collect();
            let event = EventIn::default();
            let elapsed = vec![0.0f32; PLUGINS];
            let mut cancelled = vec![0u8; PLUGINS];
            let mut out = vec![0u8; PLUGINS];
            let _ = dispatch(&mut slots, &event, &elapsed, &mut cancelled, &mut out);
            std::hint::black_box(&out);
        }
    });
    assert!(allocs >= 100, "counter saw only {allocs} of 100 allocations");
}
