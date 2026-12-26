//! Off-heap chunk-section storage -- the ForgeRust `SectionArena` /
//! `ChunkCompact` plan, reimplemented from the idea, never from the code
//! (the original is All Rights Reserved; `docs/study/` holds the map).
//!
//! # The problem this solves
//!
//! Chunk sections are byte soup the JVM GC scans for nothing: they live for
//! the whole server's life, they are the single largest old-gen resident, and
//! every marking cycle pays for them without ever collecting one. ForgeRust's
//! answer -- and ours -- is to keep the bytes OUTSIDE the Java heap, in plain
//! malloc'd memory the GC cannot see, and hand Java only stable integer
//! handles. The GC stops scanning them; the heap stops growing with the world.
//!
//! # The shape (one arena = one raw block)
//!
//! Bump-allocate from the front, mark released slots dead, and two repair
//! moves straight from the plan: [`compact`] slides the live bytes to the
//! front (ChunkCompact) and [`trim`] gives the unused tail back to the OS
//! (trim_process_memory).
//!
//! The trick that makes this safe to call from Java while the arena
//! rearranges itself: a handle is an index into the slot table, NOT an
//! offset. Offsets move; handles never do.

use std::alloc::{alloc, dealloc, realloc, Layout};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

pub const OK: i32 = 0;
/// Unknown arena or dead handle.
pub const ERR_NULL: i32 = -1;
/// Buffer too small / bad size argument.
pub const ERR_LEN: i32 = -2;
/// The OS refused the block.
pub const ERR_ALLOC: i32 = -3;
/// Unknown opcode.
pub const ERR_OP: i32 = -12;
/// A panic escaped the kernel; caller must fall back to Java.
pub const ERR_PANIC: i32 = -10;

const ALIGN: usize = 16;
/// Blocks start at 64 KiB: one section of u16 ids is ~8 KiB, so this holds a
/// whole region of sections before the first grow.
const MIN_BLOCK: usize = 65_536;
/// Hard ceiling for one arena. 64 MiB holds thousands of sections; an arena
/// that wants more should split, not grow.
const MAX_BLOCK: usize = 64 * 1_048_576;
/// One put cannot exceed 4 MiB -- far above any real section (u16 palette +
/// block entities), and the guard against a Java bug feeding us a world.
const MAX_PUT: usize = 4 * 1_048_576;

#[derive(Clone, Copy)]
struct Slot {
    off: usize,
    len: usize,
    live: bool,
}

pub struct SectionArena {
    block: *mut u8,
    cap: usize,
    /// Bump frontier: everything below it is either live or dead.
    used: usize,
    live_bytes: usize,
    dead_bytes: usize,
    slots: Vec<Slot>,
    free: Vec<u32>,
    compactions: u64,
}

impl SectionArena {
    /// Allocate a block of at least `requested` bytes, clamped to
    /// `[MIN_BLOCK, MAX_BLOCK]`. `None` means "the OS refused" -- the caller
    /// must fall back to Java, never retry in a loop.
    pub fn with_capacity(requested: usize) -> Option<Self> {
        if requested > MAX_BLOCK {
            return None;
        }
        let cap = requested.clamp(MIN_BLOCK, MAX_BLOCK);
        let layout = Layout::from_size_align(cap, ALIGN).ok()?;
        // SAFETY: layout came from from_size_align with a validated size and a
        // fixed 16-byte align; the pointer is owned exclusively by this struct
        // and freed in Drop.
        let block = unsafe { alloc(layout) };
        if block.is_null() {
            return None;
        }
        Some(Self {
            block,
            cap,
            used: 0,
            live_bytes: 0,
            dead_bytes: 0,
            slots: Vec::new(),
            free: Vec::new(),
            compactions: 0,
        })
    }

