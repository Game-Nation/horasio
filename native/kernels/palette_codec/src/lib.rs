//! Palette codec for MC 1.16.5 chunk sections -- kernel #20.
//!
//! PROVENANCE (owner directive 2026-12-27: "ia din alte proiecte, nu de la 0")
//! -----------------------------------------------------------------------
//! The idea and the bit-packing rules come from FerrumC (MIT, ferrumc-rs)
//! and the BeichenMC world model -- both studied in `docs/study/`
//! (ARCHITECTURE-beichenmc.md, CLAUDE-ferrumc.md). Taken as IDEA + RULES and
//! reimplemented here for 1.16.5; licence MIT => permissive, credit kept in
//! this header per the owner's attribution rule.
//!
//! WHY IT MATTERS HERE
//! -------------------
//! Every chunk save/load walks a section's palette storage: a LongArray of
//! bit-packed entries. Java unpacks it with loops over `MCLongArray`; the
//! profile of the save path (docs/user/HARVEST-TO-PERF-matrix.md, SectionArena
//! plan) says the unpack/pack of 4096 entries per section is the work we can
//! move off the GC heap. This kernel is the floor for that: bit-exact codec
//! for the 1.16.5 rules, parity-tested against a brute-force oracle.
//!
//! THE 1.16.5 RULE (differs from 1.13 and from 1.16+ datapack docs people
//! quote from memory): entries NEVER span two longs. `entries_per_long =
//! 64 / bits`, entry `i` lives in long `i / entries_per_long` at shift
//! `(i % entries_per_long) * bits`. Palette storage pads bits up to at
//! least 4; the direct (global) mode uses 13 bits for blocks in 1.16.5.
//!
//! WHAT IT IS NOT: no JNI in this file, no allocation on the hot path
//! (`unpack` writes into a caller-provided slice), no tick-path claim yet --
//! parity first, JNI face and Java bridge in the next step, routing measured
//! after that.

/// Paletă blocstate: lungime -> biți pe intrare (minim 4, regula 1.16).
#[must_use]
pub fn bits_for(palette_len: usize) -> u8 {
    if palette_len <= 1 {
        return 4;
    }
    let mut bits = 4u8;
    while (1usize << bits) < palette_len {
        bits += 1;
    }
    bits
}

/// Modul direct (paleta globala) pentru blocuri in 1.16.5.
pub const DIRECT_BITS_BLOCKS: u8 = 13;

/// Decodheaza `out.len()` intrari dintr-un LongArray 1.16.5.
/// intoarce `false` (si NU scrie in `out`) daca datele nu cad.
#[must_use]
pub fn unpack(longs: &[i64], bits: u8, out: &mut [u16]) -> bool {
    if bits == 0 || bits > 16 || out.is_empty() {
        return false;
    }
    let epl = (64u32 / bits as u32) as usize;
    let mask = (1u64 << bits) - 1;
    let longs_needed = out.len().div_ceil(epl);
    if longs.len() < longs_needed {
        return false;
    }
    for (i, slot) in out.iter_mut().enumerate() {
        let long = longs[i / epl] as u64;
        let shift = (i % epl) * bits as usize;
        *slot = ((long >> shift) & mask) as u16;
    }
    true
}

/// Encodheaza `values` in LongArray 1.16.5 (aceeasi regula fara span).
pub fn pack(values: &[u16], bits: u8, out: &mut Vec<i64>) {
    out.clear();
    if bits == 0 || bits > 16 || values.is_empty() {
        return;
    }
    let epl = (64u32 / bits as u32) as usize;
    let longs_needed = values.len().div_ceil(epl);
    out.resize(longs_needed, 0);
    let mask = (1u64 << bits) - 1;
    for (i, v) in values.iter().enumerate() {
        let li = i / epl;
        let shift = (i % epl) * bits as usize;
        out[li] |= (((*v as u64) & mask) << shift) as i64;
    }
}

/// O singura intrare, fara a despacheta tot (drumul de citire la sav).
#[must_use]
pub fn get(longs: &[i64], bits: u8, idx: usize) -> Option<u16> {
    if bits == 0 || bits > 16 {
        return None;
    }
    let epl = (64u32 / bits as u32) as usize;
    let li = idx / epl;
    if li >= longs.len() {
        return None;
    }
    let mask = (1u64 << bits) - 1;
    let shift = (idx % epl) * bits as usize;
    Some(((longs[li] as u64 >> shift) & mask) as u16)
}

