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

use oxihybrid_packet_zlib::{deflate, inflate, output_bound, Inflated};

/// A payload with structure, so the compressor actually compresses. A buffer of
/// one repeated byte would let a trivially wrong implementation look right.
fn sample() -> Vec<u8> {
    let mut v = Vec::with_capacity(4096);
    for i in 0..4096u32 {
        // Mix of runs and noise: enough repetition to compress, enough variety
        // that the output is not a single token.
        v.push(((i / 7) ^ (i % 13)) as u8);
    }
    v
}

// ---------------------------------------------------------------------------

/// The claim: deflate and inflate into preallocated buffers allocate nothing.
#[test]
fn compress_and_decompress_allocate_nothing() {
    const ROUNDS: usize = 500;

    // Everything that allocates happens here: the input, both output buffers,
    // and the peek at the header. In a server all of them live across packets.
    let input = sample();
    let mut compressed = vec![0u8; output_bound(input.len()) + 64];
    let mut decompressed = vec![0u8; input.len() + 64];

    // Warm-up outside the measurement, and it also establishes that the round
    // trip is correct -- so the loop below measures a working codec, not a
    // codec that returns Err quickly.
    let clen = deflate(&input, &mut compressed).expect("warm-up deflate failed");
    match inflate(&compressed[..clen], &mut decompressed) {
        Inflated::Done(n) => assert_eq!(n, input.len(), "warm-up round trip lost bytes"),
        other => panic!("warm-up round trip did not finish: {other:?}"),
    }

    let allocs = count_allocs(|| {
        for _ in 0..ROUNDS {
            let n = deflate(&input, &mut compressed);
            std::hint::black_box(n);
            if let Some(n) = n {
                let r = inflate(&compressed[..n], &mut decompressed);
                std::hint::black_box(match r {
                    Inflated::Done(n) => n,
                    _ => 0,
                });
            }
        }
    });

    assert_eq!(
        allocs, 0,
        "{ROUNDS} compress+decompress rounds allocated {allocs} times; the API \
         takes &mut [u8] precisely so this cannot happen, so something in the \
         implementation started building a Vec"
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

/// The negative control: the shape this kernel replaces -- a fresh output
/// buffer per packet -- must allocate, so the zero above is a result.
#[test]
fn the_fresh_output_shape_allocates() {
    const ROUNDS: usize = 100;

    let input = sample();

    let allocs = count_allocs(|| {
        for _ in 0..ROUNDS {
            // A Vec per packet: what a naive binding does.
            let mut out = vec![0u8; output_bound(input.len())];
            let n = deflate(&input, &mut out);
            std::hint::black_box(n);
        }
    });

    assert!(
        allocs >= ROUNDS,
        "expected at least {ROUNDS} allocations, saw {allocs}"
    );
}

/// The refusal paths -- output too small, input not a valid stream -- must be
/// free too. An error path that allocated a message would be a garbage source
/// of its own, and refusal is the common case on a busy server.
#[test]
fn the_refusal_paths_do_not_allocate() {
    let input = sample();
    let mut tiny = [0u8; 4];
    let mut out = vec![0u8; input.len() + 64];

    // Establish both refusals outside the measurement.
    assert!(deflate(&input, &mut tiny).is_none(), "tiny output should refuse");
    let garbage = [0xFFu8; 32];
    // The FIRST call is outside the measurement on purpose: `inflate` uses a
    // thread-local decompressor, and its lazy first touch may allocate. That is
    // a once-per-thread cost, not a per-packet one -- and a test that charged it
    // to the loop would report a number about start-up.
    assert!(matches!(inflate(&garbage, &mut out), Inflated::Bad));

    let allocs = count_allocs(|| {
        for _ in 0..1_000 {
            std::hint::black_box(deflate(&input, &mut tiny).is_none());
            std::hint::black_box(matches!(inflate(&garbage, &mut out), Inflated::Bad));
        }
    });

    assert_eq!(allocs, 0, "the refusal paths allocated {allocs} times");
}
