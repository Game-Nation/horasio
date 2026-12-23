//! JNI surface for the off-heap store.
//!
//! Same rules as packet_zlib: direct `ByteBuffer`s only (no `byte[]`, no copy,
//! no Java allocation), `catch_unwind` around everything, no panic escapes,
//! zero upcalls — Java initiates every transfer (R-700).

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Mutex;

use crate::{Store, ABI_VERSION, ERR_BAD_BUFFER, ERR_LEN, ERR_MISSING, ERR_PANIC, ERR_CAPACITY};

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject};

static FIRST_CALL: jni_common::OnceLog = jni_common::OnceLog::new();

/// The one process-wide store. `Mutex<Option<..>>` so init is explicit and
/// const-initializable without a dependency (zero-deps rule).
static STORE: Mutex<Option<Store>> = Mutex::new(None);

unsafe fn direct(env: JniEnv, buffer: JObject) -> Option<(*mut u8, usize)> {
    if buffer.is_null() { return None; }
    let addr = jni_common::direct_buffer_address(env, buffer) as *mut u8;
    let cap = jni_common::direct_buffer_capacity(env, buffer);
    if addr.is_null() || cap < 0 || cap as u64 > isize::MAX as u64 { return None; }
    Some((addr, cap as usize))
}

fn with_store<T>(f: impl FnOnce(&mut Store) -> T, missing: T) -> T {
    match STORE.lock() {
        Ok(mut guard) => match guard.as_mut() {
            Some(s) => f(s),
            None => missing,
        },
        Err(_) => missing,
    }
}

/// FFI: create/reset the store with a byte budget.
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_storeInit"]
/// # Safety
/// JNI entry: valid `env`/`clazz` are the JVM's contract; arguments are
/// bounds-checked before any raw pointer is dereferenced.
pub unsafe extern "C" fn ohi_store_init(_env: JniEnv, _clazz: JObject, capacity: i64) -> i32 {
    if capacity < 0 { return ERR_LEN; }
    let rc = catch_unwind(AssertUnwindSafe(|| {
        if let Ok(mut guard) = STORE.lock() {
            *guard = Some(Store::with_capacity(capacity as usize));
            0
        } else {
            ERR_PANIC
        }
    })).unwrap_or(ERR_PANIC);
    if rc == 0 && FIRST_CALL.log("static_store", "kernel apelat: magazin off-heap init, GC nu mai vede datele") {
        jni_common::log_int("static_store", capacity as usize);
    }
    rc
}

/// FFI: copy `len` bytes from direct `src` under `key`. 0 = ok.
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_storePut"]
/// # Safety
/// JNI entry: valid `env`/`clazz` are the JVM's contract; arguments are
/// bounds-checked before any raw pointer is dereferenced.
pub unsafe extern "C" fn ohi_store_put(
    env: JniEnv, _clazz: JObject, key: i64, src: JObject, len: i32,
) -> i32 {
    if len < 0 { return ERR_LEN; }
    let (ptr, cap) = match direct(env, src) { Some(v) => v, None => return ERR_BAD_BUFFER };
    if len as usize > cap { return ERR_LEN; }
    let slice = std::slice::from_raw_parts(ptr, len as usize);
    catch_unwind(AssertUnwindSafe(|| {
        with_store(|s| if s.put(key as u64, slice).is_ok() { 0 } else { ERR_CAPACITY }, ERR_MISSING)
    })).unwrap_or(ERR_PANIC)
}

/// FFI: copy the value under `key` into direct `dst` from offset 0.
/// Returns the value length, or a negative code (ERR_MISSING if absent,
/// ERR_LEN if `dst_cap` is smaller than the value — nothing is written then).
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_storeGet"]
/// # Safety
/// JNI entry: valid `env`/`clazz` are the JVM's contract; arguments are
/// bounds-checked before any raw pointer is dereferenced.
pub unsafe extern "C" fn ohi_store_get(
    env: JniEnv, _clazz: JObject, key: i64, dst: JObject, dst_cap: i32,
) -> i32 {
    if dst_cap < 0 { return ERR_LEN; }
    let (ptr, cap) = match direct(env, dst) { Some(v) => v, None => return ERR_BAD_BUFFER };
    if (dst_cap as usize) > cap { return ERR_LEN; }
    catch_unwind(AssertUnwindSafe(|| {
        with_store(|s| match s.get(key as u64) {
            None => ERR_MISSING,
            Some(v) => {
                if v.len() > dst_cap as usize { return ERR_LEN; }
                std::ptr::copy_nonoverlapping(v.as_ptr(), ptr, v.len());
                v.len() as i32
            }
        }, ERR_MISSING)
    })).unwrap_or(ERR_PANIC)
}

/// FFI: remove the value under `key`. 1 = removed, 0 = was missing.
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_storeRemove"]
/// # Safety
/// JNI entry: valid `env`/`clazz` are the JVM's contract; arguments are
/// bounds-checked before any raw pointer is dereferenced.
pub unsafe extern "C" fn ohi_store_remove(_env: JniEnv, _clazz: JObject, key: i64) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        with_store(|s| if s.remove(key as u64) { 1 } else { 0 }, 0)
    })).unwrap_or(ERR_PANIC)
}

/// FFI: entries currently stored.
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_storeEntries"]
/// # Safety
/// JNI entry: valid `env`/`clazz` are the JVM's contract; arguments are
/// bounds-checked before any raw pointer is dereferenced.
pub unsafe extern "C" fn ohi_store_entries(_env: JniEnv, _clazz: JObject) -> i32 {
    catch_unwind(AssertUnwindSafe(|| with_store(|s| s.entries() as i32, 0))).unwrap_or(0)
}

/// FFI: bytes currently held (the heap Java no longer carries).
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_storeUsed"]
/// # Safety
/// JNI entry: valid `env`/`clazz` are the JVM's contract; arguments are
/// bounds-checked before any raw pointer is dereferenced.
pub unsafe extern "C" fn ohi_store_used(_env: JniEnv, _clazz: JObject) -> i64 {
    catch_unwind(AssertUnwindSafe(|| with_store(|s| s.used() as i64, 0))).unwrap_or(0)
}

/// FFI: byte budget.
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_storeCapacity"]
/// # Safety
/// JNI entry: valid `env`/`clazz` are the JVM's contract; arguments are
/// bounds-checked before any raw pointer is dereferenced.
pub unsafe extern "C" fn ohi_store_capacity(_env: JniEnv, _clazz: JObject) -> i64 {
    catch_unwind(AssertUnwindSafe(|| with_store(|s| s.capacity() as i64, 0))).unwrap_or(0)
}

/// FFI: drop everything (world exit).
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_storeClear"]
/// # Safety
/// JNI entry: valid `env`/`clazz` are the JVM's contract; arguments are
/// bounds-checked before any raw pointer is dereferenced.
pub unsafe extern "C" fn ohi_store_clear(_env: JniEnv, _clazz: JObject) -> i32 {
    catch_unwind(AssertUnwindSafe(|| { with_store(|s| { s.clear(); 0 }, 0) })).unwrap_or(ERR_PANIC)
}

/// FFI: contract version for the Java-side handshake.
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_storeAbiVersion"]
/// # Safety
/// JNI entry: valid `env`/`clazz` are the JVM's contract; arguments are
/// bounds-checked before any raw pointer is dereferenced.
pub unsafe extern "C" fn ohi_store_abi(_env: JniEnv, _clazz: JObject) -> i32 {
    ABI_VERSION
}
