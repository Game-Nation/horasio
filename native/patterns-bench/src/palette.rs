//! Pattern 7: 4-bit indirect palette for one 16x16x16 chunk section.
//! Idea from valence_server `layer/chunk/paletted_container.rs` (MIT, valence-rs/valence):
//! a block-state array stored as a <=16-entry palette plus half-byte indices.
//! Reimplemented here (not a copy). Synthetic: a read-scan and a write loop over one section.
use std::hint::black_box;
use std::time::Instant;

const LEN: usize = 4096;

struct Naive(Vec<u16>);

struct Indirect {
    palette: Vec<u16>,
    nibbles: Vec<u8>, // 2048 bytes, two 4-bit indices per byte
}

impl Indirect {
    #[inline]
    fn get(&self, idx: usize) -> u16 {
        let n = (self.nibbles[idx >> 1] >> ((idx & 1) << 2)) & 0xF;
        self.palette[n as usize]
    }
    #[inline]
    fn set(&mut self, idx: usize, val: u16) {
        let p = match self.palette.iter().position(|v| *v == val) {
            Some(i) => i,
            None => {
                self.palette.push(val);
                self.palette.len() - 1
            }
        } as u8;
        let shift = (idx & 1) << 2;
        let b = &mut self.nibbles[idx >> 1];
        *b = (*b & !(0xF << shift)) | (p << shift);
    }
}

pub fn run(report: impl Fn(&str, f64, f64)) {
    // Section content: 12 distinct states, skewed like real terrain (stone/dirt/air dominate).
    let mut s: u64 = 0x9E3779B97F4A7C15;
    let mut next = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s
    };
    let pool: [u16; 12] = [0, 1, 9, 10, 11, 14, 15, 16, 17, 18, 19, 20];
    let data: Vec<u16> = (0..LEN)
        .map(|_| {
            let r = next() % 100;
            pool[if r < 40 { 1 } else if r < 60 { 0 } else { (r as usize) % 12 }]
        })
        .collect();

    let naive = Naive(data.clone());
    let mut ind = Indirect { palette: vec![], nibbles: vec![0; LEN / 2] };
    for (i, v) in data.iter().enumerate() {
        ind.set(i, *v);
    }
    assert!(ind.palette.len() <= 16);

    // Read: scan all 4096 blocks, 2000 passes, sum of state ids (parity checked).
    let passes = 2000;
    let t = Instant::now();
    let mut a = 0u64;
    for _ in 0..passes {
        for i in 0..LEN {
            a = a.wrapping_add(black_box(naive.0[black_box(i)]) as u64);
        }
    }
    let before = t.elapsed().as_secs_f64() * 1e3;
    let t = Instant::now();
    let mut b = 0u64;
    for _ in 0..passes {
        for i in 0..LEN {
            b = b.wrapping_add(black_box(ind.get(black_box(i))) as u64);
        }
    }
    let after = t.elapsed().as_secs_f64() * 1e3;
    assert_eq!(a, b, "palette read parity");
    report("palette_read_section_x2000", before, after);

    // Write: rewrite the section 2000 times (set path), parity checked at the end.
    let t = Instant::now();
    let mut nv = Naive(vec![0; LEN]);
    for _ in 0..passes {
        for i in 0..LEN {
            nv.0[i] = black_box(data[i]);
        }
    }
    let before = t.elapsed().as_secs_f64() * 1e3;
    let t = Instant::now();
    let mut iv = Indirect { palette: vec![], nibbles: vec![0; LEN / 2] };
    for _ in 0..passes {
        iv.palette.clear();
        iv.nibbles.iter_mut().for_each(|b| *b = 0);
        for i in 0..LEN {
            iv.set(i, black_box(data[i]));
        }
    }
    let after = t.elapsed().as_secs_f64() * 1e3;
    assert!((0..LEN).all(|i| iv.get(i) == nv.0[i]), "palette write parity");
    report("palette_write_section_x2000", before, after);
}