/// Numarul de intrari pe long pentru un bitwidth (folosit de test si JNI).
#[must_use]
pub fn entries_per_long(bits: u8) -> usize {
    (64u32 / bits.max(1) as u32) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Oracle brutefort: aceeasi regula, scrisa independ, ca sa nu paletam
    /// propria greseala in ambele sensuri.
    fn oracle_get(longs: &[i64], bits: u8, idx: usize) -> u16 {
        let epl = 64 / bits as usize;
        let long = longs[idx / epl] as u64;
        let shift = (idx % epl) * bits as usize;
        let mask = (1u64 << bits) - 1;
        ((long >> shift) & mask) as u16
    }

    #[test]
    fn bits_for_respecta_regula_1_16() {
        assert_eq!(bits_for(0), 4);
        assert_eq!(bits_for(1), 4);
        assert_eq!(bits_for(16), 4);
        assert_eq!(bits_for(17), 5);
        assert_eq!(bits_for(32), 5);
        assert_eq!(bits_for(33), 6);
        assert_eq!(bits_for(256), 8);
        assert_eq!(bits_for(257), 9);
        // paleta de 4096 nu poate exista (max 4096 stari) -- limita superioara
        assert_eq!(bits_for(4096), 12);
    }

    #[test]
    fn exemplul_calculat_manual_bits4() {
        // bits=4 => 16 intrari pe long; valoarea 5 pe index 3 = shift 12.
        let long = 5i64 << 12;
        let mut out = [0u16; 4096];
        assert!(unpack(&[long], 4, &mut out[0..16]));
        assert_eq!(out[3], 5);
        assert_eq!(out[0], 0);
        assert_eq!(out[15], 0);
        assert_eq!(get(&[long], 4, 3), Some(5));
    }

    #[test]
    fn drumul_fara_span_niciodata() {
        // pentru fiecare bitwidth, intrarea 0 si intrarea epl NU impart un long
        for bits in 4u8..=15 {
            let epl = entries_per_long(bits);
            let n = epl * 3;
            let mut vals = vec![0u16; n];
            vals[0] = (1u16 << bits) - 1; // max
            vals[epl] = (1u16 << bits) - 1; // max, intr-un long nou
            let mut packed = Vec::new();
            pack(&vals, bits, &mut packed);
            assert_eq!(packed.len(), 3);
            // long-ul 0 are max pe bitii de jos si zero sus (fara span)
            let l0 = packed[0] as u64;
            let mask = (1u64 << bits) - 1;
            assert_eq!(l0 & mask, mask, "bits {bits}: intrarea 0");
            assert_eq!(l0 >> (64 - bits), 0, "bits {bits}: ultimul slot e gol (fara span)");
            let mut back = vec![0u16; n];
            assert!(unpack(&packed, bits, &mut back));
            assert_eq!(back, vals, "bits {bits}: drum dus-intors");
        }
    }

    #[test]
    fn paritate_bit_cu_bit_cu_oracle_pe_4096() {
        // xorshift deterministic, 7 bitwidth-uri reale (4..9 + 13 direct)
        let mut state = 0x9E3779B97F4A7C15u64;
        for bits in [4u8, 5, 6, 7, 8, 9, 13] {
            let max = (1u16 << bits) - 1;
            let vals: Vec<u16> = (0..4096)
                .map(|_| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    ((state >> 11) as u16 & max) as u16
                })
                .collect();
            let mut packed = Vec::new();
            pack(&vals, bits, &mut packed);
            let epl = entries_per_long(bits);
            let longs_needed = 4096usize.div_ceil(epl);
            assert_eq!(packed.len(), longs_needed);
            // kernel vs oracle, toate cele 4096 intrari
            for i in 0..4096usize {
                assert_eq!(
                    get(&packed, bits, i),
                    Some(oracle_get(&packed, bits, i)),
                    "bits {bits}, idx {i}: kernel != oracle"
                );
            }
            let mut back = vec![0u16; 4096];
            assert!(unpack(&packed, bits, &mut back));
            assert_eq!(back, vals, "bits {bits}: unpack != original");
        }
    }

    #[test]
    fn date_gresite_sunt_refuzate_fara_panica() {
        let mut out = [0u16; 16];
        assert!(!unpack(&[], 4, &mut out)); // prea putini longi
        assert!(!unpack(&[0], 0, &mut out)); // bits=0
        assert!(!unpack(&[0], 17, &mut out)); // bits peste limita
        assert_eq!(get(&[0], 4, 999), None); // index in afara
        let mut empty: Vec<i64> = Vec::new();
        pack(&[], 4, &mut empty);
        assert!(empty.is_empty());
    }

    #[test]
    fn zero_in_zero_iesire() {
        let longs = vec![0i64; 256]; // bits 4, 4096 intrari
        let mut out = vec![9u16; 4096];
        assert!(unpack(&longs, 4, &mut out));
        assert!(out.iter().all(|v| *v == 0));
    }
}

/// Suprafata JNI (vezi jni.rs; numele decurg din ro.oxihybrid.palette.PaletteCodec).
pub mod jni;
