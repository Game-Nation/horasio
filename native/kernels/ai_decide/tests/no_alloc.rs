//! The claim "the AI decision generates no garbage" as an assertion.
//!
//! `decide_all` is a pure loop over caller-owned slices — steady state must
//! touch the allocator **zero** times across ten thousand batch passes.
//! The negative control (a fresh `Vec` per pass) proves the counter can see
//! an allocation, so the "zero" above means something.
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

use oxihybrid_ai_decide::decide_all;

const PASSES: usize = 10_000;
const ENTITIES: usize = 200;

/// Steady state: the batch buffers are allocated once, outside the
/// measurement; the decision loop itself allocates nothing.
#[test]
fn a_warm_batch_allocates_nothing() {
    // Everything that allocates happens outside the measurement.
    let dist2: Vec<i32> = (0..ENTITIES).map(|i| (i * 97) as i32).collect();
    let flags: Vec<u8> = (0..ENTITIES).map(|i| (i % 5) as u8).collect();
    let ids: Vec<i32> = (0..ENTITIES).map(|i| i as i32).collect();
    let mut out = vec![0u8; ENTITIES];

    // One warm-up pass, so lazy internals are not counted.
    assert_eq!(decide_all(&dist2, &flags, &ids, 0, &mut out), oxihybrid_ai_decide::OK);

    let allocs = count_allocs(|| {
        for t in 0..PASSES as i64 {
            let rc = decide_all(&dist2, &flags, &ids, t, &mut out);
            std::hint::black_box(rc);
            let first = out[0];
            std::hint::black_box(first);
        }
    });

    assert_eq!(
        allocs, 0,
        "{PASSES} batch passes allocated {allocs} times; the decision is a \
         pure loop over caller-owned slices, so something started allocating"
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

/// The negative control: a fresh output buffer per pass, the shape a
/// careless caller uses. This must allocate.
#[test]
fn a_fresh_vec_per_pass_allocates() {
    let allocs = count_allocs(|| {
        for t in 0..100i64 {
            let dist2 = vec![0i32; ENTITIES];
            let flags = vec![0u8; ENTITIES];
            let ids = vec![0i32; ENTITIES];
            let mut out = vec![0u8; ENTITIES];
            let _ = decide_all(&dist2, &flags, &ids, t, &mut out);
            std::hint::black_box(&out);
        }
    });
    assert!(allocs >= 100, "counter saw only {allocs} of 100 allocations");
}
