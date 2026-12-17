//! JNI surface for the block-light kernel.
//!
//! Symbol must match `NativeLibrary.lightPropagate` exactly (checked by
//! jni-wiring). One call per dense section, never per cell.

use std::panic::{catch_unwind, AssertUnwindSafe};

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject};

/// FFI: propagate light in place over a `dx*dy*dz` box.
///
/// `opaque` and `light` are `byte[]` handles; `light` holds emitted levels on
/// entry and the propagated levels on exit.
///
/// # Safety
/// Called by the JVM with `env` and `clazz` first. Handles must be non-null
/// and must refer to arrays of at least `dx*dy*dz` bytes.
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_lightPropagate"]
pub unsafe extern "C" fn ohi_light_propagate(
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
    let rc = match catch_unwind(AssertUnwindSafe(move || crate::propagate(o, l, dx, dy, dz))) {
        Ok(v) => v,
        Err(_) => -3,
    };
    if rc == crate::OK {
        lt.commit();
    }
    rc
}
