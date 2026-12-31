//! JNI surface for the redstone kernel.
//!
//! The `Plot` is state, so unlike the byte-batch kernels this file keeps a
//! registry of plots behind a `Mutex` and hands the JVM opaque `long`
//! handles. The rules from `spatial_hash/jni.rs` hold unchanged:
//!
//! 1. No Rust panic escapes. Every body runs inside `catch_unwind` and turns
//!    a panic into `ERR_PANIC`; the JVM falls back to Java.
//! 2. No allocation the JVM did not cause. Each `place`/`remove` touches one
//!    `HashMap` entry; `tick` reuses the plot's own queue.
//! 3. No array is pinned, because none is passed: the whole surface is
//!    `long`/`int` scalars, so there is nothing to pin and nothing to commit.
//!
//! Block kinds are the `int` encoding of `crate::Block`, defined once here and
//! mirrored in `ro.oxihybrid.core.NativeLibrary` as public constants. The JVM
//! symbol names derive from that class, which is exactly what
//! `bench/verify_jni_names.py` cross-checks on every push.

use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Mutex;

use crate::{Block, Plot};

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject, OnceLog};

/// Everything went as expected (`tick` returns a step count, never this).
pub const OK: i32 = 0;
/// A caller argument the kernel refuses (unknown block kind, repeater
/// `facing`/`delay` outside 0..=3). Distinct from the kernel's `ERR_LEN` so a
/// log line says "the mod sent garbage", not "the buffer was short".
pub const ERR_BAD_ARG: i32 = -1;
/// The kernel panicked. The JVM must fall back to Java.
pub const ERR_PANIC: i32 = -3;
/// The registry was somehow poisoned (a previous call panicked while holding
/// the lock). Self-heals only on process restart; callers use Java instead.
pub const ERR_STATE: i32 = -4;
/// No plot with that handle. A stale handle, a double-free or a zero handle
/// all land here; nothing faults.
pub const ERR_BAD_ID: i32 = -10;

/// Block kind integers, mirrored in `NativeLibrary`.
pub const KIND_AIR: i32 = 0;
pub const KIND_TORCH: i32 = 1;
pub const KIND_WIRE: i32 = 2;
pub const KIND_LAMP: i32 = 3;
pub const KIND_REPEATER: i32 = 4;
pub const KIND_SOLID: i32 = 5;

static PLOTS: Mutex<Option<HashMap<i64, Plot>>> = Mutex::new(None);
static NEXT_ID: AtomicI64 = AtomicI64::new(1);
static FIRST_TICK: OnceLog = OnceLog::new();

/// Runs `f` with the plot for `id`, mapping every error the same way.
/// A never-initialised registry means *every* handle is bad, so `None`
/// answers `ERR_BAD_ID`, not `ERR_STATE`: state is reserved for a poisoned
/// lock, which nothing can clear short of a process restart.
fn with_plot<T>(id: i64, f: impl FnOnce(&mut Plot) -> T) -> Result<T, i32> {
    let mut guard = PLOTS.lock().map_err(|_| ERR_STATE)?;
    let plots = guard.as_mut().ok_or(ERR_BAD_ID)?;
    let plot = plots.get_mut(&id).ok_or(ERR_BAD_ID)?;
    catch_unwind(AssertUnwindSafe(|| f(plot))).map_err(|_| ERR_PANIC)
}

/// Maps a `NativeLibrary` block kind to a `crate::Block`.
///
/// `kind == KIND_AIR` yields `None` so `remove` and `place(Air)` share one
/// path. `Lamp` and `Repeater` start unlit/unpowered, which is also what the
/// kernel does when the world loads them from disk in a fresh state.
fn decode_kind(kind: i32, facing: i32, delay: i32) -> Result<Option<Block>, i32> {
    Ok(match kind {
        KIND_AIR => None,
        KIND_TORCH => Some(Block::Torch),
        KIND_WIRE => Some(Block::Wire { power: 0 }),
        KIND_LAMP => Some(Block::Lamp { lit: false }),
        KIND_REPEATER => {
            if !(0..=3).contains(&facing) || !(0..=3).contains(&delay) {
                return Err(ERR_BAD_ARG);
            }
            Some(Block::Repeater {
                facing: facing as u8,
                delay_ticks: delay as u8,
                powered: false,
            })
        }
        KIND_SOLID => Some(Block::Solid),
        _ => return Err(ERR_BAD_ARG),
    })
}

