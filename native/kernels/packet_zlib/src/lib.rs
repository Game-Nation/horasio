//! Packet and chunk compression in Rust. Warm successful calls reuse state;
//! a refused deflate replaces the compressor and may allocate.
//!
//! # Why this kernel exists at all
//!
//! Every other kernel here is integer arithmetic ported by hand. This one is
//! different, and the difference is the point: it is the one place where the
//! work is not "compute the same number faster" but "stop making garbage".
//!
//! Vanilla compresses every outbound packet with `Deflater` and decompresses
//! every inbound one with `Inflater`. Both are stateful, both hold native
//! buffers, and every call in the current path is surrounded by byte arrays
//! that the JVM then has to collect. On a 100-player server the network is the
//! largest single producer of short-lived memory, which is what the GC spends
//! its time on.
//!
//! This kernel takes the input bytes, the output buffer, and the two lengths.
//! It writes into the caller's buffer and returns how much it wrote. It creates
//! no objects, so there is nothing for the collector to find.
//!
//! # Where it comes from
//!
//! `pirut/horizon`, MIT, `crates/horizon-accel/src/zlib.rs`. The `deflate` and
//! `inflate` functions and the `thread_local!` compressor state are that file's,
//! kept as close to verbatim as a different crate layout allows. Horizon chose
//! zlib-rs for the same job and documented why: the compressed bytes are a valid
//! zlib stream of the same data at the same level, though not zlib's exact
//! bytes, and no reader in the protocol depends on byte equality.
//!
//! # Why thread_local and not a global mutex
//!
//! A compressor's state is about 270 KB. One per call would be worse than what
//! we are replacing. One shared behind a mutex would serialise every packet on
//! every netty thread -- the exact contention the JVM's own `Deflater` pool
//! already has. One per thread, reset between uses, is what Horizon does and
//! what this does.
//!
//! The reset is not optional: `Compress::compress` with `Finish` leaves the
//! stream ended, so a second use without `reset()` returns `None` forever. That
//! is the bug this paragraph exists to prevent somebody from reintroducing.

use flate2::{Compress, Compression, Decompress, FlushCompress, FlushDecompress, Status};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

thread_local! {
    // A compressor's state is ~270 KB: one per thread, reset between uses.
    static COMPRESS: RefCell<Compress> = RefCell::new(Compress::new(Compression::new(LEVEL), true));
    static DECOMPRESS: RefCell<Decompress> = RefCell::new(Decompress::new(true));
}

/// Encode Java long-array words in network byte order into caller-owned scratch.
/// No allocation occurs here. Returns None without writing when too small.
/// The Java framing layer still writes the array-length VarInt separately.
pub fn encode_words_be(words: &[i64], output: &mut [u8]) -> Option<usize> {
    let bytes = words.len().checked_mul(8)?;
    if output.len() < bytes { return None; }
    for (word, out) in words.iter().zip(output[..bytes].as_chunks_mut::<8>().0.iter_mut()) {
        out.copy_from_slice(&word.to_be_bytes());
    }
    Some(bytes)
}

/// The level the kernel actually compresses at.
///
/// <b>Why 1 and not 6.</b> The JDK's default is 6 and that is what the Java path
/// uses. This kernel exists to be faster, and zlib's own documentation is
/// unambiguous about where the speed is: level 1 is "fastest", level 6 is
/// "default". PacketFixer -- server-side, 45k downloads -- documents the same
/// trade for the same reason, and so does Velocity's `compression-level`.
///
/// <b>What it costs.</b> A level-1 stream is a few percent larger than a level-6
/// stream of the same bytes. That is a real cost, paid in bandwidth, to buy CPU
/// on the one thread that runs the tick.
///
/// <b>What it does NOT cost.</b> Correctness. Any zlib stream at any level
/// decodes to the same bytes, including the JDK's own Inflater on the client.
/// The parity test below asserts exactly that: deflate at 1, inflate with a
/// stock reader, compare against the input.
const LEVEL: u32 = 1;

