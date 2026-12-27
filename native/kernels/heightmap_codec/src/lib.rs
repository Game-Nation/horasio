//! HeightMap codec for MC 1.16.5 chunk save path -- kernel #21.
//!
//! PROVENANCE (owner directive: take from other Rust projects, not from zero)
//! ---------------------------------------------------------------------------
//! Same rules family as `palette_codec` (kernel #20, FerrumC MIT): the
//! bit-packing discipline (never span a long, pad to usable bits) comes from
//! the FerrumC/BeichenMC world model studied in `docs/study/`. Reimplemented
//! for the 1.16.5 heightmap shape; Apache-2.0 header, credit kept here.
//!
//! WHY IT MATTERS
//! --------------
//! Every chunk save writes heightmaps to NBT: 7 maps x 256 values, 9 bits
//! each in 1.16.5 (max height 384 + 1), packed 7 values per long (9*7=63
//! bits used, 1 spare) with the no-span rule. Vanilla Java unpacks them
//! with loops over `MCLongArray`; this kernel is the native floor for that
//! work, same shape the palette kernel already proved on real bytes.
//!
//! WHAT IT IS NOT: no JNI face yet (next step, like kernel #20), no tick
//! path claim, no allocation on the hot path.

/// inaltimi 1.16.5: 9 biti per valoare (0..=511 pentru 1.16: -64..384+1).
pub const HEIGHT_BITS: u8 = 9;
/// 7 harti standard la 1.16.5 (MOTION_BLOCKING etc. -- ordinea e a vanilla).
pub const MAP_COUNT: usize = 7;
/// 16x16 coloane per harta.
pub const MAP_VALUES: usize = 256;

/// valori pe long la 9 biti fara span = 7 (63 biti utili).
#[must_use]
pub fn values_per_long(bits: u8) -> usize {
    (64u32 / bits.max(1) as u32) as usize
}

/// Decodheaza o harta de 256 inaltimi din long-urile 1.16.5.
/// intoarce false daca datele nu cad (refuz, nu repair).
#[must_use]
pub fn unpack_map(longs: &[i64], out: &mut [u16]) -> bool {
    if out.len() != MAP_VALUES {
        return false;
    }
    let epl = values_per_long(HEIGHT_BITS);
    let needed = MAP_VALUES.div_ceil(epl);
    if longs.len() < needed {
        return false;
    }
    let mask = (1u64 << HEIGHT_BITS) - 1;
    for (i, slot) in out.iter_mut().enumerate() {
        let long = longs[i / epl] as u64;
        let shift = (i % epl) * HEIGHT_BITS as usize;
        *slot = ((long >> shift) & mask) as u16;
    }
    true
}

/// Encodheaza 256 inaltimi in formatul 1.16.5 (37 longi, 9*7=63 biti utili).
pub fn pack_map(values: &[u16], out: &mut Vec<i64>) {
    out.clear();
    if values.len() != MAP_VALUES {
        return;
    }
    let epl = values_per_long(HEIGHT_BITS);
    let needed = MAP_VALUES.div_ceil(epl);
    out.resize(needed, 0);
    let mask = (1u64 << HEIGHT_BITS) - 1;
    for (i, v) in values.iter().enumerate() {
        let li = i / epl;
        let shift = (i % epl) * HEIGHT_BITS as usize;
        out[li] |= (((*v as u64) & mask) << shift) as i64;
    }
}

/// Citeste o singura inaltime (drumul de citire la sav).
#[must_use]
pub fn get_height(longs: &[i64], idx: usize) -> Option<u16> {
    if idx >= MAP_VALUES {
        return None;
    }
    let epl = values_per_long(HEIGHT_BITS);
    let li = idx / epl;
    if li >= longs.len() {
        return None;
    }
    let mask = (1u64 << HEIGHT_BITS) - 1;
    let shift = (idx % epl) * HEIGHT_BITS as usize;
    Some(((longs[li] as u64 >> shift) & mask) as u16)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// oracle independent, aceeasi regula scrisa altfel.
    fn oracle_get(longs: &[i64], idx: usize) -> u16 {
        let epl = 64 / HEIGHT_BITS as usize;
        let long = longs[idx / epl] as u64;
        let shift = (idx % epl) * HEIGHT_BITS as usize;
        ((long >> shift) & ((1u64 << HEIGHT_BITS) - 1)) as u16
    }

    #[test]
    fn formatul_1_16_5_este_7_pe_long_37_longi() {
        assert_eq!(values_per_long(HEIGHT_BITS), 7);
        let values = vec![0u16; MAP_VALUES];
        let mut out = Vec::new();
        pack_map(&values, &mut out);
        assert_eq!(out.len(), 37); // 256/7 = 36.57 -> 37 longi
    }

    #[test]
    fn exemplu_calculat_manual() {
        // valoarea 300 pe index 0: 300 = 0b100101100 in 9 biti, shift 0
        let mut out = Vec::new();
        let mut values = vec![0u16; MAP_VALUES];
        values[0] = 300;
        pack_map(&values, &mut out);
        assert_eq!(out[0], 300);
        assert_eq!(get_height(&out, 0), Some(300));
        // index 7 = primul bit al longului urmator (fara span!)
        values[7] = 511;
        pack_map(&values, &mut out);
        assert_eq!(out[1] as u64 & ((1 << 9) - 1), 511);
        assert_eq!(out[1] as u64 >> 63, 0); // bitul 64 liber (63 utili)
    }

    #[test]
    fn paritate_bit_cu_bit_pe_256_cu_xorshift() {
        let mut state = 0x9E3779B97F4A7C15u64;
        let max = (1u16 << HEIGHT_BITS) - 1;
        let values: Vec<u16> = (0..MAP_VALUES)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                ((state >> 11) as u16 & max) as u16
            })
            .collect();
        let mut packed = Vec::new();
        pack_map(&values, &mut packed);
        for i in 0..MAP_VALUES {
            assert_eq!(
                get_height(&packed, i),
                Some(oracle_get(&packed, i)),
                "idx {i}: kernel != oracle"
            );
        }
        let mut back = vec![0u16; MAP_VALUES];
        assert!(unpack_map(&packed, &mut back));
        assert_eq!(back, values);
    }

    #[test]
    fn refuzuri_fara_panica() {
        let mut out = vec![0u16; MAP_VALUES];
        assert!(!unpack_map(&[], &mut out)); // prea putini longi
        assert!(!unpack_map(&vec![0i64; 5], &mut out)); // 5 < 37
        let mut bad = vec![0u16; 255];
        assert!(!unpack_map(&vec![0i64; 37], &mut bad)); // lungime gresita
        assert_eq!(get_height(&[], 0), None);
        assert_eq!(get_height(&vec![0i64; 37], 256), None);
        let mut empty: Vec<i64> = Vec::new();
        pack_map(&vec![0u16; 255], &mut empty); // lungime gresita -> nimic
        assert!(empty.is_empty());
    }

    #[test]
    fn toate_zero_raman_zero() {
        let mut out = Vec::new();
        pack_map(&vec![0u16; MAP_VALUES], &mut out);
        assert!(out.iter().all(|l| *l == 0));
        let mut back = vec![9u16; MAP_VALUES];
        assert!(unpack_map(&out, &mut back));
        assert!(back.iter().all(|v| *v == 0));
    }
}

/// Suprafata JNI (vezi jni.rs; numele decurg din ro.oxihybrid.palette.HeightMapCodec).
pub mod jni;
