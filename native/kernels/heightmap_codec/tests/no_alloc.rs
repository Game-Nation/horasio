//! The claim "the heightmap codec generates no garbage" as an assertion.
//!
//! `unpack_map` writes into a slice the caller owns and `pack_map` pushes
//! into a `Vec` the caller reserves up front -- steady state must touch the
//! allocator zero times. Counted on a per-thread allocator shim with a
//! negative control (the fresh-`Vec`-per-map shape a careless caller uses).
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

use oxihybrid_heightmap_codec::{get_height, pack_map, unpack_map, values_per_long};

const MAPS: usize = 10_000;
const HEIGHTS: usize = 256; // 16x16 heightmap entries
const BITS: u8 = 9; // the 1.16.5 heightmap bit width

/// Steady state: unpack into a caller-owned slice, pack into a Vec reserved
/// once (clear + reuse keeps the capacity, so `push` never grows it).
#[test]
fn a_warm_round_trip_allocates_nothing() {
    let per_long = values_per_long(BITS);
    let longs_len = (HEIGHTS + per_long - 1) / per_long;

    let mut values = vec![0u16; HEIGHTS];
    for (i, v) in values.iter_mut().enumerate() {
        *v = ((i % 384) + 1) as u16;
    }
    let mut longs = vec![0i64; longs_len];
    pack_map(&values, &mut longs);
    let mut unpacked = vec![0u16; HEIGHTS];

    // One warm-up round trip outside the measurement.
    assert!(unpack_map(&longs, &mut unpacked));
    pack_map(&unpacked, &mut longs);

    let allocs = count_allocs(|| {
        for _ in 0..MAPS {
            assert!(unpack_map(&longs, &mut unpacked));
            let h = get_height(&longs, 0).unwrap();
            std::hint::black_box(h);
            pack_map(&unpacked, &mut longs);
        }
    });

    assert_eq!(
        allocs, 0,
        "{MAPS} round-trips allocated {allocs} times; the codec writes into \
         caller-owned buffers, so something started allocating"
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

/// The negative control: a fresh destination per map, the shape a careless
/// caller uses. This must allocate.
#[test]
fn a_fresh_vec_per_map_allocates() {
    let allocs = count_allocs(|| {
        for _ in 0..100 {
            let values = vec![1u16; HEIGHTS];
            let mut out: Vec<i64> = Vec::new();
            pack_map(&values, &mut out);
            std::hint::black_box(&out);
        }
    });
    assert!(allocs >= 100, "counter saw only {allocs} of 100 allocations");
}