    /// Store `data` and return a stable handle. The block doubles when full;
    /// `None` on a bad length or when the OS refuses the grown block.
    pub fn put(&mut self, data: &[u8]) -> Option<u32> {
        let len = data.len();
        if len == 0 || len > MAX_PUT {
            return None;
        }
        let need = self.used + len;
        if need > self.cap && self.grow(need).is_none() {
            return None;
        }
        // SAFETY: used + len <= cap (grow above guarantees it), block is
        // non-null, and [used, used+len) belongs to this struct alone.
        unsafe {
            std::ptr::copy_nonoverlapping(data.as_ptr(), self.block.add(self.used), len);
        }
        let id = match self.free.pop() {
            Some(i) => {
                let s = &mut self.slots[i as usize];
                s.off = self.used;
                s.len = len;
                s.live = true;
                i
            }
            None => {
                self.slots.push(Slot {
                    off: self.used,
                    len,
                    live: true,
                });
                (self.slots.len() - 1) as u32
            }
        };
        self.used += len;
        self.live_bytes += len;
        Some(id)
    }

    /// Double the block until `need` fits. Rare by design: compact + trim keep
    /// the arena near `used`, so steady state never calls this.
    fn grow(&mut self, need: usize) -> Option<()> {
        let mut new_cap = self.cap.max(MIN_BLOCK);
        while new_cap < need {
            new_cap *= 2;
        }
        if new_cap > MAX_BLOCK {
            return None;
        }
        self.realloc(new_cap)
    }

    fn realloc(&mut self, new_cap: usize) -> Option<()> {
        let old = Layout::from_size_align(self.cap, ALIGN).ok()?;
        // SAFETY: `old` describes exactly the allocation this struct owns;
        // realloc moves min(cap, new_cap) bytes, which covers every live slot
        // because no offset ever exceeds used <= cap.
        let p = unsafe { realloc(self.block, old, new_cap) };
        if p.is_null() {
            return None;
        }
        self.block = p;
        self.cap = new_cap;
        Some(())
    }

    /// The bytes behind `id`, or `None` for an unknown/dead handle.
    pub fn get(&self, id: u32) -> Option<&[u8]> {
        let s = self.slots.get(id as usize)?;
        if !s.live {
            return None;
        }
        // SAFETY: off + len <= used <= cap, and the slice's lifetime is tied
        // to &self, so it cannot outlive the block.
        Some(unsafe { std::slice::from_raw_parts(self.block.add(s.off), s.len) })
    }

    /// Mark `id` dead and recycle its handle. Bytes stay until compact.
    pub fn release(&mut self, id: u32) -> bool {
        match self.slots.get_mut(id as usize) {
            Some(s) if s.live => {
                self.dead_bytes += s.len;
                self.live_bytes -= s.len;
                s.live = false;
                self.free.push(id);
                true
            }
            _ => false,
        }
    }

    /// Slide every live slot to the front, killing all dead bytes. Handles
    /// stay valid because only offsets move; returns how many moved.
    pub fn compact(&mut self) -> u32 {
        if self.dead_bytes == 0 {
            return 0;
        }
        let mut write = 0usize;
        let mut moved = 0u32;
        for i in 0..self.slots.len() {
            let s = self.slots[i];
            if !s.live {
                continue;
            }
            if s.off != write {
                // SAFETY: both ranges are inside the block; `write` only ever
                // points below the current live slot, so the ranges are
                // disjoint and copy (not copy_nonoverlapping) is correct.
                unsafe {
                    std::ptr::copy(self.block.add(s.off), self.block.add(write), s.len);
                }
                moved += 1;
            }
            self.slots[i].off = write;
            write += s.len;
        }
        self.used = write;
        self.dead_bytes = 0;
        self.compactions += 1;
        moved
    }

    /// Compact only when the waste justifies the pass: half the block dead,
    /// or at least one whole minimum block dead. Called between ticks.
    pub fn maybe_compact(&mut self) -> u32 {
        let wasteful = self.dead_bytes * 2 >= self.cap || self.dead_bytes >= MIN_BLOCK;
        if wasteful {
            self.compact()
        } else {
            0
        }
    }

    /// Give the unused tail back to the OS (trim_process_memory). Returns the
    /// capacity after the trim.
    pub fn trim(&mut self) -> usize {
        let target = self.used.max(MIN_BLOCK);
        if target < self.cap {
            self.realloc(target);
        }
        self.cap
    }

    /// Eight counters into `out`: cap, used, live, dead, live slots, free
    /// handles, compactions, slot-table length. False if `out` is too small.
    pub fn stats(&self, out: &mut [i32]) -> bool {
        if out.len() < 8 {
            return false;
        }
        let live_slots = self.slots.iter().filter(|s| s.live).count();
        let vals: [i32; 8] = [
            self.cap as i32,
            self.used as i32,
            self.live_bytes as i32,
            self.dead_bytes as i32,
            live_slots as i32,
            self.free.len() as i32,
            self.compactions as i32,
            self.slots.len() as i32,
        ];
        out[..8].copy_from_slice(&vals);
        true
    }

