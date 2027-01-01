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

/// FFI: one A* plan over an int grid (rs-248).
///
/// `grid` — 0 = walkable, anything else = blocked; `coords` =
/// `{sx, sy, tx, ty}` 0-based; `out` must hold at least `w * h` ints.
/// Returns the node count (> 0), or a negative fail-open code: `ERR_LEN`
/// (-1) bad shape, [`ERR_BOUNDS`] (-5) grid above the cell cap,
/// `ERR_NO_PATH` (-4) unreachable, `ERR_PANIC` (-3) kernel panicked —
/// in every negative case Java paths for itself with vanilla.
///
/// # Safety
/// Called by the JVM with `env` and `clazz` first. Every array handle must
/// be non-null, and `w * h` must not exceed the grid or out lengths.
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_aiAstarPlan"]
pub unsafe extern "C" fn ohi_ai_astar_plan(
    env: JniEnv,
    _clazz: JObject,
    grid: JObject,
    coords: JObject,
    out: JObject,
    w: i32,
    h: i32,
) -> i32 {
    if w <= 0 || h <= 0 {
        return crate::ERR_LEN;
    }
    let cells = w as usize * h as usize;
    if cells > crate::path::ASTAR_MAX_CELLS {
        return crate::path::ERR_BOUNDS;
    }
    let grid_arr = match jni_common::pin_int_array(env, grid) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let coords_arr = match jni_common::pin_int_array(env, coords) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut out = match jni_common::pin_int_array(env, out) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    if grid_arr.len() < cells || coords_arr.len() < 4 || out.len() < cells {
        return crate::ERR_LEN;
    }

    // SAFETY: lengths were just checked; the three arrays are distinct
    // objects allocated by the Java side; no slice escapes.
    let rc = unsafe {
        match catch_unwind(AssertUnwindSafe(|| {
            crate::path::astar_plan(
                &grid_arr.as_slice()[..cells],
                coords_arr.as_slice(),
                &mut out.as_slice_mut()[..cells],
                w as usize,
                h as usize,
            )
        })) {
            Ok(v) => v,
            Err(_) => crate::ERR_PANIC,
        }
    };

    if rc > 0 {
        out.commit();
        FIRST_CALL.log(
            "ai_astar",
            "kernel apelat: plan A* pe grid intreg, indici pachetati",
        );
    }
    rc
}