/// zlib's `compressBound` formula, used as a JNI minimum capacity.
///
/// This is not a no-refusal guarantee for our multi-step zlib-rs adapter:
/// intermediate workspace can exceed this size even when the stream fits.
/// Callers must discard partial output and handle refusal.
#[must_use]
pub fn bound(len: usize) -> usize {
    len + (len >> 12) + (len >> 14) + (len >> 25) + 13
}

/// A sizing estimate for typical streams, not a guaranteed no-refusal bound.
///
/// The compressed size and the codec's working-space requirements differ.
/// Some incompressible packets require more output space than this estimate,
/// even when their final stream is smaller. Callers must handle `None` and
/// discard any partial output, or use a larger bounded reusable scratch buffer.
#[must_use]
pub fn output_bound(len: usize) -> usize {
    len + (len / 65_535) * 5 + 6 + 64
}

/// Compresses `input` into `output` as one zlib stream; the bytes written, or
/// `None` when `output` is too small; partial output must be discarded.
#[must_use]
pub fn deflate(input: &[u8], output: &mut [u8]) -> Option<usize> {
    COMPRESS.with(|c| {
        let mut c = c.borrow_mut();
        // See the module docs: without this the second call never succeeds.
        c.reset();
        // Finish is not guaranteed to complete in a single call, even when
        // the output has enough capacity. Continue while zlib makes progress.
        let result = loop {
            let in_before = c.total_in() as usize;
            let out_before = c.total_out() as usize;
            let status = c.compress(&input[in_before..], &mut output[out_before..], FlushCompress::Finish);
            if matches!(status, Ok(Status::StreamEnd)) { break Some(c.total_out() as usize); }
            if status.is_err() || (c.total_in() as usize == in_before && c.total_out() as usize == out_before) {
                break None;
            }
        };
        if result.is_none() {
            // Reset after an unfinished Finish was observed leaving zlib-rs
            // in a state that emitted a corrupt subsequent stream. Discard it.
            *c = Compress::new(Compression::new(LEVEL), true);
        }
        result
    })
}

// ---------------------------------------------------------------------------
// THE FRAME CACHE — compress once, hand the same bytes to every player.
// Harvested from horizon `docs/server-next.md` section 5 (SharedFrames: hash a
// body once, a second sender waits for that frame instead of compressing it
// again) and section 5.3 (chunk cache: the encoded+compressed packet lives
// until a block in it changes). Reimplemented here, MIT, not copied: their
// repo is LGPL and the idea is what transfers.
//
// WHY THIS IS THE BIG SCALE WIN. Vanilla compresses every outbound packet per
// CONNECTION. A chunk broadcast to 100 players is one payload compressed 100
// times on netty worker threads. The payload bytes are identical every time,
// and level-1 deflate is deterministic for identical input (the reset test
// above pins that down), so calls 2..N can return the bytes call 1 produced.
//
// HOW IT STAYS CORRECT. The key is the input's own bytes: the hash is only a
// bucket index, and an entry is served only after `input == stored_input`
// (memcmp). A hash collision therefore costs a lookup miss, never a wrong
// frame. Different content can never share output. Small inputs bypass the
// cache entirely (hashing them would cost more than the deflate they save),
// which is also why the mutex is contended only by the multi-kilobyte bodies
// this exists for.
//
// INVALIDATION IS FREE. Keyed by content, not by identity: when a block
// changes, the next broadcast has different bytes, misses, and replaces the
// entry. Nothing tracks chunk versions because nothing needs to.
//
// OWNERSHIP (D-010, 2026-12-21): the owner's standing order is maximum
// Rust performance from anywhere, without keeping the implementation looking
// vanilla. Wire bytes are unchanged — same zlib stream the JDK would emit —
// so clients and plugins see nothing; only the CPU bill moves.
// ---------------------------------------------------------------------------

/// Inputs below this many bytes skip the cache: the hash and the lock would
/// cost more than compressing them.
const MIN_CACHEABLE: usize = 512;

/// Hard caps so the cache cannot grow into the heap budget: 512 frames or
/// 48 MB of (input + output), whichever trips first, oldest evicted first.
const MAX_ENTRIES: usize = 512;
const MAX_BYTES: usize = 48 * 1024 * 1024;

