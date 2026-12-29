//! JNI surface for the hopper decision kernel (#27).
//!
//! Same batch shape as ai_batch/jni.rs and physics_decide/jni.rs:
//! int[] cooldown in place (written back — Java keeps it across ticks),
//! byte[] can in (read-only), byte[] out committed on OK. Panic → negative
//! code → Java runs the vanilla hopper tick this time (fail-open).
//!
//! The kernel writes both `cooldown` and `out` through the pinned slices;
//! `commit()` is only needed for the int[] (elements-copy) — the byte[]
//! pins are direct JVM memory (critical), already visible on return.

use std::panic::{catch_unwind, AssertUnwindSafe};

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject};

/// FFI: one hopper decision pass over the whole lot.
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. Handles must be non-null and
/// refer to arrays of at least `n` elements each.
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_hoppersDecideAll"]
pub unsafe extern "C" fn ohi_hoppers_decide_all(
    env: JniEnv,
    _clazz: JObject,
    cooldown: JObject,
    can: JObject,
    out: JObject,
    n: i32,
) -> i32 {
    if n <= 0 {
        return crate::OK;
    }
    let n_us = n as usize;
    let c = match jni_common::pin_int_array(env, cooldown) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let cv = match jni_common::pin_byte_array(env, can) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let o = match jni_common::pin_byte_array(env, out) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    if c.len() < n_us || cv.len() < n_us || o.len() < n_us {
        return crate::ERR_LEN;
    }
    let cc: &mut [i32] = unsafe { c.as_slice_mut() };
    let cvv: &[u8] = unsafe { cv.as_slice() };
    let oo: &mut [u8] = unsafe { o.as_slice_mut() };
    let (cc, cvv, oo) = (&mut cc[..n_us], &cvv[..n_us], &mut oo[..n_us]);
    let rc = catch_unwind(AssertUnwindSafe(move || {
        crate::decide_hoppers(cc, cvv, oo)
    }))
    .unwrap_or(crate::ERR_LEN);
    if rc == crate::OK {
        c.commit();
    }
    rc
}

/// ABI witness (same contract as every other kernel's .so).
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. Reads nothing, writes nothing.
#[export_name = "Java_ro_oxihybrid_core_NativeProbe_nativeAbiVersion"]
pub unsafe extern "C" fn ohi_hoppers_abi_witness(_env: JniEnv, _clazz: JObject) -> i32 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vanilla_cooldown_pinned() {
        assert_eq!(crate::HOPPER_COOLDOWN, 8);
        assert_eq!(crate::O_PULL, 1);
        assert_eq!(crate::O_PUSH, 2);
        assert_eq!(crate::O_IDLE, 4);
    }
}
