//! suprafata JNI pentru `heightmap_codec` (kernel #21).
//!
//! Aceleasi reguli ca la palette jni: o harta intreaga (256 inaltimi) intr-un
//! singur apel, zero alocari in Java (long[]/long[256] refolosite), cod
//! negativ = "fai in Java", catch_unwind pe totul, coduri -1/-6/-9. Numele
//! simbolurilor decurg din `ro.oxihybrid.palette.HeightMapCodec` (aceeasi
//! familia de punte ca kernelul #20, scanata automat de verify_jni_names.py).
use crate::{get_height, pack_map, unpack_map};

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{pin_long_array, JniEnv, JObject};
use std::panic::AssertUnwindSafe;

const ERR_PANIC: i32 = -1;
const ERR_ARGS: i32 = -6;
const ERR_LEN: i32 = -9;

/// Despacheteaza o harta completa (256 inaltimi) in `out` (o valoare pe long).
///
/// # Safety
/// Chemat de JVM: `env` si `clazz` pe primele doua pozitii, array-urile sunt
/// handles din apelul curent.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_palette_HeightMapCodec_unpackMap(
    env: JniEnv,
    _clazz: JObject,
    longs: JObject,
    longs_len: i32,
    out: JObject,
    out_len: i32,
) -> i32 {
    if longs_len <= 0 || out_len <= 0 {
        return ERR_ARGS;
    }
    if out_len != 256 || longs_len < 37 {
        return ERR_LEN;
    }
    let rc = std::panic::catch_unwind(AssertUnwindSafe(|| {
        let p = match pin_long_array(env, longs) {
            Ok(a) => a,
            Err(e) => return e.code(),
        };
        let mut o = match pin_long_array(env, out) {
            Ok(a) => a,
            Err(e) => return e.code(),
        };
        let src: &[i64] = p.as_slice();
        let dst: &mut [i64] = o.as_slice_mut();
        if src.len() < longs_len as usize || dst.len() < out_len as usize {
            return ERR_LEN;
        }
        // scriem in long[] prin cast per valoare (0..511) -- identic cu lib
        let mask = (1u64 << 9) - 1;
        let epl = 7usize;
        for (i, slot) in dst[..out_len as usize].iter_mut().enumerate() {
            let li = i / epl;
            let shift = (i % epl) * 9;
            *slot = ((src[li] as u64 >> shift) & mask) as i64;
        }
        out_len
    }));
    rc.unwrap_or(ERR_PANIC)
}

/// Encodheaza 256 inaltimi in formatul 1.16.5; intoarce numarul de longi (37).
///
/// # Safety
/// Chemat de JVM; array-urile sunt handles din apelul curent.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_palette_HeightMapCodec_packMap(
    env: JniEnv,
    _clazz: JObject,
    values: JObject,
    values_len: i32,
    out: JObject,
    out_len: i32,
) -> i32 {
    if values_len <= 0 || out_len <= 0 {
        return ERR_ARGS;
    }
    if values_len != 256 || out_len < 37 {
        return ERR_LEN;
    }
    let rc = std::panic::catch_unwind(AssertUnwindSafe(|| {
        let v = match pin_long_array(env, values) {
            Ok(a) => a,
            Err(e) => return e.code(),
        };
        let mut o = match pin_long_array(env, out) {
            Ok(a) => a,
            Err(e) => return e.code(),
        };
        let src: &[i64] = v.as_slice();
        let dst: &mut [i64] = o.as_slice_mut();
        if src.len() < values_len as usize || dst.len() < out_len as usize {
            return ERR_LEN;
        }
        for slot in dst[..37].iter_mut() {
            *slot = 0;
        }
        let mask = (1u64 << 9) - 1;
        let epl = 7usize;
        for (i, val) in src[..values_len as usize].iter().enumerate() {
            let li = i / epl;
            let shift = (i % epl) * 9;
            dst[li] |= ((*val as u64 & mask) << shift) as i64;
        }
        37
    }));
    rc.unwrap_or(ERR_PANIC)
}

/// O singura inaltime (drumul de citire la sav); intoarce 0..511 sau negativ.
///
/// # Safety
/// Chemat de JVM; array-urile sunt handles din apelul curent.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_palette_HeightMapCodec_getHeight(
    env: JniEnv,
    _clazz: JObject,
    longs: JObject,
    longs_len: i32,
    idx: i32,
) -> i32 {
    if longs_len <= 0 || !(0..256).contains(&idx) {
        return ERR_ARGS;
    }
    let rc = std::panic::catch_unwind(AssertUnwindSafe(|| {
        let p = match pin_long_array(env, longs) {
            Ok(a) => a,
            Err(e) => return e.code(),
        };
        let src: &[i64] = p.as_slice();
        if src.len() < longs_len as usize {
            return ERR_LEN;
        }
        let epl = 7usize;
        let li = (idx as usize) / epl;
        if li >= longs_len as usize {
            return ERR_LEN;
        }
        let mask = (1u64 << 9) - 1;
        let shift = ((idx as usize) % epl) * 9;
        ((src[li] as u64 >> shift) & mask) as i32
    }));
    rc.unwrap_or(ERR_PANIC)
}

/// martor de ABI pentru self-testul de boot.
///
/// # Safety
/// Chemat de JVM; nu atinge nimic nesigur.
#[no_mangle]
pub unsafe extern "C" fn Java_ro_oxihybrid_palette_HeightMapCodec_abiVersion(
    _env: JniEnv,
    _clazz: JObject,
) -> i32 {
    2101
}

// legaturi la libraria de sus, fara avertismente
const _: fn(&[i64], &mut [u16]) -> bool = unpack_map;
const _: fn(&[u16], &mut Vec<i64>) = pack_map;
const _: fn(&[i64], usize) -> Option<u16> = get_height;