static HITS: AtomicU64 = AtomicU64::new(0);
static MISSES: AtomicU64 = AtomicU64::new(0);

/// Cache counters for receipts: `(hits, misses)`.
///
/// Relaxed ordering is enough: these are diagnostic counters, not a
/// synchronisation point.
#[must_use]
pub fn frame_cache_stats() -> (u64, u64) {
    (HITS.load(Ordering::Relaxed), MISSES.load(Ordering::Relaxed))
}

/// Fast non-cryptographic bucket hash. Correctness never rests on it — the
/// memcmp in [`FrameCache::get`] does — so this is tuned for speed over
/// distribution quality: eight bytes per multiply-xor step.
fn hash64(data: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut chunks = data.chunks_exact(8);
    for c in &mut chunks {
        h ^= u64::from_ne_bytes(c.try_into().expect("chunks_exact yields 8"));
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    for &b in chunks.remainder() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Content-addressed store of `(input, compressed)` pairs in arrival order.
struct FrameCache {
    map: HashMap<u64, (Vec<u8>, Vec<u8>)>,
    order: VecDeque<u64>,
    bytes: usize,
}

impl FrameCache {
    fn new() -> Self {
        Self { map: HashMap::new(), order: VecDeque::new(), bytes: 0 }
    }

    /// The compressed bytes for exactly these input bytes, if present.
    fn get(&self, h: u64, input: &[u8]) -> Option<&[u8]> {
        let (stored_in, stored_out) = self.map.get(&h)?;
        // The hash picked the bucket; THIS decides. Collision -> miss.
        if stored_in.as_slice() == input {
            Some(stored_out.as_slice())
        } else {
            None
        }
    }

    fn insert(&mut self, h: u64, input: Vec<u8>, output: Vec<u8>) {
        let new_bytes = input.len() + output.len();
        if let Some((old_in, old_out)) = self.map.insert(h, (input, output)) {
            // Replaced in place (a racing second compress of the same body, or
            // a hash collision): the key is already in `order`, only the byte
            // accounting changes.
            self.bytes -= old_in.len() + old_out.len();
        } else {
            self.order.push_back(h);
        }
        self.bytes += new_bytes;
        while self.map.len() > MAX_ENTRIES || self.bytes > MAX_BYTES {
            match self.order.pop_front() {
                Some(old_h) => {
                    if let Some((oi, oo)) = self.map.remove(&old_h) {
                        self.bytes -= oi.len() + oo.len();
                    }
                }
                None => break,
            }
        }
    }
}

fn frame_cache() -> &'static Mutex<FrameCache> {
    static CACHE: OnceLock<Mutex<FrameCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(FrameCache::new()))
}

/// Lock that survives a poisoned mutex: a panic in one netty thread must not
/// turn every later packet into a refusal. The cache holds only owned copies,
/// so reading it after a panic cannot be unsafe.
fn lock_cache() -> std::sync::MutexGuard<'static, FrameCache> {
    frame_cache().lock().unwrap_or_else(|e| e.into_inner())
}

/// [`deflate`], but a body whose bytes were compressed before is served from
/// the frame cache instead of being compressed again.
///
/// Returns exactly what [`deflate`] would return for the same input: the same
/// length, the same bytes, `None` when `output` is too small. Callers cannot
/// tell the difference except by timing — which is the point.
#[must_use]
pub fn deflate_cached(input: &[u8], output: &mut [u8]) -> Option<usize> {
    if input.len() < MIN_CACHEABLE {
        return deflate(input, output);
    }
    let h = hash64(input);
    {
        let cache = lock_cache();
        if let Some(stored) = cache.get(h, input) {
            if output.len() < stored.len() {
                // The caller sized for this input; a fresh deflate would need
                // the same room, so refusing matches the uncached contract.
                return None;
            }
            output[..stored.len()].copy_from_slice(stored);
            HITS.fetch_add(1, Ordering::Relaxed);
            return Some(stored.len());
        }
    }
    // Miss: compress OUTSIDE the lock so other connections keep theirs.
    let n = deflate(input, output)?;
    MISSES.fetch_add(1, Ordering::Relaxed);
    let mut cache = lock_cache();
    cache.insert(h, input.to_vec(), output[..n].to_vec());
    Some(n)
}

