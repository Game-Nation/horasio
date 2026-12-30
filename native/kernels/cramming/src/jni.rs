//! JNI surface for the cramming kernel.
//!
//! Same rules as every kernel JNI surface (see `stove_cook/src/jni.rs` for the
//! full account): no panic escapes, no Java objects touched, arrays pinned for
//! the duration of the call, output committed only on success.
//!
//! The scratch is process-global (`Mutex<Option<CrammingScratch>>`, the same
//! shape `static_store` uses for its store): `cramming_tick` needs a scratch
//! to sort entity indices into cells, and the Java side must not build one per
//! tick -- the whole point of the kernel is a hot path that allocates nothing.
//! The first call builds it; later calls grow it only when the mob count
//! outgrows the current capacity.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Mutex;

use crate::{cramming_tick, CrammingScratch};

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject, OnceLog};

/// Printed on the first real call, once per process.
static FIRST_CALL: OnceLog = OnceLog::new();

static SCRATCH: Mutex<Option<CrammingScratch>> = Mutex::new(None);

/// FFI: one cramming tick for `n` mobs.
///
/// # Safety
/// Called by the JVM with `env` and `clazz` first. `boxes` holds `n * 6` f64
/// (min/max per axis, the `AxisAlignedBB` field order), `pos_x` and `pos_z`
/// hold `n` f64 each, and `out` receives `n * 3` f64 (the push deltas). Only
/// `out` is written, and only when the kernel returns success: a refused tick
/// must leave Java's state untouched.
///
/// The return is the kernel's: a negative code refuses (Java then disables the
/// call site and vanilla pushes), a non-negative count is how many pairs got a
/// delta this tick. A caught panic refuses too (`ERR_CAPACITY` is the least
/// wrong negative code; the Java side reads any negative the same way).
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_crammingTick"]
pub unsafe extern "C" fn ohi_cramming_tick(
    env: JniEnv,
    _clazz: JObject,
    boxes: JObject,
    pos_x: JObject,
    pos_z: JObject,
    out: JObject,
    n: i32,
) -> i32 {
    if n <= 0 {
        return crate::code::ERR_LAYOUT;
    }
    let n = n as usize;

    let boxes = match jni_common::pin_double_array(env, boxes) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let pos_x = match jni_common::pin_double_array(env, pos_x) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let pos_z = match jni_common::pin_double_array(env, pos_z) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut out = match jni_common::pin_double_array(env, out) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };

    if boxes.len() < n * crate::FLOATS_PER_BOX
        || pos_x.len() < n
        || pos_z.len() < n
        || out.len() < n * crate::FLOATS_PER_OUT
    {
        return crate::code::ERR_LAYOUT;
    }

    // The scratch is cache, not state: a poisoned mutex can only mean a panic
    // mid-sort, and the scratch rebuilds itself on the next call. Taking the
    // poisoned guard's contents is deliberate.
    let mut guard = SCRATCH
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let scratch = guard.get_or_insert_with(CrammingScratch::new);

    let rc = unsafe {
        match catch_unwind(AssertUnwindSafe(|| {
            cramming_tick(
                &boxes.as_slice()[..n * crate::FLOATS_PER_BOX],
                &pos_x.as_slice()[..n],
                &pos_z.as_slice()[..n],
                &mut out.as_slice_mut()[..n * crate::FLOATS_PER_OUT],
                scratch,
            )
        })) {
            Ok(v) => v,
            Err(_) => crate::code::ERR_CAPACITY,
        }
    };

    if rc >= 0 {
        out.commit();
        FIRST_CALL.log(
            "cramming",
            "kernel apelat: impingerea mobilor calculata in Rust, o intrare JNI pe tick",
        );
    }
    rc
}
