//! Pattern 8: protocol VarInt encode on a packet-sized batch (join-path style).
//! Idea: the MIT packet code in ferrumc (ferrumc-rs/ferrumc, MIT) writes VarInts into a
//! buffer; reimplemented here, not copied. Naive = push a byte at a time into a Vec with no reserve;
//! new = reserve once with the worst-case size and write into a slice. Synthetic; parity checked.
use std::hint::black_box;
use std::time::Instant;

fn encode_naive(vals: &[i32]) -> Vec<u8> {
    let mut out = Vec::new();
    for &v in vals {
        let mut x = v as u32;
        loop {
            if x & !0x7F == 0 {
                out.push(x as u8);
                break;
            }
            out.push((x & 0x7F) as u8 | 0x80);
            x >>= 7;
        }
    }
    out
}

fn encode_reserved(vals: &[i32]) -> Vec<u8> {
    let mut out = vec![0u8; vals.len() * 5];
    let mut p = 0usize;
    for &v in vals {
        let mut x = v as u32;
        loop {
            if x & !0x7F == 0 {
                out[p] = x as u8;
                p += 1;
                break;
            }
            out[p] = (x & 0x7F) as u8 | 0x80;
            p += 1;
            x >>= 7;
        }
    }
    out.truncate(p);
    out
}

pub fn run(report: impl Fn(&str, f64, f64)) {
    let mut s: u64 = 0xD1B54A32D192ED03;
    let vals: Vec<i32> = (0..1_000_000)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            // mostly small ids and positions, some large
            let r = s % 100;
            if r < 80 { (s >> 20) as i32 & 0x3FFF } else { (s >> 8) as i32 }
        })
        .collect();

    let passes = 20;
    let t = Instant::now();
    let mut a = Vec::new();
    for _ in 0..passes {
        a = encode_naive(black_box(&vals));
    }
    let before = t.elapsed().as_secs_f64() * 1e3;
    let t = Instant::now();
    let mut b = Vec::new();
    for _ in 0..passes {
        b = encode_reserved(black_box(&vals));
    }
    let after = t.elapsed().as_secs_f64() * 1e3;
    assert_eq!(a, b, "varint parity");
    report("varint_encode_1M_x20", before, after);
}