/// FFI: creates a plot and returns its opaque handle. `0` means the registry
/// is poisoned; handles are always positive.
/// # Safety
/// Called by the JVM with `env`/`clazz` first. No preconditions beyond that.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_redstoneNew(
    _env: JniEnv,
    _clazz: JObject,
) -> i64 {
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(mut guard) = PLOTS.lock() else { return 0 };
        let plots = guard.get_or_insert_with(HashMap::new);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        plots.insert(id, Plot::new());
        id
    }))
    .unwrap_or(0)
}

/// FFI: places (or replaces) one block. `facing`/`delay` are only read for
/// `KIND_REPEATER` (0..=3 each, like vanilla's `repeater[delay - 1]`).
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. `id` must be a handle this
/// process got from [`Java_ro_oxihybrid_core_NativeLibrary_redstoneNew`].
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_redstonePlace(
    env: JniEnv,
    _clazz: JObject,
    id: i64,
    x: i32,
    y: i32,
    z: i32,
    kind: i32,
    facing: i32,
    delay: i32,
) -> i32 {
    let _ = env;
    let block = match decode_kind(kind, facing, delay) {
        Ok(b) => b,
        Err(e) => return e,
    };
    match with_plot(id, |p| match block {
        Some(b) => {
            p.place((x, y, z), b);
            OK
        }
        None => {
            p.remove((x, y, z));
            OK
        }
    }) {
        Ok(rc) => rc,
        Err(e) => e,
    }
}

/// FFI: removes one block, i.e. `place(AIR)` exactly — the mod reads it as a
/// sentence, the kernel sees one replace plus its cleanup tick.
///
/// # Safety
/// Same contract as [`Java_ro_oxihybrid_core_NativeLibrary_redstonePlace`].
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_redstoneRemove(
    env: JniEnv,
    clazz: JObject,
    id: i64,
    x: i32,
    y: i32,
    z: i32,
) -> i32 {
    Java_ro_oxihybrid_core_NativeLibrary_redstonePlace(env, clazz, id, x, y, z, KIND_AIR, 0, 0)
}

/// FFI: one redstone tick. Returns the number of updates processed (>= 0) or
/// a negative code.
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. `id` must be a live handle.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_redstoneTick(
    env: JniEnv,
    _clazz: JObject,
    id: i64,
) -> i32 {
    let _ = env;
    catch_unwind(AssertUnwindSafe(|| {
        match with_plot(id, |p| {
            let steps = p.tick();
            FIRST_TICK.log("redstone", "native tick active");
            i32::try_from(steps).unwrap_or(i32::MAX)
        }) {
            Ok(rc) => rc,
            Err(e) => e,
        }
    }))
    .unwrap_or(ERR_PANIC)
}

/// FFI: current wire/source power at a cell, 0..=15. `-11` on a bad handle.
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. `id` must be a live handle.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_redstonePowerAt(
    env: JniEnv,
    _clazz: JObject,
    id: i64,
    x: i32,
    y: i32,
    z: i32,
) -> i32 {
    let _ = env;
    catch_unwind(AssertUnwindSafe(|| {
        with_plot(id, |p| p.power_at((x, y, z)) as i32).unwrap_or(ERR_BAD_ID - 1)
    }))
    .unwrap_or(ERR_PANIC)
}

/// FFI: `1` when the cell is a lit lamp, `0` otherwise, `-11` on a bad handle.
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. `id` must be a live handle.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_redstoneIsLit(
    env: JniEnv,
    _clazz: JObject,
    id: i64,
    x: i32,
    y: i32,
    z: i32,
) -> i32 {
    let _ = env;
    catch_unwind(AssertUnwindSafe(|| {
        with_plot(id, |p| p.is_lit((x, y, z)) as i32).unwrap_or(ERR_BAD_ID - 1)
    }))
    .unwrap_or(ERR_PANIC)
}

/// FFI: drops a plot. Its handle becomes permanently invalid (`ERR_BAD_ID`
/// afterwards), which is the double-free guard.
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. Passing a freed handle is a
/// coded `ERR_BAD_ID`, never a fault.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeLibrary_redstoneFree(
    env: JniEnv,
    _clazz: JObject,
    id: i64,
) -> i32 {
    let _ = env;
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(mut guard) = PLOTS.lock() else { return ERR_STATE };
        let Some(plots) = guard.as_mut() else { return ERR_BAD_ID };
        if plots.remove(&id).is_some() {
            OK
        } else {
            ERR_BAD_ID
        }
    }))
    .unwrap_or(ERR_PANIC)
}

