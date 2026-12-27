//! JNI surface for the tracker-delta kernel. Same three rules as the other
//! kernels: no panic escapes, no allocation per call beyond a reused scratch,
//! and only the arrays passed in are touched.
//!
//! Java signature (class `ro.oxihybrid.tracker.NativeTracker`):
//!   static native int step(double[] players, double[] entities, double radius2,
//!                          long[] state, int[] out);
//! `out` holds two ints per delta: `out[2k] = entity`, `out[2k+1] = player*2 + (tracked ? 1 : 0)`.
//! Return value: number of deltas (>= 0), or a negative code meaning "use Java".

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Mutex;

use crate::{chunk_step, step, Delta};

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject};

pub const ERR_LAYOUT: i32 = -1;
pub const ERR_PANIC: i32 = -2;
pub const ERR_CAPACITY: i32 = -3;

static FIRST_CALL: jni_common::OnceLog = jni_common::OnceLog::new();

/// Reused across calls: grows to the peak delta count, never shrinks.
static SCRATCH: Mutex<Vec<Delta>> = Mutex::new(Vec::new());

/// # Safety
/// Called by the JVM with `env` and `clazz` first. Array lengths are read from
/// the JVM, never trusted from the caller.
#[export_name = "Java_ro_oxihybrid_tracker_NativeTracker_step"]
pub unsafe extern "C" fn ohi_tracker_step(
    env: JniEnv,
    _clazz: JObject,
    players: JObject,
    entities: JObject,
    radius2: f64,
    state: JObject,
    out: JObject,
) -> i32 {
    let players = match jni_common::pin_double_array(env, players) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let entities = match jni_common::pin_double_array(env, entities) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut state = match jni_common::pin_long_array(env, state) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut out = match jni_common::pin_int_array(env, out) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };

    // SAFETY: lengths come from the JVM; arrays are distinct objects; no slice
    // escapes the closure below.
    let rc = unsafe {
        let p = players.as_slice();
        let e = entities.as_slice();
        let st_i64 = state.as_slice_mut();
        // i64 and u64 have identical layout; the bitset is opaque to Java.
        let st = std::slice::from_raw_parts_mut(st_i64.as_mut_ptr() as *mut u64, st_i64.len());
        let o = out.as_slice_mut();
        catch_unwind(AssertUnwindSafe(|| {
            let mut scratch = match SCRATCH.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            scratch.clear();
            match step(p, e, radius2, st, &mut scratch) {
                Err(_) => ERR_LAYOUT,
                Ok(n) => {
                    if 2 * n > o.len() {
                        return ERR_CAPACITY;
                    }
                    for (k, d) in scratch.iter().enumerate() {
                        o[2 * k] = d.entity as i32;
                        o[2 * k + 1] = (d.player as i32) * 2 + i32::from(d.tracked);
                    }
                    n as i32
                }
            }
        }))
        .unwrap_or(ERR_PANIC)
    };

    if rc >= 0 {
        state.commit();
        out.commit();
        FIRST_CALL.log("tracker_delta", "kernel apelat: delta-uri de tracking (paritate cu oracolul Java)");
    }
    rc
}

/// Batched vanilla chunk-rule step. Java signature (class `ro.oxihybrid.tracker.NativeTracker`):
///   static native int chunkStep(double[] players, double[] entities, double[] passengerRanges,
///                               int[] entityOk, int viewDistance, long[] state, int[] out);
/// Same `out` layout and return contract as `step`.
///
/// # Safety
/// Called by the JVM with a valid `JniEnv` and array references, as for `step`;
/// the arrays are read only within their lengths.
#[export_name = "Java_ro_oxihybrid_tracker_NativeTracker_chunkStep"]
pub unsafe extern "C" fn ohi_tracker_chunk_step(
    env: JniEnv,
    _clazz: JObject,
    players: JObject,
    entities: JObject,
    passenger_ranges: JObject,
    entity_ok: JObject,
    view_distance: i32,
    state: JObject,
    out: JObject,
) -> i32 {
    let players = match jni_common::pin_double_array(env, players) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let entities = match jni_common::pin_double_array(env, entities) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let ranges = match jni_common::pin_double_array(env, passenger_ranges) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let ok = match jni_common::pin_int_array(env, entity_ok) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut state = match jni_common::pin_long_array(env, state) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut out = match jni_common::pin_int_array(env, out) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };

    // SAFETY: as in ohi_tracker_step; no slice escapes the closure below.
    let rc = unsafe {
        let p = players.as_slice();
        let e = entities.as_slice();
        let r = ranges.as_slice();
        let k = ok.as_slice();
        let st_i64 = state.as_slice_mut();
        let st = std::slice::from_raw_parts_mut(st_i64.as_mut_ptr() as *mut u64, st_i64.len());
        let o = out.as_slice_mut();
        catch_unwind(AssertUnwindSafe(|| {
            let mut scratch = match SCRATCH.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            scratch.clear();
            match chunk_step(p, e, r, k, view_distance, st, &mut scratch) {
                Err(_) => ERR_LAYOUT,
                Ok(n) => {
                    if 2 * n > o.len() {
                        return ERR_CAPACITY;
                    }
                    for (idx, d) in scratch.iter().enumerate() {
                        o[2 * idx] = d.entity as i32;
                        o[2 * idx + 1] = (d.player as i32) * 2 + i32::from(d.tracked);
                    }
                    n as i32
                }
            }
        }))
        .unwrap_or(ERR_PANIC)
    };

    if rc >= 0 {
        state.commit();
        out.commit();
        FIRST_CALL.log("tracker_delta", "kernel apelat: chunk-rule batched (paritate cu oracolul Java)");
    }
    rc
}
