//! JNI surface for the GC-free pool (kernel #24).
//!
//! One global pool per process, created once by the mod at boot and reused
//! for the whole run — which is exactly the point: after init, the hot
//! buffers come from here, so the JVM collector has nothing to collect on
//! this path. The rules of `redstone/src/jni.rs` hold: `catch_unwind`
//! everywhere, coded refusals instead of faults, and the symbol names derive
//! from `ro.oxihybrid.core.NativeLibrary` (checked by verify_jni_names.py).

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Mutex;

use crate::{GcFreePool, Handle, OK};

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject, OnceLog};

/// The kernel panicked. The JVM must fall back to Java.
pub const ERR_PANIC: i32 = -3;
/// `gcPoolInit` was called with a shape it cannot hold.
pub const ERR_INIT: i32 = -4;
/// `gcPoolGet` found no free block — fail-open: the caller uses Java this
/// tick and puts the block back on the next one.
pub const ERR_EXHAUSTED: i32 = -5;
/// The pool is not initialised yet.
pub const ERR_NOT_INIT: i32 = -6;

static POOL: Mutex<Option<GcFreePool>> = Mutex::new(None);
static FIRST_USE: OnceLog = OnceLog::new();

/// FFI: creates the process-wide pool. Idempotent: a second call with the
/// same shape returns `2` ("already"), a different shape is refused so the
/// first definition wins and nobody resizes a pool other ticks depend on.
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. No preconditions beyond that.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_gcPoolInit(
    env: JniEnv,
    _clazz: JObject,
    blocks: i64,
    block_bytes: i32,
) -> i32 {
    let _ = env;
    catch_unwind(AssertUnwindSafe(|| {
        if blocks <= 0 || block_bytes <= 0 {
            return ERR_INIT;
        }
        let Ok(mut guard) = POOL.lock() else { return ERR_PANIC };
        if let Some(p) = guard.as_ref() {
            if p.blocks() as i64 == blocks && p.block_bytes() as i32 == block_bytes {
                return 2;
            }
            return ERR_INIT;
        }
        match GcFreePool::new(blocks as usize, block_bytes as usize) {
            Ok(p) => {
                *guard = Some(p);
                OK
            }
            Err(_) => ERR_INIT,
        }
    }))
    .unwrap_or(ERR_PANIC)
}

/// FFI: takes one block, returns its handle (> 0), or negative on
/// exhaustion / not-initialised / panic.
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. The handle is opaque; pass it
/// back to [`Java_ro_oxihybrid_core_NativeLibrary_gcPoolPut`] and friends.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_gcPoolGet(
    env: JniEnv,
    _clazz: JObject,
) -> i64 {
    let _ = env;
    let rc = catch_unwind(AssertUnwindSafe(|| {
        let Ok(mut guard) = POOL.lock() else { return ERR_PANIC as i64 };
        let Some(p) = guard.as_mut() else { return ERR_NOT_INIT as i64 };
        match p.get() {
            Some(Handle(h)) => {
                FIRST_USE.log("gc_free", "native pool active");
                h as i64
            }
            None => ERR_EXHAUSTED as i64,
        }
    }));
    rc.unwrap_or(ERR_PANIC as i64)
}

/// FFI: returns a block to the pool. `0` on success, negative on a bad
/// handle (double-put, out-of-range, zero).
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_gcPoolPut(
    env: JniEnv,
    _clazz: JObject,
    handle: i64,
) -> i32 {
    let _ = env;
    if handle <= 0 {
        return crate::ERR_BAD_ARG;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(mut guard) = POOL.lock() else { return ERR_PANIC };
        let Some(p) = guard.as_mut() else { return ERR_NOT_INIT };
        p.put(Handle(handle as u32))
    }))
    .unwrap_or(ERR_PANIC)
}

/// FFI: blocks currently handed out (for the boot receipt).
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_gcPoolUsed(
    env: JniEnv,
    _clazz: JObject,
) -> i64 {
    let _ = env;
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(guard) = POOL.lock() else { return ERR_PANIC as i64 };
        match guard.as_ref() {
            Some(p) => p.used() as i64,
            None => ERR_NOT_INIT as i64,
        }
    }))
    .unwrap_or(ERR_PANIC as i64)
}

/// FFI: total blocks.
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_gcPoolBlocks(
    env: JniEnv,
    _clazz: JObject,
) -> i64 {
    let _ = env;
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(guard) = POOL.lock() else { return ERR_PANIC as i64 };
        match guard.as_ref() {
            Some(p) => p.blocks() as i64,
            None => ERR_NOT_INIT as i64,
        }
    }))
    .unwrap_or(ERR_PANIC as i64)
}

/// FFI: bytes per block.
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_gcPoolBlockBytes(
    env: JniEnv,
    _clazz: JObject,
) -> i32 {
    let _ = env;
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(guard) = POOL.lock() else { return ERR_PANIC };
        match guard.as_ref() {
            Some(p) => p.block_bytes(),
            None => ERR_NOT_INIT,
        }
    }))
    .unwrap_or(ERR_PANIC)
}

/// ABI witness (same contract as every other kernel's .so).
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. Reads nothing, writes nothing.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeProbe_nativeAbiVersion(
    _env: JniEnv,
    _clazz: JObject,
) -> i32 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jni_surface_codes_not_crashes() {
        unsafe {
            // not initialised yet: every query answers ERR_NOT_INIT
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_gcPoolUsed(
                    std::ptr::null_mut(), std::ptr::null_mut()
                ),
                ERR_NOT_INIT as i64
            );
            // init with a bad shape is a coded refusal
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_gcPoolInit(
                    std::ptr::null_mut(), std::ptr::null_mut(), 0, 64
                ),
                ERR_INIT
            );
            // real init, idempotent second call
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_gcPoolInit(
                    std::ptr::null_mut(), std::ptr::null_mut(), 8, 256
                ),
                OK
            );
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_gcPoolInit(
                    std::ptr::null_mut(), std::ptr::null_mut(), 8, 256
                ),
                2,
                "second init with the same shape = already"
            );
            // get -> handle, put -> OK, put of the same handle again = bad arg
            let h = Java_ro_oxihybrid_core_NativeLibrary_gcPoolGet(
                std::ptr::null_mut(), std::ptr::null_mut()
            );
            assert!(h > 0, "handle is positive");
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_gcPoolPut(
                    std::ptr::null_mut(), std::ptr::null_mut(), h
                ),
                OK
            );
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_gcPoolPut(
                    std::ptr::null_mut(), std::ptr::null_mut(), h
                ),
                crate::ERR_BAD_ARG,
                "double-put refused"
            );
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_gcPoolUsed(
                    std::ptr::null_mut(), std::ptr::null_mut()
                ),
                0,
                "pool back to zero used"
            );
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_gcPoolBlocks(
                    std::ptr::null_mut(), std::ptr::null_mut()
                ),
                8
            );
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_gcPoolBlockBytes(
                    std::ptr::null_mut(), std::ptr::null_mut()
                ),
                256
            );
        }
    }
}
