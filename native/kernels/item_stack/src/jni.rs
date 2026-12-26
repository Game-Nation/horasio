//! JNI surface pentru `item_stack`: un apel pe tick, nu pe entitate.
//!
//! Java trimite array-urile de primitive ale entitatilor item din lume (sau din
//! intrarea in dimeniune) si primeste inapoi numarul de fuziuni planificate;
//! `count` si `merged` sunt scrise in aceleasi array-uri, deci Java nu mai
//! aloceaza nimic pentru plan.
//!
//! Regula de esec: cod negativ = "fă in Java", niciodată o presupunere. O
//! contopire greșită pierde obiecte (de-asta kernel-ul nu aplică nimic în afară
//! de count/merged), iar un `rc < 0` lasă behaviour-ul vanilla intact.
//!
//! Numărul de argumente e ABI-ul, nu un stil: JVM pasează exact pozițiile de mai
//! jos, în ordinea declarată în `ro.oxihybrid.item.ItemStackMerge#plan`.
use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};

use crate::{Items, Planner};

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{
    log_int, pin_byte_array, pin_double_array, pin_int_array, pin_long_array, JniEnv, JObject, OnceLog,
};

/// tipărit o singura data pe proces: dovada ca planificarea a mers pe nativ
static FIRST_PLAN: OnceLog = OnceLog::new();

thread_local! {
    static PLANNER: RefCell<Planner> = RefCell::new(Planner::default());
}

const ERR_PANIC: i32 = -1;
const ERR_ARGS: i32 = -6;
const ERR_LEN: i32 = -9;

/// Planifica si aplica contopirea obiectelor de pe sol.
/// Intoate numarul de fuziuni (>= 0) sau un cod negativ = "mergi pe Java".
///
/// # Safety
/// Chemat de JVM cu `env` si `clazz` pe primele doua pozitii; toate array-urile
/// sunt handles din acelasi call si nu pot fi mutate concurent de Java.
#[allow(clippy::too_many_arguments)]
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_item_ItemStackMerge_plan(
    env: JniEnv,
    _clazz: JObject,
    x: JObject,
    x_len: i32,
    y: JObject,
    y_len: i32,
    z: JObject,
    z_len: i32,
    w: JObject,
    w_len: i32,
    h: JObject,
    h_len: i32,
    item: JObject,
    item_len: i32,
    tag: JObject,
    tag_len: i32,
    age: JObject,
    age_len: i32,
    alive: JObject,
    alive_len: i32,
    max_stack: JObject,
    max_stack_len: i32,
    count: JObject,
    count_len: i32,
    merged: JObject,
    merged_len: i32,
    mode: i32,
) -> i32 {
    let n = x_len as usize;
    if x_len <= 0 || n > 65_536 {
        return ERR_ARGS;
    }
    if y_len != x_len
        || z_len != x_len
        || w_len != x_len
        || h_len != x_len
        || item_len != x_len
        || tag_len != x_len
        || age_len != x_len
        || alive_len != x_len
        || max_stack_len != x_len
        || count_len != x_len
        || merged_len != x_len
    {
        return ERR_LEN;
    }
    let px = match pin_double_array(env, x) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let py = match pin_double_array(env, y) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let pz = match pin_double_array(env, z) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let pw = match pin_double_array(env, w) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let ph = match pin_double_array(env, h) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let pitem = match pin_int_array(env, item) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let ptag = match pin_long_array(env, tag) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let page = match pin_int_array(env, age) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let palive = match pin_byte_array(env, alive) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let pmax = match pin_int_array(env, max_stack) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut pcount = match pin_int_array(env, count) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };
    let mut pmerged = match pin_int_array(env, merged) {
        Ok(a) => a,
        Err(e) => return e.code(),
    };

    let rc = catch_unwind(AssertUnwindSafe(|| -> i32 {
        let mut it = Items {
            x: px.as_slice(),
            y: py.as_slice(),
            z: pz.as_slice(),
            w: pw.as_slice(),
            h: ph.as_slice(),
            item: pitem.as_slice(),
            tag: ptag.as_slice(),
            age: page.as_slice(),
            alive: palive.as_slice(),
            max_stack: pmax.as_slice(),
            count: pcount.as_slice_mut(),
            merged_into: pmerged.as_slice_mut(),
        };
        PLANNER.with(|p| {
            let mut pl = p.borrow_mut();
            pl.run(&mut it, mode as u8).len() as i32
        })
    }))
    .unwrap_or(ERR_PANIC);

    if rc >= 0 {
        pcount.commit();
        pmerged.commit();
        if FIRST_PLAN.log("item_stack", "first merge plan on the native path") {
            log_int("item_stack", rc as usize);
        }
    }
    rc
}

/// ABI-ul kernel-ului, ca la celelalte.
///
/// # Safety
/// Apelat de JVM; nu dereferentzaza nimic, intoate o constanta.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_item_ItemStackMerge_abiVersion(
    _env: JniEnv,
    _clazz: JObject,
) -> i32 {
    1
}

/// Martorul de ABI pe care `tools/ci/build_mod.sh` il cauta in fiecare `.so`.
/// Fara simbolul asta lib-ul ajunge in jar dar nu poate fi incarcat de
/// `NativeProbe`, si boot-ul anunta „backend EROARE, ruleaza pe Java pur”.
/// Numele e impus de clasa care declanseaza incarcarea, nu de acest crate.
///
/// # Safety
/// Apelat de JVM; intoate o constanta, nu dereferentzeaza nimic.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_core_NativeProbe_nativeAbiVersion(
    _env: JniEnv,
    _clazz: JObject,
) -> i32 {
    1
}
