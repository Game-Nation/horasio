//! The claim "the light grid generates no garbage" as an assertion.
//!
//! A `LightGrid` owns its buffers; `add_light`, `set_opaque`, `level`,
//! `sum`, `reset`, `pending`, `index` and `neighbours` compute in place.
//! Steady state -- a grid reused across many updates -- must touch the
//! allocator zero times. Counted on a per-thread allocator shim with a
//! negative control (a fresh grid per update, the shape a careless caller
//! uses).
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

use oxihybrid_light_pool::{index, neighbours, LightGrid};

const UPDATES: usize = 10_000;

/// Steady state: one grid, reused across many light updates. Nothing in the
/// update path may reach the allocator.
#[test]
fn a_warm_grid_update_allocates_nothing() {
    // Everything that allocates happens outside the measurement: the grid
    // itself (its internal buffers) and the coordinate work.
    let mut grid = LightGrid::new();
    let i0 = index(8, 8, 8);
    grid.add_light(8, 8, 8, 15);
    grid.set_opaque(index(0, 0, 0));

    let allocs = count_allocs(|| {
        for t in 0..UPDATES {
            let level = grid.level(i0);
            std::hint::black_box(level);
            grid.set_opaque(index(t % 16, (t / 16) % 16, (t / 256) % 16));
            let _ = grid.reset();
            grid.add_light(8, 8, 8, (t % 15 + 1) as u8);
            let sum = grid.sum();
            std::hint::black_box(sum);
            let p = grid.pending();
            std::hint::black_box(p);
            let n = neighbours(i0);
            std::hint::black_box(n);
        }
    });

    assert_eq!(
        allocs, 0,
        "{UPDATES} grid updates allocated {allocs} times; the grid reuses \
         its buffers, so something started allocating"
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

/// The negative control: a fresh grid per update, the shape a careless
/// caller uses. This must allocate.
#[test]
fn a_fresh_grid_per_update_allocates() {
    let allocs = count_allocs(|| {
        for _ in 0..100 {
            let mut g = LightGrid::new();
            g.add_light(1, 2, 3, 14);
            std::hint::black_box(&g);
        }
    });
    assert!(allocs >= 100, "counter saw only {allocs} of 100 allocations");
}