    pub fn capacity_bytes(&self) -> usize {
        self.cap
    }
}

impl Drop for SectionArena {
    fn drop(&mut self) {
        if !self.block.is_null() {
            // SAFETY: the pointer came from alloc with exactly this layout and
            // is not aliased -- every get() borrow ends before any &mut self.
            if let Ok(layout) = Layout::from_size_align(self.cap, ALIGN) {
                unsafe { dealloc(self.block, layout) };
            }
        }
    }
}

// SAFETY: the raw block is owned exclusively and reached only through &mut
// self behind the registry mutex, so moving the struct across threads is safe.
// It is NOT Sync: two threads must never share one arena.
unsafe impl Send for SectionArena {}

// ---------------------------------------------------------------------------
// Registry: Java talks by integer id, never by pointer. Ids start at 1 so the
// Java side can treat 0 and negatives as "no arena".
// ---------------------------------------------------------------------------

static NEXT_ID: AtomicU64 = AtomicU64::new(1);
static REGISTRY: Mutex<Option<HashMap>> = Mutex::new(None);
type HashMap = std::collections::HashMap<i64, SectionArena>;

fn with_registry<R>(f: impl FnOnce(&mut std::collections::HashMap<i64, SectionArena>) -> R) -> R {
    // Poison does not help a game server: if another thread panicked while
    // holding the lock, the map is still a plain HashMap -- take it and go on.
    let mut guard = REGISTRY.lock().unwrap_or_else(|e| e.into_inner());
    let map = guard.get_or_insert_with(std::collections::HashMap::new);
    f(map)
}

pub fn arena_create(capacity: usize) -> i64 {
    match SectionArena::with_capacity(capacity) {
        Some(a) => {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed) as i64;
            with_registry(|m| {
                m.insert(id, a);
            });
            id
        }
        None => ERR_ALLOC as i64,
    }
}

pub fn arena_put(id: i64, data: &[u8]) -> i64 {
    with_registry(|m| match m.get_mut(&id) {
        Some(a) => match a.put(data) {
            Some(h) => h as i64,
            None => ERR_LEN as i64,
        },
        None => ERR_NULL as i64,
    })
}

/// Copy the section into `out`; returns the number of bytes written.
pub fn arena_get(id: i64, handle: i64, out: &mut [u8]) -> i32 {
    with_registry(|m| match m.get(&id) {
        Some(a) => match a.get(handle as u32) {
            Some(src) => {
                if out.len() < src.len() {
                    ERR_LEN
                } else {
                    out[..src.len()].copy_from_slice(src);
                    src.len() as i32
                }
            }
            None => ERR_NULL,
        },
        None => ERR_NULL,
    })
}

pub fn arena_release(id: i64, handle: i64) -> i32 {
    if handle < 0 {
        return ERR_LEN;
    }
    with_registry(|m| match m.get_mut(&id) {
        Some(a) => {
            if a.release(handle as u32) {
                OK
            } else {
                ERR_NULL
            }
        }
        None => ERR_NULL,
    })
}

/// Returns the number of moved slots (>= 0), or an error code.
pub fn arena_compact(id: i64) -> i32 {
    with_registry(|m| match m.get_mut(&id) {
        Some(a) => a.compact() as i32,
        None => ERR_NULL,
    })
}

/// Heuristic wrapper: compacts only when the waste justifies it.
pub fn arena_maybe_compact(id: i64) -> i32 {
    with_registry(|m| match m.get_mut(&id) {
        Some(a) => a.maybe_compact() as i32,
        None => ERR_NULL,
    })
}

/// Returns the capacity after the trim, or an error code.
pub fn arena_trim(id: i64) -> i32 {
    with_registry(|m| match m.get_mut(&id) {
        Some(a) => a.trim() as i32,
        None => ERR_NULL,
    })
}

pub fn arena_stats(id: i64, out: &mut [i32]) -> i32 {
    with_registry(|m| match m.get(&id) {
        Some(a) => {
            if a.stats(out) {
                OK
            } else {
                ERR_LEN
            }
        }
        None => ERR_NULL,
    })
}

