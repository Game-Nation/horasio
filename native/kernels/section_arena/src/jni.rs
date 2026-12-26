//! JNI surface for the section arena (off-heap chunk sections).
//!
//! ONE export, opcode-dispatched: the arena has eight verbs, but the JVM
//! binds symbols at load time, and eight symbols would mean eight chances
//! for a naming mismatch to silently fall back to Java (see afk_idle's doc
//! for the historical ABI bug). A single `sectionArena(op, arg, data, out)`
//! makes the whole surface one symbol that either binds or does not.
//!
//! # Return convention
//!
//! Every op returns `>= 0` on success (the created id, the new handle, the
//! byte count, the moved count, the new capacity) and `< 0` on refusal. A
//! refused op never wrote anything to Java's buffers: pins are released with
//! `JNI_ABORT` on drop, and `commit` happens only after the op succeeded.
//!
//! # Packing
//!
//! Ops that need both the arena id and a handle receive
//! `arg = (id << 32) | handle`; ids are >= 1 and handles < 2^32, so the
//! unpacking is lossless. Ops that need only the id receive `arg = id`.

use std::panic::{catch_unwind, AssertUnwindSafe};

use crate::{
    arena_compact, arena_create, arena_destroy, arena_get, arena_maybe_compact, arena_put,
    arena_release, arena_stats, arena_trim, ERR_LEN, ERR_NULL, ERR_OP, ERR_PANIC,
};

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject};

/// Printed on the first real call, once per process -- a call hook, not a
/// load hook, for the same reason afk_idle gives.
static FIRST_CALL: jni_common::OnceLog = jni_common::OnceLog::new();

pub const OP_CREATE: i32 = 0;
pub const OP_PUT: i32 = 1;
pub const OP_GET: i32 = 2;
pub const OP_RELEASE: i32 = 3;
pub const OP_COMPACT: i32 = 4;
pub const OP_MAYBE_COMPACT: i32 = 5;
pub const OP_TRIM: i32 = 6;
pub const OP_STATS: i32 = 7;
pub const OP_DESTROY: i32 = 8;

/// FFI: the whole arena surface in one symbol.
///
/// # Safety
/// Called by the JVM with `env` and `clazz` first. `data`/`out` are array
/// handles from the same call (or null for the ops that take none); their
/// element types must match the Java declaration exactly.
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_sectionArena"]
pub unsafe extern "C" fn ohi_section_arena(
    env: JniEnv,
    _clazz: JObject,
    op: i32,
    arg: i64,
    data: JObject,
    out: JObject,
) -> i64 {
    match catch_unwind(AssertUnwindSafe(|| dispatch(env, op, arg, data, out))) {
        Ok(v) => v,
        Err(_) => ERR_PANIC as i64,
    }
}

/// Unpack `(id << 32) | handle`. A negative result means Java sent garbage;
/// the caller refuses instead of indexing with it.
fn unpack(arg: i64) -> (i64, i64) {
    let id = arg >> 32;
    let handle = arg & 0xFFFF_FFFF;
    if id <= 0 {
        (-1, handle)
    } else {
        (id, handle)
    }
}

// SAFETY: every array pin happens through jni_common's accessors with the env
// and handles the JVM passed in; no JNI call happens inside a critical
// section except open/close; slices never escape this function.
unsafe fn dispatch(env: JniEnv, op: i32, arg: i64, data: JObject, out: JObject) -> i64 {
    match op {
        OP_CREATE => {
            if arg < 0 {
                return ERR_LEN as i64;
            }
            let id = arena_create(arg as usize);
            if id > 0 && FIRST_CALL.log(
                "section_arena",
                "kernel apelat: arena off-heap creata -- bytes afara din heap-ul GC",
            ) {
                jni_common::log_int("section_arena", arg as usize);
            }
            id
        }
        OP_PUT => {
            let (id, _handle) = unpack(arg);
            if id <= 0 {
                return ERR_NULL as i64;
            }
            let pinned = match jni_common::pin_byte_array(env, data) {
                Ok(p) => p,
                Err(e) => return e.code() as i64,
            };
            // SAFETY: the slice is read only inside this call, before the pin
            // is released, and no intermediate buffer is allocated from it.
            // grow()/realloc() may malloc while the JVM array is pinned --
            // rare by design (compact+trim keep the arena near used) and
            // bounded by MAX_PUT.
            let src = unsafe { pinned.as_slice() };
            arena_put(id, src)
        }
        OP_GET => {
            let (id, handle) = unpack(arg);
            if id <= 0 {
                return ERR_NULL as i64;
            }
            let mut pinned = match jni_common::pin_byte_array(env, data) {
                Ok(p) => p,
                Err(e) => return e.code() as i64,
            };
            // SAFETY: mutable access to the JVM's own buffer, exclusive for
            // the duration of this call.
            let rc = unsafe { arena_get(id, handle, pinned.as_slice_mut()) };
            if rc >= 0 {
                pinned.commit();
            }
            rc as i64
        }
        OP_RELEASE => {
            let (id, handle) = unpack(arg);
            if id <= 0 {
                return ERR_NULL as i64;
            }
            arena_release(id, handle) as i64
        }
        OP_COMPACT => {
            if arg <= 0 {
                return ERR_NULL as i64;
            }
            arena_compact(arg) as i64
        }
        OP_MAYBE_COMPACT => {
            if arg <= 0 {
                return ERR_NULL as i64;
            }
            arena_maybe_compact(arg) as i64
        }
        OP_TRIM => {
            if arg <= 0 {
                return ERR_NULL as i64;
            }
            arena_trim(arg) as i64
        }
        OP_STATS => {
            if arg <= 0 {
                return ERR_NULL as i64;
            }
            let mut pinned = match jni_common::pin_int_array(env, out) {
                Ok(p) => p,
                Err(e) => return e.code() as i64,
            };
            // SAFETY: mutable access to the JVM's own buffer, exclusive for
            // the duration of this call.
            let rc = unsafe { arena_stats(arg, pinned.as_slice_mut()) };
            if rc == crate::OK {
                pinned.commit();
            }
            rc as i64
        }
        OP_DESTROY => {
            if arg <= 0 {
                return ERR_NULL as i64;
            }
            arena_destroy(arg) as i64
        }
        _ => ERR_OP as i64,
    }
}