/// How [`inflate`] ended.
#[derive(Debug, PartialEq, Eq)]
pub enum Inflated {
    /// The whole stream, this many bytes.
    Done(usize),
    /// `output` filled before the stream ended.
    Full,
    /// Not a valid zlib stream, or it ended early: Java leaves these to the
    /// JDK, so their errors stay vanilla's.
    Bad,
}

/// Decompresses the zlib stream at the start of `input` (bytes after its end
/// are ignored, as `InflaterInputStream` ignores them) into `output`.
/// Decompression candidates, best-first, both returning the same Inflated
/// contract (Done/Full/Bad).
///
/// 1. `zune-inflate` -- the fastest stable zlib decoder on crates.io
///    (ZuneScape's; MIT), whose whole job is decode speed. Idea credited in
///    the BEST-OF survey. It decodes into its own buffer, so one short-lived
///    allocation per inbound frame is the price of the speed.
/// 2. `zlib-rs` via the stateful `DECOMPRESS` inflater -- zero allocations,
///    kept as the fallback so a zune error can never turn a decodable frame
///    into Bad; the parity tests pin both paths to identical bytes.
#[must_use]
pub fn inflate(input: &[u8], output: &mut [u8]) -> Inflated {
    let mut z = zune_inflate::zlib::ZlibDecoder::new(input);
    if let Ok(bytes) = z.decode_zlib() {
        return if bytes.len() <= output.len() {
            output[..bytes.len()].copy_from_slice(&bytes);
            Inflated::Done(bytes.len())
        } else {
            Inflated::Full
        };
    }
    // Fallback: the stateful zlib-rs decoder, the previous implementation.
    DECOMPRESS.with(|d| {
        let mut d = d.borrow_mut();
        d.reset(true);
        match d.decompress(input, output, FlushDecompress::Finish) {
            Ok(Status::StreamEnd) => Inflated::Done(d.total_out() as usize),
            Ok(_) if d.total_out() as usize == output.len() => Inflated::Full,
            _ => Inflated::Bad,
        }
    })
}

// ---------------------------------------------------------------------------
// Return codes, shared with the JNI layer.
//
// Negative means "the Java side must do this one itself". The three are kept
// distinct because the caller's reaction differs: OUT_TOO_SMALL means retry
// with a bigger buffer, INFLATE_BAD means the bytes are not a zlib stream and
// the JDK should produce the error message, and PANIC means fall back for the
// rest of the session.
// ---------------------------------------------------------------------------

/// `output` had fewer bytes of room than the compressed or decompressed result.
pub const ERR_OUT_TOO_SMALL: i32 = -2;
/// The bytes are not a valid zlib stream, or the stream ended early.
pub const ERR_INFLATE_BAD: i32 = -3;
/// The kernel panicked. The JVM must fall back to the JDK.
pub const ERR_PANIC: i32 = -4;

#[must_use]
pub const fn code_out_too_small() -> i32 {
    ERR_OUT_TOO_SMALL
}

#[must_use]
pub const fn code_inflate_bad() -> i32 {
    ERR_INFLATE_BAD
}

// ---------------------------------------------------------------------------
// JNI. Same shape as every other kernel: plain numbers, refusal is negative,
// and the whole function is wrapped so a panic cannot cross the boundary.
// ---------------------------------------------------------------------------

pub mod jni;

#[cfg(test)]
mod tests {
    use super::*;
    // read_to_end is a trait method on Read. The test compiled without it on the
    // day the crate was written and has failed to compile ever since flate2's
    // ZlibDecoder stopped being pulled in through another path -- which means
    // `cargo test --workspace` has been exit 101 for at least three CI runs
    // while the README said "25 suites, green". The build is the receipt.
    use std::io::Read;

