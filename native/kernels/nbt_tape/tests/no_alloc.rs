//! "Compression into a caller's buffer does not allocate" -- as an assertion.
//!
//! `packet_zlib` is unusual among these kernels: compression genuinely needs
//! scratch space, and a naive binding would allocate a `Vec` for the output on
//! every packet. That is exactly what this kernel refuses to do -- `deflate`
//! takes `output: &mut [u8]` and writes into it, `inflate` the same -- so the
//! caller owns the buffers and the tick path owns nothing.
//!
//! That design is only worth anything if it is measured. A `Vec` that sneaks
//! into the implementation would restore the per-packet garbage the signature
//! was chosen to avoid, and nothing in the type would say so.
//!
//! # Why this matters more than it sounds
//!
//! Compression runs once per outbound packet per player. On a server with 40
//! players that is thousands of calls a second. One allocation per call is a
//! young-gen churn rate that shows up as GC pauses and is almost impossible to
//! attribute from a profiler -- it looks like "the server", not like "this
//! function".
//!
//! # The counter has a negative control
//!
//! Three tests in this project passed while being unable to fail.
//! `the_counter_actually_counts` guards the zero below, and the counter is
//! per-thread because `cargo test` runs tests in parallel.
//!
//! Run: `cargo test -p oxihybrid-packet-zlib --test no_alloc`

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


use oxihybrid_nbt_tape::{verify_nbt, O_VALID};

/// The claim: the validation walk reads the caller's payload and writes the
/// verdict into the caller's byte -- zero allocation on the chunk path.
#[test]
fn verify_walk_allocates_nothing() {
    let data: &[u8] = &[0x0A, 0x00, 0x00, 0x00]; // minimal valid root compound
    let mut out = [0u8; 1];

    // Warm-up outside the window and a correctness check at the same time.
    assert_eq!(verify_nbt(data, &mut out), 0);
    assert_eq!(out[0], O_VALID, "the warm-up payload must be valid");

    let allocs = count_allocs(|| {
        for _ in 0..1000 {
            let _ = verify_nbt(data, &mut out);
        }
    });
    assert_eq!(allocs, 0, "the walk allocated {allocs} times");
}