/// ABI witness. `build_mod.sh` refuses to pack any `.so` that does not export
/// this exact symbol, because the probe class has to load something first.
///
/// # Safety
/// Called by the JVM with `env`/`clazz` first. Reads nothing, writes nothing.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeProbe_nativeAbiVersion(
    _env: JniEnv,
    _clazz: JObject,
) -> i32 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_round_trip() {
        unsafe {
            let id = Java_ro_oxihybrid_core_NativeLibrary_redstoneNew(
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            assert!(id > 0, "handle is positive");
            // torch -> wire -> lamp, the same shape the kernel tests use
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_redstonePlace(
                    std::ptr::null_mut(), std::ptr::null_mut(),
                    id, 0, 0, 0, KIND_TORCH, 0, 0
                ),
                OK
            );
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_redstonePlace(
                    std::ptr::null_mut(), std::ptr::null_mut(),
                    id, 1, 0, 0, KIND_WIRE, 0, 0
                ),
                OK
            );
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_redstonePlace(
                    std::ptr::null_mut(), std::ptr::null_mut(),
                    id, 2, 0, 0, KIND_LAMP, 0, 0
                ),
                OK
            );

            let steps = Java_ro_oxihybrid_core_NativeLibrary_redstoneTick(
                std::ptr::null_mut(), std::ptr::null_mut(), id
            );
            assert!(steps > 0, "first tick processes the torch update, got {steps}");
            let pw = Java_ro_oxihybrid_core_NativeLibrary_redstonePowerAt(
                std::ptr::null_mut(), std::ptr::null_mut(), id, 1, 0, 0
            );
            assert_eq!(pw, 14, "wire reads torch-1 like the kernel tests expect");

            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_redstoneFree(
                    std::ptr::null_mut(), std::ptr::null_mut(), id
                ),
                OK
            );
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_redstoneTick(
                    std::ptr::null_mut(), std::ptr::null_mut(), id
                ),
                ERR_BAD_ID,
                "freed handle answers ERR_BAD_ID, never faults"
            );
        }
    }

    #[test]
    fn bad_ids_and_bad_kinds_are_codes_not_crashes() {
        unsafe {
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_redstoneTick(
                    std::ptr::null_mut(), std::ptr::null_mut(), 999_999
                ),
                ERR_BAD_ID
            );
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_redstonePlace(
                    std::ptr::null_mut(), std::ptr::null_mut(),
                    999_999, 0, 0, 0, KIND_TORCH, 0, 0
                ),
                ERR_BAD_ID
            );
            let id = Java_ro_oxihybrid_core_NativeLibrary_redstoneNew(
                std::ptr::null_mut(), std::ptr::null_mut()
            );
            // facing 7 is refused by the repeater decoder
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_redstonePlace(
                    std::ptr::null_mut(), std::ptr::null_mut(),
                    id, 0, 0, 0, KIND_REPEATER, 7, 1
                ),
                ERR_BAD_ARG
            );
            // an unknown kind is refused the same way
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_redstonePlace(
                    std::ptr::null_mut(), std::ptr::null_mut(),
                    id, 0, 0, 0, 99, 0, 0
                ),
                ERR_BAD_ARG
            );
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_redstoneFree(
                    std::ptr::null_mut(), std::ptr::null_mut(), id
                ),
                OK
            );
        }
    }

    #[test]
    fn remove_breaks_a_circuit() {
        unsafe {
            let id = Java_ro_oxihybrid_core_NativeLibrary_redstoneNew(
                std::ptr::null_mut(), std::ptr::null_mut()
            );
            let place = |x: i32, kind: i32| {
                Java_ro_oxihybrid_core_NativeLibrary_redstonePlace(
                    std::ptr::null_mut(), std::ptr::null_mut(),
                    id, x, 0, 0, kind, 0, 0,
                )
            };
            assert_eq!(place(0, KIND_TORCH), OK);
            assert_eq!(place(1, KIND_WIRE), OK);
            Java_ro_oxihybrid_core_NativeLibrary_redstoneTick(
                std::ptr::null_mut(), std::ptr::null_mut(), id
            );
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_redstonePowerAt(
                    std::ptr::null_mut(), std::ptr::null_mut(), id, 1, 0, 0
                ),
                14
            );
            // removing the wire kills its power on the cleanup tick
            assert_eq!(place(1, KIND_AIR), OK);
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_redstonePowerAt(
                    std::ptr::null_mut(), std::ptr::null_mut(), id, 1, 0, 0
                ),
                0,
                "removed wire holds no power"
            );
            assert_eq!(
                Java_ro_oxihybrid_core_NativeLibrary_redstoneFree(
                    std::ptr::null_mut(), std::ptr::null_mut(), id
                ),
                OK
            );
        }
    }

    #[test]
    fn kind_map_matches_java_constants() {
        assert_eq!((KIND_AIR, KIND_TORCH, KIND_WIRE, KIND_LAMP), (0, 1, 2, 3));
        assert_eq!((KIND_REPEATER, KIND_SOLID), (4, 5));
    }
}

