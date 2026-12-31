//! JNI surface for the full light engine (kernel #23).
//!
//! Same shape as `kernels/light/src/jni.rs` (bytes in, bytes out, one call
//! per dense box): pin both arrays, run the kernel inside `catch_unwind`,
//! commit only on `OK`. `opaque` is read-only; `light` is written back.
//!
//! The rule from `spatial_hash/jni.rs` that used to be broken there holds
//! here by construction: a Java `byte[]` argument is a *handle*, not a
//! pointer, so the parameters are `JObject`s — the JVM puts `env` first and
//! this file never reads `env` as data.

use std::panic::catch_unwind;
use std::panic::AssertUnwindSafe;

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject};

/// FFI: full light propagate (sky + block) over a `dx*dy*dz` box, in place.
///
/// `light` holds block-source levels on entry (0..=15) and the final light
/// levels on exit; `y = dy-1` is the sky boundary of the box.
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. Handles must be non-null and
/// must refer to arrays of at least `dx*dy*dz` bytes.
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_lightFullPropagate"]
pub unsafe extern "C" fn ohi_light_full_propagate(
    env: JniEnv,
    _clazz: JObject,
    opaque: JObject,
    light: JObject,
    dx: i32,
    dy: i32,
    dz: i32,
) -> i32 {
    if dx <= 0 || dy <= 0 || dz <= 0 {
        return crate::ERR_DIM;
    }
    let (dx, dy, dz) = (dx as usize, dy as usize, dz as usize);
    let n = match dx.checked_mul(dy).and_then(|v| v.checked_mul(dz)) {
        Some(v) => v,
        None => return crate::ERR_DIM,
    };
    let op = match jni_common::pin_byte_array(env, opaque) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut lt = match jni_common::pin_byte_array(env, light) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    if op.len() < n || lt.len() < n {
        return crate::ERR_LEN;
    }
    // Slices are taken outside the closure so the borrow of `lt` ends before
    // `commit`, and the closure only captures plain references.
    let o: &[u8] = unsafe { op.as_slice() };
    let l: &mut [u8] = unsafe { lt.as_slice_mut() };
    let (o, l) = (&o[..n], &mut l[..n]);
    let rc =
        catch_unwind(AssertUnwindSafe(move || crate::propagate_full(o, l, dx, dy, dz)))
            .unwrap_or(crate::ERR_PANIC);
    if rc == crate::OK {
        lt.commit();
    }
    rc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jni_contract_matches_java_declaration() {
        // The symbol name is checked by bench/verify_jni_names.py on every
        // push; this keeps the ABI version pinned next to it.
        assert_eq!(crate::ABI_VERSION, 1);
    }
}
