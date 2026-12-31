//! JNI surface for `nbt_tape` (kernel #30, clean-room simdnbt-style linear walk).
//!
//! Zero allocations, full bounds checks, `catch_unwind` guard on entry.
#![allow(non_snake_case)]

use std::panic::{catch_unwind, AssertUnwindSafe};

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject};

/// Returned if the Rust body panicked; caller must fall back to Java.
pub const ERR_PANIC: i32 = -3;

/// FFI: validates a raw NBT payload before Java deserializes it into a tree.
///
/// Writes `1` (`O_VALID`) or `0` (`O_INVALID`) to `out[0]` and returns `0` on
/// success, or negative on contract/panic error.
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. Handles must refer to byte arrays.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_nbtVerify(
    env: JniEnv,
    _clazz: JObject,
    data: JObject,
    out: JObject,
) -> i32 {
    let d_pin = match jni_common::pin_byte_array(env, data) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut o_pin = match jni_common::pin_byte_array(env, out) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let d: &[u8] = unsafe { d_pin.as_slice() };
    let o: &mut [u8] = unsafe { o_pin.as_slice_mut() };
    let rc = catch_unwind(AssertUnwindSafe(move || crate::verify_nbt(d, o)))
        .unwrap_or(ERR_PANIC);
    if rc == crate::OK {
        o_pin.commit();
    }
    rc
}
