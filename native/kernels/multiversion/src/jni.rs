//! JNI surface for `multiversion` (kernel #29, PicoLimbo MIT + Soulshale ideas).
//!
//! Zero allocations, `catch_unwind` guard on entry.
#![allow(non_snake_case)]

use std::panic::{catch_unwind, AssertUnwindSafe};

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject};

/// Returned if the Rust body panicked; caller must fall back to Java.
pub const ERR_PANIC: i32 = -3;

/// FFI: maps a client protocol number to 0 (forward), 1 (limbo), or negative (kick).
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. No preconditions beyond that.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_mvMapProtocol(
    _env: JniEnv,
    _clazz: JObject,
    protocol: i32,
) -> i32 {
    catch_unwind(AssertUnwindSafe(|| crate::map_protocol(protocol)))
        .unwrap_or(ERR_PANIC)
}

/// FFI: reads the protocol VarInt from a raw handshake body without allocating.
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. `body` must refer to a byte array.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_mvReadProtocol(
    env: JniEnv,
    _clazz: JObject,
    body: JObject,
) -> i32 {
    let b_pin = match jni_common::pin_byte_array(env, body) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let b: &[u8] = unsafe { b_pin.as_slice() };
    catch_unwind(AssertUnwindSafe(move || crate::read_protocol(b)))
        .unwrap_or(ERR_PANIC)
}
