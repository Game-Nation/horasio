//! The claim "the palette codec generates no garbage" as an assertion.
//!
//! `unpack` writes into a slice the caller owns and `pack` pushes into a
//! `Vec` the caller reserves up front -- steady state must touch the
//! allocator zero times. A comment saying so is worth nothing; this test
//! counts allocations on a per-thread counter and asserts the count is zero
//! across ten thousand round-trips.
//!
//! The negative control is the shape a Java caller must NOT use: a fresh
//! `Vec` per section. If the counter cannot see that, the "zero" above
//! means nothing -- the same trap that let three tests pass without being
//! able to fail in earlier rounds.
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

use oxihybrid_palette_codec::{bits_for, entries_per_long, get, pack, unpack};

const SECTIONS: usize = 10_000;
const VALUES: usize = 4096; // 16^3 blocks per section

/// Steady state: unpack into a caller-owned slice, pack into a reserved
/// Vec. Nothing here may reach the allocator.
#[test]
fn a_warm_round_trip_allocates_nothing() {
    let bits = bits_for(16);
    let per_long = entries_per_long(bits);
    let longs_len = (VALUES + per_long - 1) / per_long;

    // Everything that allocates happens outside the measurement: the input
    // longs (the `long[]` the section keeps), the output slice and the pack
    // destination, reserved once to its exact final length so `push` never
    // grows it.
    let mut values = vec![0u16; VALUES];
    for (i, v) in values.iter_mut().enumerate() {
        *v = (i % 16) as u16;
    }
    let mut longs = vec![0i64; longs_len];
    pack(&values, bits, &mut longs);
    let mut unpacked = vec![0u16; VALUES];

    // One warm-up round trip, so lazy first-touch internals are not counted.
    assert!(unpack(&longs, bits, &mut unpacked));
    pack(&unpacked, bits, &mut longs);

    let allocs = count_allocs(|| {
        for _ in 0..SECTIONS {
            assert!(unpack(&longs, bits, &mut unpacked));
            let v = get(&longs, bits, 0).unwrap();
            std::hint::black_box(v);
            pack(&unpacked, bits, &mut longs);
        }
    });

    assert_eq!(
        allocs, 0,
        "{SECTIONS} round-trips allocated {allocs} times; the codec writes \
         into caller-owned buffers, so something started allocating"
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

/// The negative control: a fresh pack destination per section, exactly the
/// shape a careless caller uses. This must allocate.
#[test]
fn a_fresh_vec_per_section_allocates() {
    let bits = bits_for(16);
    let allocs = count_allocs(|| {
        for _ in 0..100 {
            let values = vec![1u16; VALUES];
            let mut out: Vec<i64> = Vec::new();
            pack(&values, bits, &mut out);
            std::hint::black_box(&out);
        }
    });
    assert!(allocs >= 100, "counter saw only {allocs} of 100 allocations");
}
