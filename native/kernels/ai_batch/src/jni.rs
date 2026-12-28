//! JNI surface for the AI decision kernel (#26) — one call per tick for the
//! WHOLE mob lot (batch, not per-entity: the shape where Rust wins).
//!
//! Rules from redstone/src/jni.rs: catch_unwind everywhere, coded refusals
//! instead of faults, `commit` only on OK, and the symbol name derives from
//! `ro.oxihybrid.core.NativeLibrary` (cross-checked by verify_jni_names.py).

use std::panic::{catch_unwind, AssertUnwindSafe};

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject};

/// FFI: one decision pass over the whole mob lot.
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. Handles must be non-null and
/// refer to arrays of at least `n` elements each.
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_aiDecideAll"]
pub unsafe extern "C" fn ohi_ai_decide_all(
    env: JniEnv,
    _clazz: JObject,
    dist2: JObject,
    flags: JObject,
    ids: JObject,
    tick: i64,
    out: JObject,
    n: i32,
) -> i32 {
    if n <= 0 {
        return crate::OK;
    }
    let n_us = n as usize;
    let d = match jni_common::pin_int_array(env, dist2) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let f = match jni_common::pin_byte_array(env, flags) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let i = match jni_common::pin_int_array(env, ids) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut o = match jni_common::pin_byte_array(env, out) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    if d.len() < n_us || f.len() < n_us || i.len() < n_us || o.len() < n_us {
        return crate::ERR_LEN;
    }
    // Slices end before `commit`; the closure captures plain references only.
    let d: &[i32] = unsafe { d.as_slice() };
    let f: &[u8] = unsafe { f.as_slice() };
    let i: &[i32] = unsafe { i.as_slice() };
    let oo: &mut [u8] = unsafe { o.as_slice_mut() };
    let (d, f, i, oo) = (&d[..n_us], &f[..n_us], &i[..n_us], &mut oo[..n_us]);
    let rc = catch_unwind(AssertUnwindSafe(move || {
        crate::decide_all(d, f, i, tick as u64, oo)
    }))
    .unwrap_or(crate::ERR_LEN);
    if rc == crate::OK {
        o.commit();
    }
    rc
}

/// ABI witness (same contract as every other kernel's .so).
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. Reads nothing, writes nothing.
#[export_name = "Java_ro_oxihybrid_core_NativeProbe_nativeAbiVersion"]
pub unsafe extern "C" fn ohi_ai_abi_witness(_env: JniEnv, _clazz: JObject) -> i32 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_shape_pinned() {
        assert_eq!(crate::PATH_BUDGET_PER_TICK, 4);
        assert_eq!(crate::FAR_AI_INTERVAL, 4);
        assert_eq!(crate::FAR_PATH_INTERVAL, 60);
    }
}
