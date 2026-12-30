//! JNI surface for the AI decision kernel (#26).
//!
//! The JVM calls a static native as `fn(env, clazz, <Java parameters>)`;
//! arrays arrive as **handles**, not pointers. The binding mirrors the
//! `afkDecideAll` pattern exactly — pin, bounds-check against `n`, decide
//! under `catch_unwind`, commit only on `OK` — because that pattern already
//! survived contact with a real JVM.

use std::panic::{catch_unwind, AssertUnwindSafe};

use crate::decide_all;

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject};

/// Printed on the first real call, once per process.
static FIRST_CALL: jni_common::OnceLog = jni_common::OnceLog::new();

/// FFI: one AI decision pass over `n` entities.
///
/// Returns `OK` (0) and writes `n` verdict bytes into `out`, or a negative
/// code meaning "run the Java path for the whole batch".
///
/// # Safety
/// Called by the JVM with `env` and `clazz` first. Every array handle must
/// be non-null, and `n` must not exceed any of their lengths. The argument
/// count is the ABI and is guarded by tools/ci/verify_arg_counts.py.
#[allow(clippy::too_many_arguments)]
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
        return crate::ERR_LEN;
    }
    let n = n as usize;

    let dist = match jni_common::pin_int_array(env, dist2) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let flags = match jni_common::pin_byte_array(env, flags) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let ids = match jni_common::pin_int_array(env, ids) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut out = match jni_common::pin_byte_array(env, out) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };

    if dist.len() < n || flags.len() < n || ids.len() < n || out.len() < n {
        return crate::ERR_LEN;
    }

    // SAFETY: lengths were just checked against `n`; the four arrays are
    // distinct objects allocated by the Java side; no slice escapes.
    let rc = unsafe {
        match catch_unwind(AssertUnwindSafe(|| {
            decide_all(
                &dist.as_slice()[..n],
                &flags.as_slice()[..n],
                &ids.as_slice()[..n],
                tick,
                &mut out.as_slice_mut()[..n],
            )
        })) {
            Ok(v) => v,
            Err(_) => crate::ERR_PANIC,
        }
    };

    if rc == crate::OK {
        out.commit();
        FIRST_CALL.log(
            "ai_decide",
            "kernel apelat: decizia AI pe tot lotul, verdict pe fiecare entitate",
        );
    }
    rc
}
