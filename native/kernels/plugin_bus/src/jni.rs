//! JNI surface for the plugin bus (kernel #30): the Java side sends one
//! batched call per tick — the plugin slot table, the event, the per-plugin
//! elapsed times — and gets one verdict byte per plugin back. Zero
//! allocations on the dispatch path; `catch_unwind` around the dispatch so
//! a kernel bug degrades to "Java decides" instead of a tick crash.

use std::panic::{catch_unwind, AssertUnwindSafe};

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject};

/// JNI is a flat view: the slot table crosses as three parallel arrays
/// (abi, disabled, tick_budget_ms) instead of objects — the batched-JNI
/// discipline (one crossing per tick, no per-field getters).
///
/// # Safety
/// Called by the JVM with `env` and `clazz` first. Every array handle must
/// be non-null, and `n` must not exceed any of their lengths.
#[allow(clippy::too_many_arguments)]
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_pluginBusDispatch"]
pub unsafe extern "C" fn ohi_plugin_bus_dispatch(
    env: JniEnv,
    _clazz: JObject,
    abi: JObject,
    disabled: JObject,
    tick_budget_ms: JObject,
    event_kind: i32,
    event_flags: i32,
    elapsed_ms: JObject,
    cancelled: JObject,
    out: JObject,
    n: i32,
) -> i32 {
    if n <= 0 {
        return crate::ERR_LEN;
    }
    let n = n as usize;

    let abi = match jni_common::pin_int_array(env, abi) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let disabled = match jni_common::pin_byte_array(env, disabled) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let budgets = match jni_common::pin_float_array(env, tick_budget_ms) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let elapsed = match jni_common::pin_float_array(env, elapsed_ms) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut cancelled = match jni_common::pin_byte_array(env, cancelled) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut out = match jni_common::pin_byte_array(env, out) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };

    if abi.len() < n
        || disabled.len() < n
        || budgets.len() < n
        || elapsed.len() < n
        || cancelled.len() < n
        || out.len() < n
    {
        return crate::ERR_LEN;
    }

    // SAFETY: lengths were just checked against `n`; the arrays are distinct
    // objects allocated by the Java side; no slice escapes.
    let rc = unsafe {
        match catch_unwind(AssertUnwindSafe(|| {
            // Rebuild the host-side slots from the flat arrays, dispatch,
            // and hand back the verdicts + updated disabled bits.
            let mut slots: Vec<crate::PluginSlot> = (0..n)
                .map(|i| {
                    let mut s = crate::PluginSlot {
                        abi: abi.as_slice()[i] as u32,
                        disabled: disabled.as_slice()[i] != 0,
                        ..Default::default()
                    };
                    s.budget.tick_budget_ms = budgets.as_slice()[i].max(0.0);
                    s
                })
                .collect();
            let event = crate::EventIn {
                kind: event_kind as u32,
                flags: (event_flags & 0xFF) as u8,
            };
            let rc = crate::dispatch(
                &mut slots,
                &event,
                &elapsed.as_slice()[..n],
                &mut cancelled.as_slice_mut()[..n],
                &mut out.as_slice_mut()[..n],
            );
            // Write back the disabled bits the dispatch decided (a slot the
            // budget refused is out for the next tick unless Java resets it).
            if rc == crate::OK {
                for (i, slot) in slots.iter().enumerate() {
                    if slot.disabled {
                        out.as_slice_mut()[i] |= crate::O_DISABLED;
                    }
                }
            }
            rc
        })) {
            Ok(v) => v,
            Err(_) => crate::ERR_PANIC,
        }
    };

    if rc == crate::OK {
        cancelled.commit();
        out.commit();
    }
    rc
}
