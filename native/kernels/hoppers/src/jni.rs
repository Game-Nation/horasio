//! JNI surface for the hopper timing decision kernel (#27).
//!
//! The binding mirrors the `afkDecideAll` pattern exactly — pin,
//! bounds-check against `n`, decide under `catch_unwind`, commit only on
//! `OK`. `cooldown` is in/out: the kernel decays or re-arms it in place and
//! the write is committed back to Java only on success.

use std::panic::{catch_unwind, AssertUnwindSafe};

use crate::decide_all;

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject};

/// Printed on the first real call, once per process.
static FIRST_CALL: jni_common::OnceLog = jni_common::OnceLog::new();

/// FFI: one hopper timing pass over `n` hoppers.
///
/// Returns `OK` (0), writes `n` verdict bytes into `out` and updates
/// `cooldown` in place, or a negative code meaning "run the Java path for
/// the whole batch" (in which case neither buffer is modified).
///
/// # Safety
/// Called by the JVM with `env` and `clazz` first. Every array handle must
/// be non-null, and `n` must not exceed any of their lengths. The argument
/// count is the ABI and is guarded by tools/ci/verify_arg_counts.py.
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
        return crate::ERR_LEN;
    }
    let n = n as usize;

    let mut cd = match jni_common::pin_int_array(env, cooldown) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let can = match jni_common::pin_byte_array(env, can) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut out = match jni_common::pin_byte_array(env, out) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };

    if cd.len() < n || can.len() < n || out.len() < n {
        return crate::ERR_LEN;
    }

    // SAFETY: lengths were just checked against `n`; the three arrays are
    // distinct objects allocated by the Java side; no slice escapes.
    let rc = unsafe {
        match catch_unwind(AssertUnwindSafe(|| {
            decide_all(
                &mut cd.as_slice_mut()[..n],
                &can.as_slice()[..n],
                &mut out.as_slice_mut()[..n],
            )
        })) {
            Ok(v) => v,
            Err(_) => crate::ERR_PANIC,
        }
    };

    if rc == crate::OK {
        cd.commit();
        out.commit();
        FIRST_CALL.log(
            "hoppers",
            "kernel apelat: timingul hopperelor pe tot lotul, cooldown în loc",
        );
    }
    rc
}
