//! ns/box for the scalar reference vs the SSE2 pair loop, on the same data.
//!
//! Run (release, or the numbers are noise):
//!
//! ```text
//! cargo run --release -p oxihybrid-entity-cull --example cull_bench
//! ```
//!
//! What it is for: proving the vector path actually wins on THIS machine
//! before anyone claims a tick-level number. The kernel-internal result is
//! the only honest claim this file makes; how much of a tick it is worth
//! depends on how many boxes a player batch carries, which is a server
//! measurement, not a benchmark's.

use std::time::Instant;

use oxihybrid_entity_cull::{cull_boxes, cull_boxes_scalar};

struct Lcg(u64);

impl Lcg {
    fn next_f64(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let unit = ((self.0 >> 11) as f64) / ((1u64 << 53) as f64);
        lo + unit * (hi - lo)
    }
}

fn identity_planes() -> Vec<f64> {
    vec![
        1.0, 0.0, 0.0, 32.0, -1.0, 0.0, 0.0, 32.0, 0.0, 1.0, 0.0, 32.0, 0.0, -1.0, 0.0, 32.0, 0.0,
        0.0, 1.0, 32.0, 0.0, 0.0, -1.0, 32.0,
    ]
}

fn main() {
    let n = 500_000usize;
    let mut rng = Lcg(0xC0FFEE);
    let mut boxes = Vec::with_capacity(n * 6);
    for _ in 0..n {
        // A spread that culls a realistic mix: some far behind the viewer,
        // some outside the side planes, some inside the frustum.
        let x = rng.next_f64(-300.0, 300.0);
        let y = rng.next_f64(-64.0, 64.0);
        let z = rng.next_f64(-300.0, 300.0);
        boxes.extend([x - 0.3, y, z - 0.3, x + 0.3, y + 1.8, z + 0.3]);
    }
    let planes = identity_planes();
    let iters = 20usize;

    let mut out_s = vec![0u8; n];
    let mut out_v = vec![0u8; n];

    // Warm both paths (page in the buffers, fill the branch predictors).
    let warm_s = cull_boxes_scalar(&boxes, &planes, &mut out_s).unwrap();
    let warm_v = cull_boxes(&boxes, &planes, &mut out_v).unwrap();
    assert_eq!(warm_s, warm_v, "parity broke during warmup");
    assert_eq!(out_s, out_v, "per-box parity broke during warmup");

    let t0 = Instant::now();
    let mut vis_s = 0usize;
    for _ in 0..iters {
        vis_s = cull_boxes_scalar(&boxes, &planes, &mut out_s).unwrap();
    }
    let dt_s = t0.elapsed();

    let t1 = Instant::now();
    let mut vis_v = 0usize;
    for _ in 0..iters {
        vis_v = cull_boxes(&boxes, &planes, &mut out_v).unwrap();
    }
    let dt_v = t1.elapsed();

    assert_eq!(vis_s, vis_v, "parity broke during timing");
    assert_eq!(out_s, out_v, "per-box parity broke during timing");

    let calls = (iters * n) as f64;
    let ns_s = dt_s.as_nanos() as f64 / calls;
    let ns_v = dt_v.as_nanos() as f64 / calls;
    let speedup = ns_s / ns_v;

    println!("boxes per iteration : {n}");
    println!("iterations          : {iters}");
    println!("visible per batch   : {vis_v} of {n}");
    println!("scalar              : {ns_s:.3} ns/box  ({:.3} ms/batch)", ns_s * n as f64 / 1e6);
    println!("sse2 (auto path)    : {ns_v:.3} ns/box  ({:.3} ms/batch)", ns_v * n as f64 / 1e6);
    println!("speedup             : {speedup:.2}x");
    if out_s != out_v {
        std::process::exit(1);
    }
}
