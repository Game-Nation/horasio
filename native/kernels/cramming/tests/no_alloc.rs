//! "The cramming tick does not allocate" -- as an assertion.
//!
//! This is the kernel where the claim matters most, and where it is easiest to
//! get wrong while looking right. The first version of the spatial index used a
//! `HashMap<(i64, i64), Vec<usize>>`: a `Vec` per non-empty cell, allocated
//! fresh every tick. That is exactly the garbage the kernel exists to remove,
//! moved from Java into Rust where nobody looks for it.
//!
//! So: a warmed tick over a realistic pen, with the scratch reused, must ask the
//! allocator for nothing. The buffer contract is designed for it -- the caller
//! owns `boxes`, `pos_x`, `pos_z` and `out`, and the scratch owns its sort
//! arrays.
//!
//! # Known limit, stated rather than hidden
//!
//! The scratch GROWS on first use and on a busier tick than ever before. That is
//! legitimate -- an index has to have room for what it indexes -- but it means
//! this test fills the scratch before measuring. `growth_allocates_once` pins
//! that boundary so a future change cannot allocate on the steady path and hide
//! behind "the scratch can grow".
//!
//! # The counter has a negative control
//!
//! Three tests in this project passed while being unable to fail. The counter is
//! per-thread because `cargo test` runs tests in parallel, and a global counter
//! charges one test's allocations to another's window.
//!
//! Run: `cargo test -p oxihybrid-cramming --test no_alloc`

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

use oxihybrid_cramming::{cramming_tick, CrammingScratch, FLOATS_PER_BOX, FLOATS_PER_OUT};

/// A pen of `n` mobs packed at `spacing`, 0.6 x 1.8 x 0.6 each -- the geometry
/// Ferrite measured against, so a change in the layout shows up as a change in
/// the same numbers.
fn pen(n: usize, spacing: f64) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let mut boxes = vec![0.0f64; n * FLOATS_PER_BOX];
    let mut px = vec![0.0f64; n];
    let mut pz = vec![0.0f64; n];
    for i in 0..n {
        let x = (i % 20) as f64 * spacing;
        let z = (i / 20) as f64 * spacing;
        let at = i * FLOATS_PER_BOX;
        boxes[at] = x - 0.3;
        boxes[at + 1] = 0.0;
        boxes[at + 2] = z - 0.3;
        boxes[at + 3] = x + 0.3;
        boxes[at + 4] = 1.8;
        boxes[at + 5] = z + 0.3;
        px[i] = x;
        pz[i] = z;
    }
    (boxes, px, pz)
}

// ---------------------------------------------------------------------------

/// The claim: a warmed cramming tick over a packed pen allocates nothing.
#[test]
fn a_full_cramming_tick_allocates_nothing() {
    const MOBS: usize = 200;
    const TICKS: usize = 1_000;

    let (boxes, px, pz) = pen(MOBS, 0.4);
    let mut out = vec![0.0f64; MOBS * FLOATS_PER_OUT];
    let mut scratch = CrammingScratch::new();

    // Everything that allocates happens here: the three input buffers, the
    // output buffer, and the scratch's one growth. In a server all of them are
    // owned by the hook and live across ticks -- that is the whole design.
    let warm = cramming_tick(&boxes, &px, &pz, &mut out, &mut scratch);
    assert!(warm >= 0, "warm-up tick failed with {warm}");
    let cap = scratch.capacity_entities();
    assert!(cap >= MOBS, "scratch holds {cap} of {MOBS} mobs");

    let allocs = count_allocs(|| {
        for _ in 0..TICKS {
            let n = cramming_tick(&boxes, &px, &pz, &mut out, &mut scratch);
            std::hint::black_box(n);
        }
    });

    assert_eq!(
        allocs, 0,
        "{TICKS} cramming ticks allocated {allocs} times. This kernel exists so a \
         mob pen produces no garbage: vanilla allocates a List per mob per tick \
         in getEntities, and moving that loop to Rust without removing the \
         allocation would have traded one garbage source for another -- in a \
         place nobody profiles"
    );
    assert_eq!(scratch.capacity_entities(), cap, "capacity changed under fixed load");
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

/// The negative control: the shape the first version of this kernel had -- a
/// fresh `HashMap` and a `Vec` per cell, per tick. It must allocate, so the zero
/// above is a result and not the only number this counter can produce.
#[test]
fn the_hashmap_shape_allocates() {
    use std::collections::HashMap;
    const TICKS: usize = 100;

    let (boxes, _px, _pz) = pen(200, 0.4);

    let allocs = count_allocs(|| {
        for _ in 0..TICKS {
            // The naive index: a Vec per cell, allocated per tick.
            let mut cells: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
            for i in 0..200 {
                let at = i * FLOATS_PER_BOX;
                let cx = (boxes[at] / 2.0).floor() as i64;
                let cz = (boxes[at + 2] / 2.0).floor() as i64;
                cells.entry((cx, cz)).or_insert_with(Vec::new).push(i);
            }
            std::hint::black_box(&cells);
        }
    });

    assert!(
        allocs >= TICKS,
        "expected at least {TICKS} allocations from the HashMap shape, saw {allocs}"
    );
}

/// Growth is the only permitted allocation. This pins that, so a future change
/// that allocates on the steady path cannot hide behind "the scratch can grow".
#[test]
fn growth_allocates_once() {
    let mut scratch = CrammingScratch::new();
    let (boxes16, px16, pz16) = pen(16, 0.4);
    let mut out16 = vec![0.0f64; 16 * FLOATS_PER_OUT];
    let _ = cramming_tick(&boxes16, &px16, &pz16, &mut out16, &mut scratch);

    // A bigger pen than the scratch has ever seen: this one may grow.
    let (boxes, px, pz) = pen(200, 0.4);
    let mut out = vec![0.0f64; 200 * FLOATS_PER_OUT];
    let grow = count_allocs(|| {
        let _ = cramming_tick(&boxes, &px, &pz, &mut out, &mut scratch);
    });
    assert!(grow > 0, "growing the scratch allocated nothing, which means the \
                       counter cannot be trusted for the zero above");

    // And now that it has room: no allocation.
    let steady = count_allocs(|| {
        for _ in 0..100 {
            let _ = cramming_tick(&boxes, &px, &pz, &mut out, &mut scratch);
        }
    });
    assert_eq!(steady, 0, "a tick after growth allocated {steady} times");
}

/// The refusal paths must be free too: a NaN, a wrong length, and a zero-mob
/// tick all run on the hot path, and an error that allocated would be a garbage
/// source of its own.
#[test]
fn the_refusal_paths_do_not_allocate() {
    let mut scratch = CrammingScratch::new();
    let (boxes, px, pz) = pen(64, 0.4);
    let mut out = vec![0.0f64; 64 * FLOATS_PER_OUT];
    let _ = cramming_tick(&boxes, &px, &pz, &mut out, &mut scratch);

    let mut bad_px = px.clone();
    bad_px[3] = f64::NAN;

    let allocs = count_allocs(|| {
        for _ in 0..1_000 {
            // Empty tick.
            std::hint::black_box(cramming_tick(&[], &[], &[], &mut [], &mut scratch));
            // NaN refused.
            std::hint::black_box(cramming_tick(&boxes, &bad_px, &pz, &mut out, &mut scratch));
            // Wrong length refused.
            std::hint::black_box(cramming_tick(&boxes, &px[..2], &pz, &mut out, &mut scratch));
        }
    });

    assert_eq!(allocs, 0, "the refusal paths allocated {allocs} times");
}
