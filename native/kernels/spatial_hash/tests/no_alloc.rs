//! "It generates no garbage" -- as an assertion, for the kernel that matters most.
//!
//! The owner's requirement is not "use Rust", it is "nothing should reach the
//! collector on the tick path". A comment saying a kernel does not allocate is
//! worth nothing: it is true on the day it is written and false two commits
//! later, and the failure mode is invisible -- the server just gets slower as
//! the heap fills.
//!
//! `spatial_hash` is the one to prove this on, because it is the kernel that
//! actually reduces work: on a realistic mob pen it rejects 85.9% of pair
//! tests (see the crate docs). Those 85.9% are the difference between a server
//! that holds 60 TPS with 200 mobs and one that does not. If this kernel
//! allocated per call, it would trade a CPU win for a GC cost, and the trade
//! would be invisible until a player complained.
//!
//! # The counter has a negative control, and that is the whole point
//!
//! A test that asserts `allocs == 0` proves nothing unless the same counter can
//! be shown to see a non-zero number. The previous rounds of this project
//! produced three tests that "passed" while being unable to fail. So:
//!   * `a_warm_call_allocates_nothing`  -- asserts zero, on a warmed scratch;
//!   * `the_counter_actually_counts`    -- asserts the counter sees real work;
//!   * `the_unscratch_shape_allocates`  -- the Java caller's shape, which must
//!                                         allocate, so zero is not the only
//!                                         number this file can produce.
//!
//! # Per-thread, because `cargo test` is multi-threaded
//!
//! A global counter charges one test's allocations to another test's window.
//! That produced "1 passed, 4 failed" in CI on the `afk_idle` version of this
//! file, every failure reporting a number that belonged somewhere else. The
//! counter below is thread-local for that reason, and the comment in
//! `afk_idle/tests/no_alloc.rs` explains the full history.
//!
//! Run: `cargo test -p oxihybrid-spatial-hash --test no_alloc`

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    /// Set while this thread is measuring.
    static WATCHING: Cell<bool> = const { Cell::new(false) };
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
}

/// Count one allocation on the current thread, if it is measuring.
///
/// `try_with`, not `with`: during thread teardown the thread-local is gone and
/// `with` would panic -- inside the allocator, which is an abort.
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

use oxihybrid_spatial_hash::{brute_force_pairs, hashed_pairs, CellSize, HashedScratch};

/// Build `n` boxes at 0.6 x 1.8 x 0.6, packed at `spacing` blocks apart, the
/// way a mob pen actually looks. Same layout the crate's parity tests use, so a
/// change in the geometry shows up in both files rather than in one.
fn pen(n: usize, spacing: f64) -> Vec<f64> {
    let mut v = Vec::with_capacity(n * 6);
    for i in 0..n {
        let x = (i % 20) as f64 * spacing;
        let z = (i / 20) as f64 * spacing;
        v.extend_from_slice(&[x, 0.0, z, x + 0.6, 1.8, z + 0.6]);
    }
    v
}

/// The cell size used throughout: the largest extent of a player box on each
/// axis. Not a tuning knob here -- these tests are about allocation, and a fixed
/// size makes the measurements comparable across runs.
const CELLS: CellSize = CellSize { x: 0.6, y: 1.8, z: 0.6 };

// ---------------------------------------------------------------------------

