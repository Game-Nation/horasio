//! JNI surface for the physics decision kernel (#28).
//!
//! The binding mirrors the `afkDecideAll` pattern exactly — pin,
//! bounds-check against `n`, decide under `catch_unwind`, commit only on
//! `OK` — because that pattern already survived contact with a real JVM.
//! `asleepFor` is in/out: the kernel writes it in place and the write is
//! committed back to Java only on success.

use std::panic::{catch_unwind, AssertUnwindSafe};

use crate::decide_all;

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject};

/// Printed on the first real call, once per process.
static FIRST_CALL: jni_common::OnceLog = jni_common::OnceLog::new();

/// FFI: one physics decision pass over `n` entities.
///
/// Returns `OK` (0), writes `n` verdict bytes into `out` and updates
/// `asleepFor` in place, or a negative code meaning "run the Java path for
/// the whole batch" (in which case neither buffer is modified).
///
/// # Safety
/// Called by the JVM with `env` and `clazz` first. Every array handle must
/// be non-null, and `n` must not exceed any of their lengths. The argument
/// count is the ABI and is guarded by tools/ci/verify_arg_counts.py.
#[allow(clippy::too_many_arguments)]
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
        return crate::ERR_LEN;
    }
    let n = n as usize;

    let flags = match jni_common::pin_byte_array(env, flags) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut asleep = match jni_common::pin_int_array(env, asleep_for) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut out = match jni_common::pin_byte_array(env, out) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };

    if flags.len() < n || asleep.len() < n || out.len() < n {
        return crate::ERR_LEN;
    }

    // SAFETY: lengths were just checked against `n`; the three arrays are
    // distinct objects allocated by the Java side; no slice escapes.
    let rc = unsafe {
        match catch_unwind(AssertUnwindSafe(|| {
            decide_all(
                &flags.as_slice()[..n],
                &mut asleep.as_slice_mut()[..n],
                tick,
                &mut out.as_slice_mut()[..n],
            )
        })) {
            Ok(v) => v,
            Err(_) => crate::ERR_PANIC,
        }
    };

    if rc == crate::OK {
        asleep.commit();
        out.commit();
        FIRST_CALL.log(
            "physics_decide",
            "kernel apelat: decizia de fizica pe tot lotul, odihnă numarată în loc",
        );
    }
    rc
}
