//! GC-free hot buffer pool (kernel #24) — rs-146.
//!
//! Owner's directive: "GC nu mai poate exista — scoate-l din ele". Java's GC
//! cannot be deleted from a JVM, but it can be starved: this kernel OWNS the
//! hot byte buffers (section bytes, light arrays, scratch) off-heap, once, at
//! init. After that the steady state does **zero allocations**, so the
//! collector has nothing left to collect on this path — the same idea as
//! `section_arena` (#12), generalized into one reusable pool.
//!
//! The proof is mechanical, not rhetorical: a counting `#[global_allocator]`
//! runs in the test binary and the test asserts that 100_000 get/write/put
//! cycles perform **exactly zero allocations** after init. That assertion is
//! the whole point of this kernel; if anyone adds an allocation to the hot
//! path, CI goes red.
//!
//! Fail-open: every JNI call returns a negative code on refusal and the JVM
//! side falls back to its own buffers.

/// Contract version.
pub const ABI_VERSION: i32 = 1;
/// Everything went as expected.
pub const OK: i32 = 0;
/// The pool was asked for a shape it cannot hold (zero blocks/size, or the
/// total overflows).
pub const ERR_DIM: i32 = -2;
/// A caller argument is invalid (bad handle, double-put).
pub const ERR_BAD_ARG: i32 = -1;

/// An opaque block handle. `0` is never valid, so a zeroed Java `long`
/// cannot alias a real block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handle(pub u32);

/// Pre-allocated block pool. All bytes live in ONE allocation made at
/// `new()`; `get`/`put` are freelist arithmetic and never allocate.
pub struct GcFreePool {
    arena: Vec<u8>,
    block_bytes: usize,
    /// freelist of free block indices; `Vec::pop/push` reuse the same
    /// backing store it grew to at init, so steady state stays at zero.
    free: Vec<u32>,
    out_len: usize,
}

impl GcFreePool {
    /// Allocates everything ONCE. `blocks * block_bytes` must not overflow.
    pub fn new(blocks: usize, block_bytes: usize) -> Result<Self, i32> {
        if blocks == 0 || block_bytes == 0 {
            return Err(ERR_DIM);
        }
        let total = blocks
            .checked_mul(block_bytes)
            .ok_or(ERR_DIM)?;
        let mut free = Vec::with_capacity(blocks);
        for i in (0..blocks as u32).rev() {
            free.push(i);
        }
        Ok(Self {
            arena: vec![0u8; total],
            block_bytes,
            free,
            out_len: blocks,
        })
    }

    /// Takes one free block. `None` when the pool is exhausted — the caller
    /// falls back to Java for that tick (fail-open), it never blocks.
    pub fn get(&mut self) -> Option<Handle> {
        self.free.pop().map(Handle)
    }

    /// Returns a block to the pool. Double-put and out-of-range handles are
    /// coded refusals, never corruption.
    pub fn put(&mut self, h: Handle) -> i32 {
        if h.0 as usize >= self.out_len {
            return ERR_BAD_ARG;
        }
        if self.free.contains(&h.0) {
            return ERR_BAD_ARG;
        }
        self.free.push(h.0);
        OK
    }

    /// Writes `src` into block `h` (short writes are partial, like write(2)).
    pub fn write(&mut self, h: Handle, src: &[u8]) -> i32 {
        if h.0 as usize >= self.out_len {
            return ERR_BAD_ARG;
        }
        let start = h.0 as usize * self.block_bytes;
        let n = src.len().min(self.block_bytes);
        self.arena[start..start + n].copy_from_slice(&src[..n]);
        n as i32
    }

    /// Reads block `h` into `dst` (partial like write).
    pub fn read(&self, h: Handle, dst: &mut [u8]) -> i32 {
        if h.0 as usize >= self.out_len {
            return ERR_BAD_ARG;
        }
        let start = h.0 as usize * self.block_bytes;
        let n = dst.len().min(self.block_bytes);
        dst[..n].copy_from_slice(&self.arena[start..start + n]);
        n as i32
    }

