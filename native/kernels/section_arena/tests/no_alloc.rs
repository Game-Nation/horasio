//! The claim "the section arena generates no garbage" as an assertion.
//!
//! The arena owns one slab (`with_capacity`); `put` writes into it and
//! reuses freed slots through the free list, `get` borrows, `stats` writes
//! into a caller-owned buffer. Steady state -- release + put on the same
//! slot, forever -- must touch the allocator zero times.
//!
//! The negative control is the fresh-`Vec`-per-section shape the arena
//! replaces: it must allocate, or the counter is broken and the "zero"
//! above means nothing (the trap that let three tests pass without being
//! able to fail in earlier rounds).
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

use oxihybrid_section_arena::SectionArena;

const ROUNDS: usize = 10_000;
const SECTION_BYTES: usize = 2048;
const CAPACITY: usize = 64 * 1024;

/// Steady state: one arena, one slot, release + put forever. Nothing here
/// may reach the allocator: the slab and the slot list are sized up front
/// and the free list hands the same slot back.
#[test]
fn a_warm_release_put_cycle_allocates_nothing() {
    // Everything that allocates happens outside the measurement: the arena
    // (slab + slot list) and the section contents.
    let mut arena = SectionArena::with_capacity(CAPACITY).expect("arena fits");
    let data = vec![7u8; SECTION_BYTES];
    let id = arena.put(&data).expect("empty arena accepts the section");

    // One warm-up release/put cycle outside the measurement: the first
    // release grows the free list (capacity 0 -> 1) and that is lazy
    // first-touch, not steady state. After this cycle the free list holds
    // and reuses its slot forever.
    assert!(arena.release(id));
    assert_eq!(arena.put(&data).expect("released slot is reusable"), id);

    let allocs = count_allocs(|| {
        for _ in 0..ROUNDS {
            assert!(arena.release(id));
            let got = arena.put(&data).expect("released slot is reusable");
            assert_eq!(got, id, "the free list must hand the same slot back");
            // The reclaim path is part of the steady state: `put` never
            // recycles dead bytes on its own (by design -- released bytes
            // stay until compaction), so a cycle that skips compact would
            // grow the slab forever. compact itself is a pure copy pass.
            let moved = arena.compact();
            std::hint::black_box(moved);
            let borrowed = arena.get(id).expect("live slot reads back");
            assert_eq!(borrowed.len(), SECTION_BYTES);
            let mut stats = [0i32; 8];
            assert!(arena.stats(&mut stats));
            let cap = arena.capacity_bytes();
            std::hint::black_box(cap);
        }
    });

    assert_eq!(
        allocs, 0,
        "{ROUNDS} release/put/compact cycles allocated {allocs} times; the \
         arena reuses its slab, so something started allocating"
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

/// The negative control: the shape the arena replaces -- a fresh owned copy
/// per section. This must allocate.
#[test]
fn a_fresh_copy_per_section_allocates() {
    let allocs = count_allocs(|| {
        for _ in 0..100 {
            let copy = vec![7u8; SECTION_BYTES];
            std::hint::black_box(&copy);
        }
    });
    assert!(allocs >= 100, "counter saw only {allocs} of 100 allocations");
}
