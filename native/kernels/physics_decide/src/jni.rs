//! JNI surface for the physics decision kernel (#28).
//!
//! Same batch shape as ai_batch/jni.rs: byte[] flags in (read-only),
//! int[] asleep_for in place (written back — Java keeps it across ticks),
//! byte[] out committed on OK. Panic → negative code → Java integrates
//! everything itself this tick (fail-open).

use std::panic::{catch_unwind, AssertUnwindSafe};

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject};

/// FFI: one physics decision pass over the whole lot.
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. Handles must be non-null and
/// refer to arrays of at least `n` elements each.
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_physicsDecideAll"]
pub unsafe extern "C" fn ohi_physics_decide_all(
    env: JniEnv,
    _clazz: JObject,
    flags: JObject,
    asleep_for: JObject,
    tick: i64,
    out: JObject,
    n: i32,
) -> i32 {
    if n <= 0 {
        return crate::OK;
    }
    let n_us = n as usize;
    let f = match jni_common::pin_byte_array(env, flags) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut a = match jni_common::pin_int_array(env, asleep_for) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut o = match jni_common::pin_byte_array(env, out) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    if f.len() < n_us || a.len() < n_us || o.len() < n_us {
        return crate::ERR_LEN;
    }
    let f: &[u8] = unsafe { f.as_slice() };
    let aa: &mut [i32] = unsafe { a.as_slice_mut() };
    let oo: &mut [u8] = unsafe { o.as_slice_mut() };
    let (f, aa, oo) = (&f[..n_us], &mut aa[..n_us], &mut oo[..n_us]);
    let rc = catch_unwind(AssertUnwindSafe(move || {
        crate::decide_physics(f, aa, tick as u64, oo)
    }))
    .unwrap_or(crate::ERR_LEN);
    if rc == crate::OK {
        a.commit();
    }
    rc
}

/// ABI witness (same contract as every other kernel's .so).
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. Reads nothing, writes nothing.
#[export_name = "Java_ro_oxihybrid_core_NativeProbe_nativeAbiVersion"]
pub unsafe extern "C" fn ohi_physics_abi_witness(_env: JniEnv, _clazz: JObject) -> i32 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wake_rules_pinned() {
        assert_eq!(crate::SLEEP_MAX_TICKS, 20);
        assert_eq!(crate::P_FAR, 32);
    }
}