/// The claim, measured: a warm call over a preallocated scratch does not ask the
/// allocator for anything.
#[test]
fn a_warm_call_allocates_nothing() {
    const BOXES: usize = 200;
    const CALLS: usize = 2_000;

    let boxes = pen(BOXES, 0.5);
    let mut out = vec![0i32; BOXES * BOXES];
    let mut scratch = HashedScratch::new();

    // Everything that allocates happens outside the measurement: the input, the
    // output buffer, and the scratch's one growth. In a real server all three
    // are owned by the caller and live across ticks -- that is the whole design.
    assert!(scratch.ensure(BOXES));
    let warm = hashed_pairs(&boxes, &CELLS, &mut out, &mut scratch);
    assert!(warm >= 0, "warm-up call failed with {warm}");
    let warm_cap = scratch.capacity_boxes();

    let allocs = count_allocs(|| {
        for _ in 0..CALLS {
            let n = hashed_pairs(&boxes, &CELLS, &mut out, &mut scratch);
            std::hint::black_box(n);
        }
    });

    assert_eq!(
        allocs, 0,
        "{CALLS} hashed_pairs calls allocated {allocs} times; the scratch is \
         supposed to be reused across ticks, so something in the call path \
         started allocating -- which means the collector is now paying for a \
         kernel that exists to save CPU"
    );
    assert_eq!(
        scratch.capacity_boxes(),
        warm_cap,
        "capacity changed under a fixed box count, so a buffer is being resized \
         per call rather than once"
    );
}

/// The counter must be able to see allocations at all. Without this, the test
/// above would pass on a broken counter -- which is exactly how three tests in
/// this project passed while being unable to fail.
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

/// The negative control: the shape a caller that does NOT reuse its scratch
/// would take, rebuilt per call. It must allocate, so that "zero" above is a
/// result and not the only thing this counter can say.
#[test]
fn the_unscratch_shape_allocates() {
    const CALLS: usize = 100;

    let boxes = pen(200, 0.5);

    let allocs = count_allocs(|| {
        for _ in 0..CALLS {
            let mut out = vec![0i32; 200 * 200];
            let mut scratch = HashedScratch::new();
            let _ = scratch.ensure(200);
            let n = hashed_pairs(&boxes, &CELLS, &mut out, &mut scratch);
            std::hint::black_box(n);
        }
    });

    // Two allocations per call (out, and the scratch's two vectors -- at least
    // one, so the bar is "at least one per call").
    assert!(
        allocs >= CALLS,
        "expected at least {CALLS} allocations, saw {allocs}"
    );
}

/// A smaller snapshot must reuse the same buffers: shrinking is not a way a
/// buffer gets "freed", and it must not be a way one gets reallocated either.
#[test]
fn a_smaller_snapshot_does_not_allocate_or_shrink() {
    let boxes = pen(200, 0.5);
    let mut out = vec![0i32; 200 * 200];
    let mut scratch = HashedScratch::new();
    assert!(scratch.ensure(200));
    let cap = scratch.capacity_boxes();

    let allocs = count_allocs(|| {
        for n in [0usize, 1, 5, 17, 64, 100, 200] {
            let slice = &boxes[..n * 6];
            let r = hashed_pairs(slice, &CELLS, &mut out, &mut scratch);
            std::hint::black_box(r);
        }
    });

    assert_eq!(allocs, 0, "varying the snapshot size allocated {allocs} times");
    assert_eq!(scratch.capacity_boxes(), cap, "capacity changed");
}

/// The reference implementation is what "the hash did not change the answer"
/// is measured against, so it runs on the same tick budget and must be
/// allocation-free too -- otherwise the ORACLE is the thing adding garbage and
/// a mismatch would be blamed on the hash.
#[test]
fn the_oracle_allocates_nothing() {
    const BOXES: usize = 200;
    const CALLS: usize = 500;

    let boxes = pen(BOXES, 0.5);
    let mut out = vec![0i32; BOXES * BOXES];

    let warm = brute_force_pairs(&boxes, &mut out);
    assert!(warm >= 0, "warm-up oracle call failed with {warm}");

    let allocs = count_allocs(|| {
        for _ in 0..CALLS {
            let n = brute_force_pairs(&boxes, &mut out);
            std::hint::black_box(n);
        }
    });

    assert_eq!(
        allocs, 0,
        "the oracle allocated {allocs} times in {CALLS} calls; an oracle that \
         allocates is an oracle whose cost is charged to the feature it judges"
    );
}
