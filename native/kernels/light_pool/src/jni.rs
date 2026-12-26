//! suprafata JNI a `light_pool`: o sectiune de lumina, intr-un apel, fara
//! nicio alocare in Java dupa incalzire.
//!
//! Java pastreaza un `byte[4096]` per sectiune (nivelele) si un `byte[4096]`
//! pentru opacitate, ii da drumul o singura data si le refoloseste la fiecare
//! pas de lumina. Nivelele se intoarcesc in acelasi sir. Cod negativ =
//! „propaga in Java”, niciodată o ipoteza: o sectiune gresita se vede in lume
//! ca zone intunecate langa torțe.
//!
//! Paralelismul e intentionat **o grila per thread de Java**: JVM-ul are deja
//! muncitori de lumină, iar thread::scope la fiecare lot a masurat 0,95x
//! (spawn-ul manca tot castigul). Grila e intr-un `thread_local`, deci doua
//! threaduri nu se ating niciodata.
use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};

use crate::LightGrid;

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{log_int, pin_byte_array, JniEnv, JObject, OnceLog};

static FIRST_SPREAD: OnceLog = OnceLog::new();

thread_local! {
    static GRID: RefCell<LightGrid> = RefCell::new(LightGrid::new());
}

const ERR_PANIC: i32 = -1;
const ERR_ARGS: i32 = -6;
const ERR_LEN: i32 = -9;

/// Propaga lumina intr-o sectiune de 16x16x16.
///
/// Intoarca numarul de celule mutate (>= 0) sau un cod negativ, caz in care
/// Java isi face singur propagarea.
///
/// # Safety
/// Chemat de JVM: `env` si `clazz` pe primele doua pozitii, iar array-urile
/// sunt handles din apelul curent.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_light_LightSpread_spreadSection(
    env: JniEnv,
    _clazz: JObject,
    level: JObject,
    level_len: i32,
    opaque: JObject,
    opaque_len: i32,
) -> i32 {
    if level_len <= 0 || opaque_len <= 0 {
        return ERR_ARGS;
    }
    if level_len != opaque_len {
        return ERR_LEN;
    }
    let mut plevel = match pin_byte_array(env, level) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let popaque = match pin_byte_array(env, opaque) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    if plevel.len() != crate::CELLS || popaque.len() != crate::CELLS {
        return ERR_LEN;
    }
    let rc = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: ambele siruri sunt viziuni ale array-urilor pin-uite in
        // acest apel, traim in cadrul aceluiasi call si nimeni altcineva nu
        // le atinge pana intoarcem.
        #[allow(unused_unsafe)]
        GRID.with(|g| {
            let mut grid = g.borrow_mut();
            let (i, o) = (plevel.as_slice(), popaque.as_slice());
            if !grid.load_from(i, o) {
                return ERR_LEN;
            }
            let munci = grid.spread_serial();
            let into = plevel.as_slice_mut();
            if !grid.write_to(into) {
                return ERR_LEN;
            }
            munci.min(i32::MAX as usize) as i32
        })
    }))
    .unwrap_or(ERR_PANIC);

    if rc >= 0 {
        plevel.commit();
        if FIRST_SPREAD.log("light_pool", "first light spread on the native path") {
            log_int("light_pool", rc as usize);
        }
    }
    rc
}

/// ABI-ul kernel-ului.
///
/// # Safety
/// Apelat de JVM; intoarca o constanta.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_light_LightSpread_abiVersion(
    _env: JniEnv,
    _clazz: JObject,
) -> i32 {
    1
}

/// Martorul de ABI cautat de `tools/ci/build_mod.sh` in fiecare `.so`.
///
/// # Safety
/// Apelat de JVM; nu dereferentzeaza nimic.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeProbe_nativeAbiVersion(
    _env: JniEnv,
    _clazz: JObject,
) -> i32 {
    1
}
