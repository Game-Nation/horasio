//! Off-heap `key -> bytes` store — the GC-invisibility cornerstone (D-011).
//!
//! # The idea, one sentence
//! Java hands a static blob (lang table, recipe index, structure, sprite) to
//! this store ONCE, drops its own copy, and from then on reads it back through
//! a direct buffer — so the heap the JVM's collector walks no longer contains
//! the blob, and the collector has almost nothing left to do.
//!
//! # Provenance, honestly
//! The pattern is harvested from ForgeRust v1.0.0 (StructureStore / CookedStore
//! / LangStore / SpriteStore, decompiled 2026-12-22, all-rights-reserved — so
//! NO code was copied: this is a clean-room MIT implementation of the same
//! idea, exactly like entity_cull was for horizon-simd). The rule it keeps:
//! zero upcalls (R-700) — Java initiates every transfer, Rust never calls in.
//!
//! # Contract
//! * `capacity` is a BYTE budget for values; exceeding it refuses the `put`
//!   (negative code), never silently evicts — eviction policy belongs to the
//!   caller, which knows whether a lang table may be dropped.
//! * Overwrites account for the delta: replacing a 10-byte value with a
//!   4-byte one frees 6 bytes.
//! * Keys are `u64`. The Java side decides what a key means (FNV-1a of a
//!   resource name, a registry id, a packed pair) — this store never guesses.
//! * Thread-safe through the JNI layer's single `Mutex`; contention is one
//!   uncontended lock per explicit get/put, not per tick.

use std::collections::HashMap;

/// Contract version; the Java side refuses an `.so` it does not recognise.
pub const ABI_VERSION: i32 = 1;

/// `put` would exceed the byte budget.
pub const ERR_CAPACITY: i32 = -2;
/// `get`/`remove` found nothing under that key.
pub const ERR_MISSING: i32 = -3;
/// The kernel panicked; the JVM must fall back to Java.
pub const ERR_PANIC: i32 = -4;
/// A buffer handle was null or unreadable.
pub const ERR_BAD_BUFFER: i32 = -5;
/// A length was negative or larger than the buffer it names.
pub const ERR_LEN: i32 = -6;

/// Off-heap-by-ownership store. Values are plain `Vec<u8>` living in Rust's
/// heap, outside every JVM generation — invisible to the collector by
/// construction, not by tuning.
#[derive(Default)]
pub struct Store {
    map: HashMap<u64, Vec<u8>>,
    used: usize,
    capacity: usize,
}

impl Store {
    pub fn with_capacity(capacity: usize) -> Self {
        Store { map: HashMap::new(), used: 0, capacity }
    }

    /// Insert or overwrite. Fails only when the byte budget would break.
    ///
    /// The `Err(())` is deliberate, not laziness: the caller (the JNI layer)
    /// maps it to the public `ERR_CAPACITY` code and nothing else can go
    /// wrong here, so a unit error is the honest signature. Allowed for
    /// clippy because the build denies warnings (`-D clippy::result_unit_err`
    /// fired in the mod-jar/hold build and took both down, 2026-12-22).
    #[allow(clippy::result_unit_err)]
    pub fn put(&mut self, key: u64, bytes: &[u8]) -> Result<(), ()> {
        let old = self.map.get(&key).map_or(0, |v| v.len());
        let new_used = self.used - old + bytes.len();
        if new_used > self.capacity {
            return Err(());
        }
        self.used = new_used;
        self.map.insert(key, bytes.to_vec());
        Ok(())
    }

    pub fn get(&self, key: u64) -> Option<&[u8]> {
        self.map.get(&key).map(|v| v.as_slice())
    }

    /// Returns true if a value was removed.
    pub fn remove(&mut self, key: u64) -> bool {
        if let Some(v) = self.map.remove(&key) {
            self.used -= v.len();
            true
        } else {
            false
        }
    }

    pub fn clear(&mut self) {
        self.map.clear();
        self.used = 0;
    }

    pub fn entries(&self) -> usize { self.map.len() }
    pub fn used(&self) -> usize { self.used }
    pub fn capacity(&self) -> usize { self.capacity }
}

/// FNV-1a 64 — the key helper the Java side mirrors for resource names.
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

// THE JNI SURFACE WAS NEVER COMPILED. jni.rs has exported every store symbol
// since aac8bd1, but this file never declared the module, so the .so carried
// no Java_ro_oxihybrid_core_NativeLibrary_store* at all and every Java call
// failed with UnsatisfiedLinkError (#668: "simbolul nu se leaga"). Same
// pattern as packet_zlib/afk_idle: `pub mod jni;` at the end of lib.rs.
pub mod jni;
