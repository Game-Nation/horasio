//! Clean-room worldgen performance benchmark for the OxiMC motor.
//!
//! Measures the column_heights pipeline (the clean-room improved-Perlin
//! worldgen in rust-server/src/chunk.rs: public-domain Ken Perlin math, 3
//! octaves, surface height 4..=32 per column) so terrain-generation cost is a
//! number, not a claim.
//!
//! Zero dependencies: `cargo run --release --bin worldgen_bench` on any machine
//! with a Rust toolchain, no crates.io, no network.

use std::hint::black_box;
use std::time::Instant;

/// Clean-room improved Perlin (2D): Ken Perlin's public-domain reference
/// algorithm, permutation shuffled with a vanilla-style LCG. The same algorithm
/// that rust-server/src/chunk.rs uses for column_heights -- reproduced here so
//! the benchmark is self-contained and does not depend on the server binary's
/// module layout.
struct Perlin2 {
    perm: [u8; 512],
}

impl Perlin2 {
    fn from_seed(seed: u64) -> Self {
        let mut state = seed ^ 0x9E37_79B9_7F4A_7C15;
        let mut p = [0u8; 256];
        for (i, v) in p.iter_mut().enumerate() {
            *v = i as u8;
        }
        for i in (1..256).rev() {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let j = ((state >> 33) as usize) % (i + 1);
            p.swap(i, j);
        }
        let mut perm = [0u8; 512];
        for (i, v) in perm.iter_mut().enumerate() {
            *v = p[i & 255];
        }
        Perlin2 { perm }
    }

    fn grad(&self, hash: u8, x: f64, y: f64) -> f64 {
        let h = hash & 15;
        let u = if h < 8 { x } else { y };
        let v = if h < 4 { y } else { x };
        let a = if h & 1 == 0 { u } else { -u };
        let b = if h & 2 == 0 { v } else { -v };
        a + b
    }

    fn noise(&self, x: f64, y: f64) -> f64 {
        let xi = (x.floor() as i64 & 255) as usize;
        let yi = (y.floor() as i64 & 255) as usize;
        let xf = x - x.floor();
        let yf = y - y.floor();
        let u = xf * xf * xf * (xf * (xf * 6.0 - 15.0) + 10.0);
        let v = yf * yf * yf * (yf * (yf * 6.0 - 15.0) + 10.0);
        let aa = self.perm[self.perm[xi] as usize + yi] as i64;
        let ab = self.perm[self.perm[xi] as usize + yi + 1] as i64;
        let ba = self.perm[self.perm[(xi + 1) & 255] as usize + yi] as i64;
        let bb = self.perm[self.perm[(xi + 1) & 255] as usize + yi + 1] as i64;
        // 2D: lerp along x then y, matching chunk.rs
        let x1 = lerp(u, self.grad(aa as u8, xf, yf), self.grad(ba as u8, xf - 1.0, yf));
        let x2 = lerp(
            u,
            self.grad(ab as u8, xf, yf - 1.0),
            self.grad(bb as u8, xf - 1.0, yf - 1.0),
        );
        lerp(v, x1, x2)
    }
}

fn lerp(t: f64, a: f64, b: f64) -> f64 {
    a + t * (b - a)
}

/// Surface height per column: 3 octaves (48/16/8 block scales), hills 4..=32.
/// Identical shape to chunk.rs::column_heights.
fn column_heights(n: &Perlin2, cx: i32, cz: i32) -> [u8; 256] {
    let mut out = [0u8; 256];
    for z in 0..16usize {
        for x in 0..16usize {
            let wx = (cx * 16 + x as i32) as f64;
            let wz = (cz * 16 + z as i32) as f64;
            let n1 = n.noise(wx / 48.0, wz / 48.0);
            let n2 = n.noise(wx / 16.0, wz / 16.0);
            let n3 = n.noise(wx / 8.0, wz / 8.0);
            let oct = n1 + 0.5 * n2 + 0.25 * n3;
            let norm = ((oct + 1.75) / 3.5).clamp(0.0, 1.0);
            let h = 4.0 + norm * 28.0;
            out[z * 16 + x] = h.round() as u8;
        }
    }
    out
}

fn median_us(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    v[v.len() / 2]
}

fn main() {
    const COLUMNS: usize = 200;
    const RUNS: usize = 30;
    const WORLD_SEED: u64 = 0x4F58_4948_5953_4D43; // "OXIHYSMC"

    let n = Perlin2::from_seed(WORLD_SEED);

    // Warm-up: OnceLock-free here, but the first pass still pays page faults.
    for cx in 0..2i32 {
        for cz in -1..1i32 {
            let _ = column_heights(&n, cx, cz);
        }
    }

    let mut heights_times = Vec::with_capacity(RUNS);

    for _ in 0..RUNS {
        let t = Instant::now();
        for cx in 0..COLUMNS as i32 {
            for cz in -8..8i32 {
                black_box(column_heights(&n, cx, cz));
            }
        }
        heights_times.push(t.elapsed().as_secs_f64() * 1e6);
    }

    let columns = (COLUMNS * 16) as f64;
    let med = median_us(heights_times.clone()) / 16.0;
    println!("clean-room worldgen benchmark (Perlin 3 octaves, 4..=32 hills)");
    println!("  seed: {WORLD_SEED:#x}  columns measured: {}  runs: {}", COLUMNS * 16, RUNS);
    println!(
        "  column_heights: median {:.0} us/chunk  ({:.2} ns/column)",
        med,
        med * 1000.0 / columns
    );
    let total_us = median_us(heights_times.clone());
    println!(
        "  full pass:      median {:.0} us for {} chunks ({} columns)",
        total_us,
        COLUMNS,
        COLUMNS * 16
    );
}
