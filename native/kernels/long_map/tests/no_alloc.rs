//! "No garbage from the map on the tick path" -- as an assertion.
//!
//! `long_map` is the replacement for the object-keyed maps that make the
//! collector work: every `Map<Long, Something>` in a tick path boxes its keys,
//! and a boxed key is one small object per lookup to allocate and one more for
//! the collector to walk. A flat array of `i64` has neither cost.
//!
//! That argument is only true if the map does not allocate after construction.
//! This file makes that an assertion instead of a paragraph: a warmed map,
//! hammered with a realistic mix of hits, misses and overwrites, must ask the
//! allocator for nothing.
//!
//! # Known limit, stated rather than hidden
//!
//! `put` can grow, and growth allocates. That is legitimate and unavoidable for
//! an open-addressed table -- but it means this test must fill the map BEFORE
//! the measurement, and its assertion is about a steady-state map. A caller
//! that puts unbounded distinct keys per tick will allocate, and this test does
//! not claim otherwise. `a_put_after_growth_allocates_nothing` is the one that
//! covers the steady case.
//!
//! # The counter has a negative control
//!
//! Three tests in this project passed while being unable to fail, so
//! `the_counter_actually_counts` guards the zero below. The counter is
//! per-thread because `cargo test` runs tests in parallel and a global counter
//! charges one test's allocations to another's window.
//!
//! Run: `cargo test -p oxihybrid-long-map --test no_alloc`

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

use oxihybrid_long_map::LongMap;

// ---------------------------------------------------------------------------

/// Steady state: get, put on existing keys, remove, and `get_many` -- the four
/// operations a tick actually performs -- allocate nothing.
#[test]
fn steady_state_operations_allocate_nothing() {
    const ENTRIES: i64 = 4_096;
    const ROUNDS: i64 = 20;

    // Everything that allocates happens here, before the measurement: the map's
    // slots, the caller's key buffer, the caller's output buffer. In a server
    // all three live across ticks.
    let mut map = LongMap::new(ENTRIES as usize);
    for k in 0..ENTRIES {
        assert!(map.put(k, k * 2).is_ok());
    }
    let keys: Vec<i64> = (0..ENTRIES).collect();
    let mut out = vec![0i64; ENTRIES as usize];

    let allocs = count_allocs(|| {
        for round in 0..ROUNDS {
            // Hits and misses together: a miss probes to an empty slot and must
            // not allocate either.
            for k in 0..ENTRIES {
                std::hint::black_box(map.get(k));
                std::hint::black_box(map.get(k + ENTRIES)); // miss
            }
            // Overwrite an existing key: no growth, no allocation.
            for k in 0..ENTRIES {
                let _ = map.put(k, k + round);
            }
            // The batch read, which is the JNI-shaped call.
            let n = map.get_many(&keys, &mut out);
            std::hint::black_box(n);
            // Remove then re-add, which is the shape that leaves tombstones --
            // and a tombstone path that allocated would be a slow leak.
            let _ = map.remove(round);
            let _ = map.put(round, round);
        }
    });

    assert_eq!(
        allocs, 0,
        "steady-state map operations allocated {allocs} times; this kernel \
         exists so lookups do not box, and an allocating lookup is the cost it \
         was written to remove"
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

/// The negative control: the Java shape this kernel replaces -- a boxed key per
/// lookup -- must allocate, so the zero above is a result and not the only
/// number this counter can produce.
#[test]
fn the_boxed_key_shape_allocates() {
    const LOOKUPS: usize = 100;

    let allocs = count_allocs(|| {
        for i in 0..LOOKUPS {
            // Box::new is what autoboxing does to a `Long` key.
            let key: Box<i64> = Box::new(i as i64);
            std::hint::black_box(*key);
        }
    });

    assert!(
        allocs >= LOOKUPS,
        "expected at least {LOOKUPS} allocations from boxed keys, saw {allocs}"
    );
}

/// Growth is allowed to allocate -- it is the one time the map must ask for
/// memory -- and it must be the ONLY time. This test states the boundary so a
/// future change that allocates on lookup cannot hide behind "put can grow".
#[test]
fn growth_allocates_but_only_growth() {
    let mut map = LongMap::new(16);

    let growth_allocs = count_allocs(|| {
        for k in 0..4_096i64 {
            let _ = map.put(k, k);
        }
    });
    assert!(
        growth_allocs > 0,
        "filling a map from empty allocated nothing, which means the counter is \
         not seeing the map's own growth and cannot be trusted for the zero above"
    );

    // Now that it is full: no allocation for lookups on the filled map.
    let steady = count_allocs(|| {
        for k in 0..4_096i64 {
            std::hint::black_box(map.get(k));
        }
    });
    assert_eq!(
        steady, 0,
        "lookups on a full map allocated {steady} times -- growth is the only \
         permitted allocation, and this is not growth"
    );
}
