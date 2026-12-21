// Synthetic block-light propagation, bucketed BFS by level. Same generator, same
// algorithm and same checksum as tools/ci/bench/lightparity/LightParity.java.
// Measures the algorithm only. It is NOT vanilla parity; parity with vanilla
// light data is a later step.
use std::time::Instant;

const DX: usize = 16;
const DY: usize = 16;
const DZ: usize = 64;
const N: usize = DX * DY * DZ;
const ITERS: u64 = 200;

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

fn gen(seed: u64) -> (Vec<u8>, Vec<u8>) {
    let mut g = Lcg(seed);
    let mut opaque = vec![0u8; N];
    let mut emit = vec![0u8; N];
    for i in 0..N {
        let r = g.next();
        let r2 = g.next();
        opaque[i] = if r % 100 < 30 { 1 } else { 0 };
        if opaque[i] == 0 && r2 % 100 < 2 {
            emit[i] = (r2 % 16) as u8;
        }
    }
    (opaque, emit)
}

fn neighbours(idx: usize, out: &mut [usize; 6]) -> usize {
    let x = idx % DX;
    let y = (idx / DX) % DY;
    let z = idx / (DX * DY);
    let mut k = 0;
    if x > 0 {
        out[k] = idx - 1;
        k += 1;
    }
    if x + 1 < DX {
        out[k] = idx + 1;
        k += 1;
    }
    if y > 0 {
        out[k] = idx - DX;
        k += 1;
    }
    if y + 1 < DY {
        out[k] = idx + DX;
        k += 1;
    }
    if z > 0 {
        out[k] = idx - DX * DY;
        k += 1;
    }
    if z + 1 < DZ {
        out[k] = idx + DX * DY;
        k += 1;
    }
    k
}

fn propagate(opaque: &[u8], emit: &[u8]) -> Vec<u8> {
    let mut light = emit.to_vec();
    let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); 16];
    for i in 0..N {
        if light[i] > 0 {
            buckets[light[i] as usize].push(i);
        }
    }
    let mut nb = [0usize; 6];
    for l in (1..=15usize).rev() {
        while let Some(idx) = buckets[l].pop() {
            if light[idx] as usize != l {
                continue;
            }
            let k = neighbours(idx, &mut nb);
            for &n in &nb[..k] {
                if opaque[n] == 1 {
                    continue;
                }
                let nl = (l - 1) as u8;
                if nl > light[n] {
                    light[n] = nl;
                    buckets[nl as usize].push(n);
                }
            }
        }
    }
    light
}

fn main() {
    let mut checksum: u64 = 0;
    let mut lit: u64 = 0;
    let t0 = Instant::now();
    for it in 0..ITERS {
        let (opaque, emit) = gen(it.wrapping_add(1));
        let light = propagate(&opaque, &emit);
        for (i, &v) in light.iter().enumerate() {
            checksum = checksum.wrapping_add((i as u64).wrapping_mul(31).wrapping_add(v as u64));
            if v > 0 {
                lit += 1;
            }
        }
    }
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    println!(
        "lang=rust iters={} cells={} checksum={} lit={} ms={:.3}",
        ITERS, N, checksum, lit, ms
    );
}