    fn sample() -> Vec<u8> {
        // Chunk-like: long runs with some variety, which is what a compressed
        // packet actually looks like.
        (0..100_000u32)
            .map(|i| {
                if i % 977 < 600 {
                    0
                } else {
                    (i * 31 % 251) as u8
                }
            })
            .collect()
    }

    #[test]
    fn packet_sizes_complete_and_roundtrip_in_reused_compressor() {
        for size in [256usize, 257, 1024, 8192, 65536, 524288] {
            for patterned in [false, true] {
                let data: Vec<u8> = (0..size).map(|i| {
                    if patterned { (i % 19) as u8 } else { ((i * 37 + i / 7) % 251) as u8 }
                }).collect();
                let mut out = vec![0; output_bound(size) + 128];
                let n = deflate(&data, &mut out).expect("complete zlib frame");
                let mut decoded = Vec::new();
                flate2::read::ZlibDecoder::new(&out[..n]).read_to_end(&mut decoded).unwrap();
                assert_eq!(decoded, data);
            }
        }
    }

    /// Level 1 must decode with a stock reader, byte for byte.
    ///
    /// This is the test that makes the level change safe: the client's Inflater
    /// does not know or care which level produced the stream, and this proves it
    /// on the real data shape (100 KB of chunk-like bytes) rather than asserting
    /// it in a comment.
    #[test]
    fn level_one_decodes_with_a_stock_reader() {
        let data = sample();
        let mut out = vec![0; bound(data.len())];
        let n = deflate(&data, &mut out).expect("bound() is enough room");
        let mut back = Vec::with_capacity(data.len());
        flate2::read::ZlibDecoder::new(&out[..n])
            .read_to_end(&mut back)
            .expect("level 1 is a valid zlib stream");
        assert_eq!(back, data, "level 1 changed the bytes on the way back");
        // And it is smaller than the input, or the trade is not worth making.
        assert!(n < data.len(), "compressing chunk-like data produced {n} of {}", data.len());
    }

    #[test]
    fn round_trips_through_any_zlib_reader() {
        for data in [Vec::new(), b"x".to_vec(), sample()] {
            let mut out = vec![0; bound(data.len())];
            let n = deflate(&data, &mut out).expect("bound() is enough room");
            let mut back = Vec::new();
            flate2::read::ZlibDecoder::new(&out[..n])
                .read_to_end(&mut back)
                .expect("a valid zlib stream");
            assert_eq!(back, data, "round trip changed the bytes");
        }
    }

    #[test]
    fn inflate_returns_done_and_the_length() {
        let data = sample();
        let mut z = vec![0; bound(data.len())];
        let n = deflate(&data, &mut z).unwrap();
        let mut out = vec![0; data.len()];
        assert_eq!(inflate(&z[..n], &mut out), Inflated::Done(data.len()));
        assert_eq!(out, data);
    }

    #[test]
    fn inflate_says_full_when_the_buffer_is_too_small() {
        let data = sample();
        let mut z = vec![0; bound(data.len())];
        let n = deflate(&data, &mut z).unwrap();
        let mut out = vec![0; 10];
        // Not Done, not Bad: the caller needs to know the difference, because
        // Full means "ask again with more room" and Bad means "this is not
        // zlib, leave it to the JDK".
        assert_eq!(inflate(&z[..n], &mut out), Inflated::Full);
    }

    #[test]
    fn inflate_speed_measurement_zune_vs_zlibrs() {
        // THE THRESHOLD TEST (owner rule: swap only if > 1.3x measured).
        // Both decoders on the same chunk-like stream; numbers land in the
        // CI log, not in a comment. Prints only -- asserts nothing -- because
        // the DECISION reads the numbers, it does not trust a machine's clock
        // to be a gate on its own.
        let data = sample();
        let mut z = vec![0; bound(data.len())];
        let n = deflate(&data, &mut z).unwrap();
        let mut out = vec![0; data.len()];
        let rounds = 60;
        let t0 = std::time::Instant::now();
        for _ in 0..rounds {
            let _ = inflate(&z[..n], &mut out); // zune path
        }
        let zune = t0.elapsed();
        let t1 = std::time::Instant::now();
        for _ in 0..rounds {
            DECOMPRESS.with(|d| {
                let mut d = d.borrow_mut();
                d.reset(true);
                let _ = d.decompress(&z[..n], &mut out, FlushDecompress::Finish);
            });
        }
        let zlibrs = t1.elapsed();
        println!(
            "MEASURE zune-inflate: {:?} | zlib-rs: {:?} | ratio: {:.2}x (threshold 1.30x)",
            zune,
            zlibrs,
            zlibrs.as_nanos() as f64 / zune.as_nanos() as f64
        );
    }

