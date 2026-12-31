//! JNI surface for `oxihybrid-limbo` (kernel #25, PicoLimbo MIT idea).
//!
//! Zero allocations: every encoder writes directly into the caller's pinned
//! `byte[]`. Every entry point checks minimum buffer length and guards with
//! `catch_unwind`.
#![allow(non_snake_case)]

use std::panic::{catch_unwind, AssertUnwindSafe};

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject};

/// Returned when the caller buffer is too small or an argument is invalid.
pub const ERR_BAD_ARG: i32 = -1;
/// Returned if the Rust body panicked; caller must fall back to Java.
pub const ERR_PANIC: i32 = -3;

/// FFI: writes a protocol-754 Keep Alive packet into `out` (needs >= 16 bytes).
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. `out` must refer to a byte array.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_limboKeepalive754(
    env: JniEnv,
    _clazz: JObject,
    out: JObject,
    token: i64,
) -> i32 {
    let mut o_pin = match jni_common::pin_byte_array(env, out) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    if o_pin.len() < 16 {
        return ERR_BAD_ARG;
    }
    let o: &mut [u8] = unsafe { o_pin.as_slice_mut() };
    let n = match catch_unwind(AssertUnwindSafe(move || {
        crate::keepalive_754(o, token as u64)
    })) {
        Ok(v) => v,
        Err(_) => return ERR_PANIC,
    };
    if n == 0 {
        return ERR_BAD_ARG;
    }
    o_pin.commit();
    i32::try_from(n).unwrap_or(ERR_BAD_ARG)
}

/// FFI: writes a protocol-754 Join Game packet into `out` (needs >= 64 bytes).
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. `out` must refer to a byte array.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_limboJoinGame754(
    env: JniEnv,
    _clazz: JObject,
    out: JObject,
    entity_id: i32,
) -> i32 {
    let mut o_pin = match jni_common::pin_byte_array(env, out) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    if o_pin.len() < 64 {
        return ERR_BAD_ARG;
    }
    let o: &mut [u8] = unsafe { o_pin.as_slice_mut() };
    let n = match catch_unwind(AssertUnwindSafe(move || {
        crate::join_game_754(o, entity_id)
    })) {
        Ok(v) => v,
        Err(_) => return ERR_PANIC,
    };
    if n == 0 {
        return ERR_BAD_ARG;
    }
    o_pin.commit();
    i32::try_from(n).unwrap_or(ERR_BAD_ARG)
}

/// FFI: writes a protocol-754 Player Position And Look packet into `out` (needs >= 64 bytes).
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. `out` must refer to a byte array.
#[allow(clippy::too_many_arguments)]
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_limboPosition754(
    env: JniEnv,
    _clazz: JObject,
    out: JObject,
    x: f64,
    y: f64,
    z: f64,
    yaw: f32,
    pitch: f32,
    tp_id: i32,
) -> i32 {
    if tp_id < 0 {
        return ERR_BAD_ARG;
    }
    let mut o_pin = match jni_common::pin_byte_array(env, out) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    if o_pin.len() < 64 {
        return ERR_BAD_ARG;
    }
    let o: &mut [u8] = unsafe { o_pin.as_slice_mut() };
    let n = match catch_unwind(AssertUnwindSafe(move || {
        crate::position_754(o, x, y, z, yaw, pitch, tp_id as u32)
    })) {
        Ok(v) => v,
        Err(_) => return ERR_PANIC,
    };
    if n == 0 {
        return ERR_BAD_ARG;
    }
    o_pin.commit();
    i32::try_from(n).unwrap_or(ERR_BAD_ARG)
}

/// FFI: writes a protocol-754 Disconnect (reconnect) packet into `out` (needs >= RECONNECT_JSON.len() + 16).
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. `out` must refer to a byte array.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_limboKickReconnect754(
    env: JniEnv,
    _clazz: JObject,
    out: JObject,
) -> i32 {
    let mut o_pin = match jni_common::pin_byte_array(env, out) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    if o_pin.len() < crate::RECONNECT_JSON.len() + 16 {
        return ERR_BAD_ARG;
    }
    let o: &mut [u8] = unsafe { o_pin.as_slice_mut() };
    let n = match catch_unwind(AssertUnwindSafe(move || {
        crate::kick_754(o, crate::RECONNECT_JSON)
    })) {
        Ok(v) => v,
        Err(_) => return ERR_PANIC,
    };
    if n == 0 {
        return ERR_BAD_ARG;
    }
    o_pin.commit();
    i32::try_from(n).unwrap_or(ERR_BAD_ARG)
}