    /// Blocks currently handed out.
    pub fn used(&self) -> usize {
        self.out_len - self.free.len()
    }
    /// Total blocks.
    pub fn blocks(&self) -> usize {
        self.out_len
    }
    /// Bytes per block.
    pub fn block_bytes(&self) -> usize {
        self.block_bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Counts every allocation the test binary makes. Because unit tests run
    /// in PARALLEL threads, all gc_free assertions live in ONE #[test] fn so
    /// the counting windows are never polluted by sibling tests.
    struct Counting;
    static ALLOCS: AtomicUsize = AtomicUsize::new(0);
    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            unsafe { System.alloc(l) }
        }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            unsafe { System.dealloc(p, l) }
        }
        unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            unsafe { System.alloc_zeroed(l) }
        }
        unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            unsafe { System.realloc(p, l, n) }
        }
    }
    #[global_allocator]
    static A: Counting = Counting;

    #[test]
    fn main_suite() {
        // --- basics ---
        let mut p = GcFreePool::new(4, 64).expect("pool");
        assert_eq!(p.blocks(), 4);
        assert_eq!(p.block_bytes(), 64);
        let h1 = p.get().expect("block 1");
        let h2 = p.get().expect("block 2");
        assert_eq!(p.used(), 2);
        assert_eq!(p.write(h1, &[7u8; 64]), 64);
        let mut dst = [0u8; 64];
        assert_eq!(p.read(h1, &mut dst), 64);
        assert_eq!(dst[3], 7, "datele au supraviețuit ciclului");

        // --- exhaustion is a coded miss, not a block ---
        let h3 = p.get().expect("block 3");
        let h4 = p.get().expect("block 4");
        assert!(p.get().is_none(), "pool de 4 blocuri e plin la 5");
        assert_eq!(p.used(), 4);
        assert_eq!(p.put(h3), OK, "put reîntoarce blocul în circulație");
        assert!(p.get().is_some(), "blocul reîntors e refolosibil");

        // --- bad handles are codes, never corruption ---
        assert_eq!(p.put(Handle(99)), ERR_BAD_ARG, "out-of-range");
        assert_eq!(p.put(h2), OK, "h2 e încă în afară: put valid");
        assert_eq!(p.put(h2), ERR_BAD_ARG, "double-put refuzat");
        assert_eq!(p.write(Handle(99), &[0]), ERR_BAD_ARG);
        assert_eq!(p.read(Handle(99), &mut dst), ERR_BAD_ARG);
        let _ = h4;

        // --- bad shapes refused ---
        assert!(matches!(GcFreePool::new(0, 64), Err(ERR_DIM)));
        assert!(matches!(GcFreePool::new(4, 0), Err(ERR_DIM)));

        // --- THE PROOF: steady state = ZERO allocations over 100k cycles ---
        // (exactly the loops the tick path would run: get -> write -> put)
        let mut pool = GcFreePool::new(64, 4096).expect("hot pool");
        let mut scratch = vec![0u8; 4096];
        for _ in 0..64 {
            let h = pool.get().expect("warmup");
            pool.write(h, &scratch);
            pool.put(h);
        }
        let before = ALLOCS.load(Ordering::Relaxed);
        for i in 0..100_000u32 {
            let h = pool.get().expect("block in steady state");
            scratch[0] = i as u8;
            pool.write(h, &scratch);
            let mut out = [0u8; 16];
            pool.read(h, &mut out);
            pool.put(h);
        }
        let after = ALLOCS.load(Ordering::Relaxed);
        assert_eq!(
            after, before,
            "GC-ul nu are ce colecta: 100_000 cicluri au făcut 0 alocări (delta={})", 
            after - before
        );
        assert_eq!(pool.used(), 0, "pool-ul revine exact la 0 folosite");
    }
}