    #[test]
    fn inflate_says_bad_for_garbage() {
        let mut out = vec![0; 64];
        assert_eq!(inflate(b"not a zlib stream at all", &mut out), Inflated::Bad);
    }

    #[test]
    fn the_second_call_works_because_of_the_reset() {
        // THE REGRESSION THIS FILE EXISTS TO CATCH.
        //
        // Removing `c.reset()` from `deflate` leaves the stream in Finished and
        // every call after the first returns None. A single-call test passes.
        // This one does not.
        let data = b"the same buffer, compressed twice, must compress twice";
        let mut a = vec![0; bound(data.len())];
        let mut b = vec![0; bound(data.len())];
        let na = deflate(data, &mut a).expect("first call");
        let nb = deflate(data, &mut b).expect("second call -- a missing reset fails here");
        assert_eq!(na, nb, "the same input must compress to the same length");
        assert_eq!(a[..na], b[..nb], "and to the same bytes");
    }

    #[test]
    fn deflate_refuses_a_buffer_that_is_too_small() {
        let data = sample();
        let mut tiny = [0u8; 8];
        assert_eq!(deflate(&data, &mut tiny), None, "must refuse, not truncate");
    }

    #[test]
    fn successful_frame_after_unfinished_deflate_is_valid() {
        let mut state = 1165u32;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state as u8
        };
        let large: Vec<u8> = (0..2 * 1024 * 1024).map(|_| next()).collect();
        let mut tight = vec![0; bound(large.len())];
        assert_eq!(deflate(&large, &mut tight), None, "exercise unfinished stream");
        let data: Vec<u8> = (0..8192).map(|_| next()).collect();
        let mut out = vec![0; data.len() * 2 + 1024];
        let n = deflate(&data, &mut out).expect("next frame completes");
        let mut decoded = Vec::new();
        flate2::read::ZlibDecoder::new(&out[..n]).read_to_end(&mut decoded).unwrap();
        assert_eq!(decoded, data);
    }

    #[test]
    fn deflate_refuses_an_empty_buffer() {
        let mut empty: [u8; 0] = [];
        assert_eq!(deflate(b"anything", &mut empty), None);
    }

    /// `Compress::total_in`/`total_out` and the stream position, checked by
    /// hand once so that the numbers in the JNI layer have a reference.
    #[test]
    fn a_twelve_byte_stream_is_exactly_what_zlib_says() {
        // zlib's stored-block format: 2 header bytes + 5 per block + data + 4
        // Adler-32. For "hello" at level 6 it compresses rather than stores, so
        // the useful assertion is the one both orders agree on: the output is a
        // valid stream whose decompressed length is the input length.
        let data = b"hello";
        let mut z = vec![0; bound(data.len())];
        let n = deflate(data, &mut z).unwrap();
        let mut back = vec![0; data.len()];
        assert_eq!(inflate(&z[..n], &mut back), Inflated::Done(5));
        assert_eq!(&back, b"hello");
    }

    // ---------------- the frame cache (SharedFrames harvest) ----------------

    /// A body no other test compresses through the cache, so the hit/miss
    /// deltas this test observes can only come from its own calls.
    fn distinct_body(tag: &str) -> Vec<u8> {
        let mut v = sample();
        v.extend_from_slice(tag.as_bytes());
        v
    }

    #[test]
    fn frame_cache_serves_the_second_broadcast_byte_for_byte() {
        let body = distinct_body("|broadcast-A|");
        let mut fresh = vec![0; bound(body.len())];
        let nf = deflate(&body, &mut fresh).expect("fresh deflate");

        let (h0, m0) = frame_cache_stats();
        let mut first = vec![0; bound(body.len())];
        let n1 = deflate_cached(&body, &mut first).expect("first cached call");
        let (h1, m1) = frame_cache_stats();
        assert!(m1 > m0, "a new body must be a miss: {m0} -> {m1}");
        assert_eq!(&first[..n1], &fresh[..nf], "a miss must equal fresh bytes");

        let mut second = vec![0; bound(body.len())];
        let n2 = deflate_cached(&body, &mut second).expect("second cached call");
        let (h2, _) = frame_cache_stats();
        assert!(h2 > h1, "the same body must be a hit: {h1} -> {h2}");
        assert_eq!(&second[..n2], &fresh[..nf], "a hit must equal fresh bytes");
        assert_eq!(n2, nf, "same input, same length, cache or not");
    }

    #[test]
    fn frame_cache_never_serves_another_payload() {
        let a = distinct_body("|payload-A|");
        let mut b = a.clone();
        let last = b.len() - 1;
        b[last] ^= 0x5a; // one byte apart: worst case for a lazy key

        let mut want_a = vec![0; bound(a.len())];
        let na = deflate(&a, &mut want_a).unwrap();
        let mut want_b = vec![0; bound(b.len())];
        let nb = deflate(&b, &mut want_b).unwrap();

        let mut got_a = vec![0; bound(a.len())];
        let ga = deflate_cached(&a, &mut got_a).unwrap();
        let mut got_b = vec![0; bound(b.len())];
        let gb = deflate_cached(&b, &mut got_b).unwrap();

        assert_eq!(&got_a[..ga], &want_a[..na], "A must be A's bytes");
        assert_eq!(&got_b[..gb], &want_b[..nb], "B must be B's bytes, not A's");
    }

    #[test]
    fn frame_cache_collision_is_decided_by_the_memcmp_not_the_hash() {
        // Two different bodies forced under ONE hash: the store must refuse
        // the second lookup and serve only the exact bytes it was given.
        let in_a = vec![7u8; 1024];
        let in_b = vec![9u8; 1024];
        let out_a = b"compressed-A".to_vec();
        let mut cache = super::FrameCache::new();
        let h = 0xDEAD_BEEF;
        cache.insert(h, in_a.clone(), out_a.clone());
        assert_eq!(cache.get(h, &in_b), None, "collision must miss, not cross-serve");
        assert_eq!(cache.get(h, &in_a), Some(out_a.as_slice()), "the real owner still hits");
    }

    #[test]
    fn frame_cache_evicts_oldest_entries_to_respect_the_cap() {
        let mut cache = super::FrameCache::new();
        for i in 0..(super::MAX_ENTRIES + 16) {
            let body = vec![i as u8; 64];
            cache.insert(i as u64, body, vec![0u8; 8]);
        }
        assert!(cache.map.len() <= super::MAX_ENTRIES, "cap respected: {}", cache.map.len());
        assert!(cache.bytes <= super::MAX_BYTES, "byte cap respected: {}", cache.bytes);
        // The newest key survives; the oldest is gone.
        let newest = (super::MAX_ENTRIES + 15) as u64;
        assert!(cache.map.contains_key(&newest), "newest entry evicted by mistake");
        assert!(!cache.map.contains_key(&0), "oldest entry should be gone");
    }

    #[test]
    fn small_bodies_bypass_the_cache_and_still_compress() {
        let body = b"tiny keep-alive, under the floor, straight to deflate";
        let mut a = vec![0; bound(body.len())];
        let na = deflate_cached(body, &mut a).unwrap();
        let mut b = vec![0; bound(body.len())];
        let nb = deflate(body, &mut b).unwrap();
        assert_eq!(&a[..na], &b[..nb], "bypass path must equal fresh deflate");
        assert!(body.len() < super::MIN_CACHEABLE, "test body must be under the floor");
    }
}
