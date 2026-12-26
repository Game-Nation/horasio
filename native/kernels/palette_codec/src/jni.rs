//! suprafata JNI pentru `palette_codec` (kernel #20, din FerrumC MIT).
//!
//! Regula familiei: o INTREGURA coada de intrari intr-un singur apel, fara
//! alocari in Java dupa incalzire (Java refoloseste `long[4096]`-urile). Un
//! cod negativ = "fai in Java", niciodata o ipoteza; datele gresite sunt
//! numarate in contoare si refuzate, nu repairate pe partea nativa.
//!
//! Numele simbolurilor decurg din clasa care le declara
//! (`ro.oxihybrid.palette.PaletteCodec`) — exact contractul verificat de
//! `bench/verify_jni_names.py`.

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{pin_long_array, JniEnv, JObject, OnceLog};
use std::panic::AssertUnwindSafe;

static FIRST_CALL: OnceLog = OnceLog::new();

const ERR_PANIC: i32 = -1;
const ERR_ARGS: i32 = -6;
const ERR_LEN: i32 = -9;

/// Despacheteaza intregul LongArray al unei sectiuni in `out` (o valoare pe
/// long). intoarce numarul de intrari scrise (>= 0) sau cod negativ.
///
/// # Safety
/// Chemat de JVM: `env` si `clazz` pe primele doua pozitii, array-urile sunt
/// handles din apelul curent.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_palette_PaletteCodec_unpackSection(
    env: JniEnv,
    _clazz: JObject,
    longs: JObject,
    longs_len: i32,
    bits: i32,
    out: JObject,
    out_len: i32,
) -> i32 {
    if bits <= 0 || bits > 16 || longs_len <= 0 || out_len <= 0 {
        return ERR_ARGS;
    }
    if out_len < longs_len {
        return ERR_LEN;
    }
    let rc = std::panic::catch_unwind(AssertUnwindSafe(|| {
        let mut p = match pin_long_array(env, longs) {
            Ok(a) => a,
            Err(e) => return e.code(),
        };
        let mut o = match pin_long_array(env, out) {
            Ok(a) => a,
            Err(e) => return e.code(),
        };
        let src: &[i64] = p.as_slice();
        let mut dst: &mut [i64] = o.as_slice_mut();
        let n = longs_len as usize;
        if src.len() < n || dst.len() < n {
            return ERR_LEN;
        }
        let bits_u8 = bits as u8;
        let epl = (64u32 / bits_u8 as u32) as usize;
        let mask = (1u64 << bits_u8) - 1;
        let longs_needed = n.div_ceil(epl);
        if src.len() < longs_needed {
            return ERR_LEN;
        }
        for (i, slot) in dst[..n].iter_mut().enumerate() {
            let li = i / epl;
            let shift = (i % epl) * bits_u8 as usize;
            *slot = ((src[li] as u64 >> shift) & mask) as i64;
        }
        FIRST_CALL.log("palette", "unpackSection: primul apel real raspuns");
        n as i32
    }));
    rc.unwrap_or(ERR_PANIC)
}

/// Encodheaza `values` (o valoare pe long) in formatul 1.16.5 fara span.
/// intoarce numarul de longi scrisi in `out` (>= 0) sau cod negativ.
///
/// # Safety
/// Chemat de JVM: `env` si `clazz` pe primele doua pozitii, array-urile sunt
/// handles din apelul curent.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_palette_PaletteCodec_packSection(
    env: JniEnv,
    _clazz: JObject,
    values: JObject,
    values_len: i32,
    bits: i32,
    out: JObject,
    out_len: i32,
) -> i32 {
    if bits <= 0 || bits > 16 || values_len <= 0 || out_len <= 0 {
        return ERR_ARGS;
    }
    let rc = std::panic::catch_unwind(AssertUnwindSafe(|| {
        let mut v = match pin_long_array(env, values) {
            Ok(a) => a,
            Err(e) => return e.code(),
        };
        let mut o = match pin_long_array(env, out) {
            Ok(a) => a,
            Err(e) => return e.code(),
        };
        let src: &[i64] = v.as_slice();
        let dst: &mut [i64] = o.as_slice_mut();
        let n = values_len as usize;
        if src.len() < n {
            return ERR_LEN;
        }
        let bits_u8 = bits as u8;
        let epl = (64u32 / bits_u8 as u32) as usize;
        let mask = (1u64 << bits_u8) - 1;
        let longs_needed = n.div_ceil(epl);
        if dst.len() < longs_needed {
            return ERR_LEN;
        }
        for slot in dst[..longs_needed].iter_mut() {
            *slot = 0;
        }
        for (i, val) in src[..n].iter().enumerate() {
            let li = i / epl;
            let shift = (i % epl) * bits_u8 as usize;
            dst[li] |= ((*val as u64 & mask) << shift) as i64;
        }
        longs_needed as i32
    }));
    rc.unwrap_or(ERR_PANIC)
}

/// O singura intrare, citita direct din LongArray (drumul de citire la sav).
/// intoarce valoarea (>= 0) sau cod negativ (index in afara = ERR_LEN).
///
/// # Safety
/// Chemat de JVM: `env` si `clazz` pe primele doua pozitii, array-urile sunt
/// handles din apelul curent.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_palette_PaletteCodec_getEntry(
    env: JniEnv,
    _clazz: JObject,
    longs: JObject,
    longs_len: i32,
    bits: i32,
    idx: i32,
) -> i32 {
    if bits <= 0 || bits > 16 || longs_len <= 0 || idx < 0 {
        return ERR_ARGS;
    }
    let rc = std::panic::catch_unwind(AssertUnwindSafe(|| {
        let mut p = match pin_long_array(env, longs) {
            Ok(a) => a,
            Err(e) => return e.code(),
        };
        let src: &[i64] = p.as_slice();
        let bits_u8 = bits as u8;
        let epl = (64u32 / bits_u8 as u32) as usize;
        let li = (idx as usize) / epl;
        if li >= src.len() {
            return ERR_LEN;
        }
        let mask = (1u64 << bits_u8) - 1;
        let shift = ((idx as usize) % epl) * bits_u8 as usize;
        ((src[li] as u64 >> shift) & mask) as i32
    }));
    rc.unwrap_or(ERR_PANIC)
}

/// martor de ABI: prima linie pe care self-testul o cauta la boot.
///
/// # Safety
/// Chemat de JVM; nu atinge nimic nesigur.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_palette_PaletteCodec_abiVersion(
    _env: JniEnv,
    _clazz: JObject,
) -> i32 {
    2001
}
