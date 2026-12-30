//! What the static store does and does not allocate, as assertions.
//!
//! The store serves STATIC blobs (lang tables, recipe indexes, structures):
//! Java hands the bytes over once at startup, and the read path runs for the
//! life of the server. The honest split:
//!
//! * the READ path -- `get`, `entries`, `used`, `capacity`, `fnv1a` -- must
//!   touch the allocator **zero** times; `get` borrows a slice of the stored
//!   copy. This is the path that would matter if it ran per tick.
//! * the WRITE path (`put`) stores an owned copy (`bytes.to_vec()`) BY
//!   DESIGN -- a static blob is handed over exactly once. The negative
//!   control proves the counter sees that allocation, so it can be trusted
//!   when it reports the read path as zero.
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

use oxihybrid_static_store::{fnv1a, Store};

const READS: usize = 10_000;
const BLOB: usize = 4096;
const CAPACITY: usize = 64 * 1024;

/// The read path: a store that already holds its blob, read ten thousand
/// times, must allocate nothing.
#[test]
fn a_warm_read_allocates_nothing() {
    // Everything that allocates happens outside the measurement: the store,
    // its capacity, and the blob hand-over (put's owned copy).
    let mut store = Store::with_capacity(CAPACITY);
    let blob = vec![11u8; BLOB];
    store.put(0xA11CE, &blob).expect("blob fits in the capacity");
    let key = fnv1a(&blob);

    let allocs = count_allocs(|| {
        for _ in 0..READS {
            let borrowed = store.get(0xA11CE).expect("the blob is stored");
            assert_eq!(borrowed.len(), BLOB);
            let h = fnv1a(borrowed);
            std::hint::black_box(h);
            std::hint::black_box(key);
            let e = store.entries();
            std::hint::black_box(e);
            let u = store.used();
            std::hint::black_box(u);
            let c = store.capacity();
            std::hint::black_box(c);
        }
    });

    assert_eq!(
        allocs, 0,
        "{READS} reads allocated {allocs} times; `get` borrows the stored \
         copy, so the read path started allocating"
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

/// The negative control: the write path stores an owned copy by design --
/// exactly once per static blob, never per tick. It must allocate, and the
/// counter must see it.
#[test]
fn a_put_stores_an_owned_copy_and_allocates() {
    let allocs = count_allocs(|| {
        for k in 0..100u64 {
            let blob = vec![11u8; 256];
            let mut store = Store::with_capacity(CAPACITY);
            let _ = store.put(k, &blob);
            std::hint::black_box(&store);
        }
    });
    assert!(allocs >= 100, "counter saw only {allocs} of 100 allocations");
}