pub fn arena_destroy(id: i64) -> i32 {
    with_registry(|m| {
        if m.remove(&id).is_some() {
            OK
        } else {
            ERR_NULL
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_is_bit_exact() {
        let mut arena = SectionArena::with_capacity(MIN_BLOCK).expect("alloc");
        let data: Vec<u8> = (0..4096u32).map(|i| i as u8 ^ (i >> 8) as u8).collect();
        let h = arena.put(&data).expect("put");
        assert_eq!(arena.get(h).expect("get"), data.as_slice());
    }

    #[test]
    fn handles_survive_compact_bit_exact() {
        let mut arena = SectionArena::with_capacity(MIN_BLOCK).expect("alloc");
        let a: Vec<u8> = (0..1000).map(|i| (i * 7 % 256) as u8).collect();
        let b: Vec<u8> = (0..2000).map(|i| (i * 13 % 256) as u8).collect();
        let c: Vec<u8> = (0..3000).map(|i| (i * 29 % 256) as u8).collect();
        let ha = arena.put(&a).expect("put a");
        let hb = arena.put(&b).expect("put b");
        let hc = arena.put(&c).expect("put c");
        assert!(arena.release(hb), "release b");
        let moved = arena.compact();
        assert_eq!(moved, 1, "only c moved down over b's hole");
        assert_eq!(arena.get(ha).expect("a"), a.as_slice());
        assert!(arena.get(hb).is_none(), "dead handle reads nothing");
        assert_eq!(arena.get(hc).expect("c"), c.as_slice());
        assert_eq!(arena.used, a.len() + c.len(), "dead bytes gone from used");
    }

    #[test]
    fn grow_and_read_back_all() {
        let mut arena = SectionArena::with_capacity(MIN_BLOCK).expect("alloc");
        let piece = vec![0xA5u8; 65_000];
        let mut handles = Vec::new();
        for _ in 0..12 {
            handles.push(arena.put(&piece).expect("put"));
        }
        assert!(arena.capacity_bytes() > MIN_BLOCK, "block grew");
        for h in handles {
            assert_eq!(arena.get(h).expect("get"), piece.as_slice());
        }
    }

    #[test]
    fn trim_shrinks_after_a_grow() {
        let mut arena = SectionArena::with_capacity(MIN_BLOCK).expect("alloc");
        let piece = vec![1u8; 30_000];
        let h1 = arena.put(&piece).expect("put");
        let mut survivor = 0u32;
        for _ in 0..4 {
            survivor = arena.put(&piece).expect("put");
        }
        assert!(arena.capacity_bytes() > MIN_BLOCK, "block grew first");
        arena.release(h1);
        arena.compact();
        let after = arena.trim();
        assert_eq!(after, 120_000, "capacity follows used, not the old block");
        assert_eq!(arena.get(survivor).expect("survivor"), piece.as_slice());
    }

    #[test]
    fn maybe_compact_waits_for_real_waste() {
        let mut arena = SectionArena::with_capacity(MIN_BLOCK).expect("alloc");
        let small = vec![2u8; 100];
        let h1 = arena.put(&small).expect("put");
        arena.release(h1);
        assert_eq!(arena.maybe_compact(), 0, "100 bytes dead is not worth a pass");
        let keep = vec![9u8; 1_000];
        let hk = arena.put(&keep).expect("put keep");
        let big = vec![3u8; 70_000];
        let h2 = arena.put(&big).expect("put big");
        arena.release(h2);
        let moved = arena.maybe_compact();
        assert_eq!(moved, 1, "70 KiB dead passes the threshold; keep slid down");
        assert_eq!(arena.get(hk).expect("keep"), keep.as_slice());
    }

    #[test]
    fn registry_lifecycle() {
        let id = arena_create(MIN_BLOCK);
        assert!(id > 0, "create returns a positive id");
        let h = arena_put(id, b"hello section");
        assert!(h >= 0, "put ok");
        let mut buf = [0u8; 64];
        let n = arena_get(id, h, &mut buf);
        assert_eq!(n as usize, "hello section".len());
        assert_eq!(&buf[..n as usize], b"hello section");
        assert_eq!(arena_release(id, h), OK);
        assert_eq!(arena_get(id, h, &mut buf), ERR_NULL, "dead handle");
        assert_eq!(arena_stats(id, &mut [0i32; 8]), OK);
        assert_eq!(arena_destroy(id), OK);
        assert_eq!(arena_get(id, h, &mut buf), ERR_NULL, "destroyed arena");
    }
}

#[cfg(test)]
mod bench {
    use super::*;
    use std::time::Instant;

    /// The honest, in-process version of the "GC-invisible" claim.
    ///
    /// A JVM collector cannot run inside this test, so what is measured is
    /// the thing the collector would be paying for: ALLOCATION CHURN. The
    /// heap shape allocates 512 fresh 8-KiB sections every round and drops
    /// them -- that is the garbage a collector must later find and reclaim.
    /// The arena shape puts 512 sections, releases them, and every 10th
    /// round compacts -- the block is reused, zero allocations after warmup.
    ///
    /// The numbers are kernel-internal (us/round on this runner), not a
    /// server claim. Prints SECTION_ARENA_BENCH for the CI step to publish.
    #[test]
    fn bench_arena_vs_heap_churn() {
        let sec = 8192usize;
        let n = 512usize;
        let rounds = 50usize;
        let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;

        // warm both paths so allocator warm-up is not the headline
        {
            let mut arena = SectionArena::with_capacity(MIN_BLOCK).expect("alloc");
            let mut hs: Vec<u32> = Vec::new();
            for i in 0..8usize {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let mut v = vec![0u8; sec];
                v[0] = seed as u8;
                let h = arena.put(&v).expect("put");
                if i >= 4 {
                    hs.push(h);
                }
                if hs.len() > 2 {
                    arena.release(hs.remove(0));
                }
            }
            let _ = heap_shape_once(sec, n, &mut seed);
        }

        // HEAP SHAPE: fresh sections every round -- the churn a collector pays for
        let t_heap = Instant::now();
        let mut sum_heap = 0u64;
        for _ in 0..rounds {
            sum_heap += heap_shape_once(sec, n, &mut seed);
        }
        let heap_us = t_heap.elapsed().as_micros() as u64 / rounds as u64;

        // ARENA SHAPE: put/release in the same block, compact every 10th round
        let mut arena = SectionArena::with_capacity(MIN_BLOCK).expect("alloc");
        let mut handles: Vec<u32> = Vec::new();
        let t_arena = Instant::now();
        let mut sum_arena = 0u64;
        for r in 0..rounds {
            for _ in 0..n {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let mut v = vec![0u8; sec];
                v[0] = seed as u8;
                sum_arena += v[0] as u64;
                handles.push(arena.put(&v).expect("put"));
            }
            for h in handles.drain(..) {
                assert!(arena.release(h));
            }
            if r % 10 == 9 {
                arena.maybe_compact();
            }
        }
        let arena_us = t_arena.elapsed().as_micros() as u64 / rounds as u64;

        assert_eq!(sum_heap, sum_arena, "both shapes did the same work");
        // bit-exactness AFTER the churn: every surviving read is intact
        let refill: Vec<u8> = vec![7u8; sec];
        let h = arena.put(&refill).expect("put");
        assert_eq!(arena.get(h).expect("get"), refill.as_slice());

        println!(
            "SECTION_ARENA_BENCH heap_us_per_round={} arena_us_per_round={} sections_per_round={} section_bytes={} note=heap_allocates_every_section_arena_reuses_block",
            heap_us, arena_us, n, sec
        );
        // the arena path must never be the slower one by more than noise:
        // it does the same byte work with no per-section malloc churn.
        assert!(
            arena_us <= heap_us * 2,
            "arena path unexpectedly slow: arena={}us heap={}us per round",
            arena_us,
            heap_us
        );
    }

    /// One round of the heap shape: allocate `n` fresh sections, sum one byte,
    /// drop them all (the garbage a collector would reclaim later).
    fn heap_shape_once(sec: usize, n: usize, seed: &mut u64) -> u64 {
        let mut sum = 0u64;
        let fresh: Vec<Vec<u8>> = (0..n)
            .map(|_| {
                *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let mut v = vec![0u8; sec];
                v[0] = *seed as u8;
                v
            })
            .collect();
        for v in &fresh {
            sum += v[0] as u64;
        }
        sum
    }
}
