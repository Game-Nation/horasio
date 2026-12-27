//! A/B synthetic: kernel #20 vs Java-trivial unpack pe 512 sectiuni.
//! Identity: section_arena bench (512 x 8 KiB). Prints ns/section per bits.

use oxihybrid_palette_codec::unpack;

fn java_trivial_unpack(longs: &[i64], bits: u8, out: &mut [u16]) -> bool {
    // stilul "Java la-nceput": pe intrare, un get separat, cu epl recalculat
    if bits == 0 || bits > 16 || out.is_empty() {
        return false;
    }
    let epl = (64u32 / bits as u32) as usize;
    let mask = ((1u64 << bits) - 1) as u16;
    for i in 0..out.len() {
        let long = longs[i / epl] as u64;
        let shift = (i % epl) * bits as usize;
        out[i] = ((long >> shift) & mask as u64) as u16;
    }
    true
}

fn main() {
    let mut state = 0x9E3779B97F4A7C15u64;
    let sections = 512usize;
    for &bits in &[4u8, 8, 13] {
        let epl = (64u32 / bits as u32) as usize;
        let longs_needed = (4096usize).div_ceil(epl);
        let max = (1u64 << bits) - 1;
        // 512 sectiuni de date reale (xorshift), nu zero-uri
        let mut all: Vec<Vec<i64>> = Vec::with_capacity(sections);
        for _ in 0..sections {
            let mut sec = Vec::with_capacity(longs_needed);
            for _ in 0..longs_needed {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                sec.push((state & max) as i64);
            }
            all.push(sec);
        }
        let mut out = vec![0u16; 4096];
        let mut out2 = vec![0u16; 4096];

        // kernel: tot lotul, cronometrat
        let t0 = std::time::Instant::now();
        for sec in &all {
            let _ = unpack(sec, bits, &mut out);
        }
        let kernel_ns = t0.elapsed().as_nanos();

        // trivial: tot lotul, cronometrat
        let t1 = std::time::Instant::now();
        for sec in &all {
            let _ = java_trivial_unpack(sec, bits, &mut out2);
        }
        let trivial_ns = t1.elapsed().as_nanos();

        // paritate si pe datele bench (nu doar in teste)
        assert_eq!(out, out2, "bits {bits}: kernel != trivial pe datele bench");

        println!(
            "PALETTE-BENCH bits={} sectiuni={} kernel={}ns trivial={}ns castig={:.2}x (ns/sectiune kernel {} vs trivial {})",
            bits,
            sections,
            kernel_ns,
            trivial_ns,
            trivial_ns as f64 / kernel_ns.max(1) as f64,
            kernel_ns / sections as u128,
            trivial_ns / sections as u128,
        );
    }
}
