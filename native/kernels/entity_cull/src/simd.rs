//! SSE2 batch path for the frustum test — two boxes per vector instruction.
//!
//! # Where this comes from
//!
//! The dispatch discipline is harvested from Horizon's `horizon-simd` crate
//! (reimplemented here, not copied: our kernel is MIT, theirs is not ours to
//! take verbatim). The three rules that mattered, kept:
//!
//! 1. **ISA selection happens once, outside the hot loop.** There is no
//!    per-lane or per-plane feature check; `cull_boxes` picks this path once
//!    per call, on `target_arch = "x86_64"` where SSE2 is part of the baseline
//!    target and needs no runtime detection at all.
//! 2. **Strict IEEE-754, no FMA contraction.** Every dot product is written as
//!    separate `mul` then `add` in the same association order as the scalar
//!    `nx * x + ny * y + nz * z` then `+ d`. Rust does not contract `a * b + c`
//!    into an FMA, and neither does this file, so both paths round identically
//!    and the parity test compares bit-for-bit, not approximately.
//! 3. **Unaligned loads, bounds checked before the vector access.** The box
//!    slice is validated by `cull_boxes` before this module sees it; `get`
//!    guards each pair anyway, because a kernel that decides "cannot be seen"
//!    must never read past the end to decide faster.
//!
//! # Why the plane normals stay scalar
//!
//! Both lanes of a vector are tested against the SAME six planes, so the
//! positive-vertex choice (`if nx >= 0.0 { max } else { min }`) is one scalar
//! branch per plane, not per lane — the branch predictor sees twelve values
//! per batch (six planes × two calls), and the vector work is then branch-free
//! `mul`/`add`/`cmp`.
//!
//! # NaN
//!
//! `_mm_cmplt_pd(dot, 0.0)` is false for NaN, exactly like the scalar
//! `dot < 0.0`, so a broken box is kept on both paths. The parity test pins
//! this down with NaN boxes at odd and even indices.

#[cfg(target_arch = "x86_64")]
use crate::{Aabb, Plane, FLOATS_PER_BOX, PLANES};

/// Cull `n` boxes against `planes`, writing `1` (visible) or `0` (culled) into
/// `out[0..n]` and returning the number of visible boxes.
///
/// Processes pairs of boxes per vector sequence; the odd tail (if `n` is odd)
/// runs the scalar `visible_` so there is exactly one implementation of the
/// boundary semantics to keep in step.
#[cfg(target_arch = "x86_64")]
pub(crate) fn cull_boxes_sse2(
    boxes: &[f64],
    planes: &[Plane; PLANES],
    out: &mut [u8],
    n: usize,
) -> usize {
    let mut visible = 0usize;
    let mut i = 0usize;
    // Pairs: box i and box i+1 in one vector sequence.
    while i + 1 < n {
        let b0 = i * FLOATS_PER_BOX;
        match boxes.get(b0..b0 + 2 * FLOATS_PER_BOX) {
            Some(chunk) => visible += cull_pair(chunk, planes, &mut out[i..i + 2]),
            None => {
                // Cannot happen after `cull_boxes`'s layout check; if it ever
                // does, decide the rest scalar-side rather than skip writes.
                return visible + fill_scalar(boxes, planes, out, i, n);
            }
        }
        i += 2;
    }
    if i < n {
        visible += fill_scalar(boxes, planes, out, i, n);
    }
    visible
}

/// Scalar tail (and safety net): the same loop `cull_boxes` used before the
/// vector path existed, one box at a time.
#[cfg(target_arch = "x86_64")]
fn fill_scalar(boxes: &[f64], planes: &[Plane; PLANES], out: &mut [u8], from: usize, n: usize) -> usize {
    let mut visible = 0usize;
    // Same iterator shape as the reference loop: enumerate keeps the index
    // that `Aabb::from_flat` needs without a subscript, so clippy's
    // needless_range_loop has nothing to complain about.
    for (j, slot) in out.iter_mut().enumerate().skip(from).take(n - from) {
        let v = match Aabb::from_flat(boxes, j) {
            Some(b) => {
                if super::visible_(&b, planes) {
                    1
                } else {
                    0
                }
            }
            None => 1,
        };
        *slot = v;
        visible += v as usize;
    }
    visible
}

/// Decide one PAIR of boxes. `chunk` is exactly twelve `f64` (two boxes),
/// `out` is exactly two bytes.
///
/// # Safety
///
/// Called only with `chunk.len() == 12` and `out.len() == 2`, both guaranteed
/// by the caller. All SSE2 intrinsics are baseline on `x86_64`, so no
/// `#[target_feature]` boundary is crossed.
#[cfg(target_arch = "x86_64")]
#[inline]
fn cull_pair(chunk: &[f64], planes: &[Plane; PLANES], out: &mut [u8]) -> usize {
    use std::arch::x86_64::*;

    // SAFETY: the two `loadu_pd` reads take 2 doubles each from a 12-double
    // slice; `b0..b0+6` and `b1..b1+6` are inside it. No alignment assumed.
    unsafe {
        // Box A (lanes come from A and B via unpack: lane0 = A, lane1 = B).
        let a_m = _mm_loadu_pd(chunk.as_ptr());
        let a_x = _mm_loadu_pd(chunk.as_ptr().add(2));
        let a_y = _mm_loadu_pd(chunk.as_ptr().add(4));
        // Box B.
        let b_m = _mm_loadu_pd(chunk.as_ptr().add(6));
        let b_x = _mm_loadu_pd(chunk.as_ptr().add(8));
        let b_y = _mm_loadu_pd(chunk.as_ptr().add(10));

        // Per-coordinate vectors: lane0 = A's value, lane1 = B's value.
        let min_x = _mm_unpacklo_pd(a_m, b_m); // A.minx, B.minx
        let min_y = _mm_unpackhi_pd(a_m, b_m); // A.miny, B.miny
        let min_z = _mm_unpacklo_pd(a_x, b_x); // A.minz, B.minz
        let max_x = _mm_unpackhi_pd(a_x, b_x); // A.maxx, B.maxx
        let max_y = _mm_unpacklo_pd(a_y, b_y); // A.maxy, B.maxy
        let max_z = _mm_unpackhi_pd(a_y, b_y); // A.maxz, B.maxz

        let zero = _mm_setzero_pd();
        let mut culled = _mm_setzero_pd();

        for p in planes {
            // Same plane for both lanes -> one scalar branch, not per lane.
            // Written exactly like `Aabb::positive_vertex_dot`.
            let (vx, vy, vz) = if p.nx >= 0.0 {
                if p.ny >= 0.0 {
                    if p.nz >= 0.0 {
                        (max_x, max_y, max_z)
                    } else {
                        (max_x, max_y, min_z)
                    }
                } else if p.nz >= 0.0 {
                    (max_x, min_y, max_z)
                } else {
                    (max_x, min_y, min_z)
                }
            } else if p.ny >= 0.0 {
                if p.nz >= 0.0 {
                    (min_x, max_y, max_z)
                } else {
                    (min_x, max_y, min_z)
                }
            } else if p.nz >= 0.0 {
                (min_x, min_y, max_z)
            } else {
                (min_x, min_y, min_z)
            };
            let nx = _mm_set1_pd(p.nx);
            let ny = _mm_set1_pd(p.ny);
            let nz = _mm_set1_pd(p.nz);
            // ((nx*x + ny*y) + nz*z) + d — same association as scalar, no FMA.
            let mut dot = _mm_add_pd(_mm_mul_pd(nx, vx), _mm_mul_pd(ny, vy));
            dot = _mm_add_pd(dot, _mm_mul_pd(nz, vz));
            dot = _mm_add_pd(dot, _mm_set1_pd(p.d));
            // `dot < 0.0` culls; NaN -> false -> kept, like the scalar test.
            culled = _mm_or_pd(culled, _mm_cmplt_pd(dot, zero));
        }

        // movemask: bit0 = lane0 (box A), bit1 = lane1 (box B). Set = culled.
        let bits = _mm_movemask_pd(culled) & 0b11;
        let a_vis = u8::from(bits & 0b01 == 0);
        let b_vis = u8::from(bits & 0b10 == 0);
        out[0] = a_vis;
        out[1] = b_vis;
        (a_vis + b_vis) as usize
    }
}

#[cfg(all(test, target_arch = "x86_64"))]
mod parity {
    use super::super::{cull_boxes, cull_boxes_scalar, FLOATS_PER_BOX, PLANES};

    /// Deterministic LCG so the parity run is the same on every machine.
    struct Lcg(u64);
    impl Lcg {
        fn next_f64(&mut self, lo: f64, hi: f64) -> f64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let unit = ((self.0 >> 11) as f64) / ((1u64 << 53) as f64);
            lo + unit * (hi - lo)
        }
    }

    fn identity_planes() -> Vec<f64> {
        vec![
            1.0, 0.0, 0.0, 32.0, -1.0, 0.0, 0.0, 32.0, 0.0, 1.0, 0.0, 32.0, 0.0, -1.0, 0.0, 32.0,
            0.0, 0.0, 1.0, 32.0, 0.0, 0.0, -1.0, 32.0,
        ]
    }

    /// Run both paths on the same buffers and assert byte-identical answers.
    fn assert_parity(boxes: &[f64], planes: &[f64]) {
        let n = boxes.len() / FLOATS_PER_BOX;
        let mut a = vec![0u8; n];
        let mut b = vec![0u8; n];
        let va = cull_boxes_scalar(boxes, planes, &mut a).unwrap();
        let vb = cull_boxes(boxes, planes, &mut b).unwrap();
        assert_eq!(va, vb, "visible count differs at n={n}");
        assert_eq!(a, b, "per-box decisions differ at n={n}");
    }

    #[test]
    fn parity_on_the_doc_fixtures() {
        // The same shapes the module tests use, batched so pairs and the odd
        // tail both run: origin (kept), far behind (culled), on-plane (kept),
        // past-plane (culled), NaN (kept).
        let mut boxes = Vec::new();
        boxes.extend([-0.3, 0.0, -0.3, 0.3, 1.8, 0.3]); // origin: kept
        boxes.extend([-0.3, 0.0, -1000.3, 0.3, 1.8, -999.7]); // behind: culled
        boxes.extend([-0.3, 0.0, 32.0, 0.3, 1.8, 32.6]); // on-plane: kept
        boxes.extend([-0.3, 0.0, 32.001, 0.3, 1.8, 32.6]); // past: culled
        boxes.extend([f64::NAN, 0.0, 0.0, f64::NAN, 1.8, 0.3]); // NaN: kept
        assert_parity(&boxes, &identity_planes());
    }

    #[test]
    fn parity_on_random_batches_including_odd_counts_and_nan() {
        for seed in [1u64, 42, 0xC0FFEE, u64::MAX] {
            let mut rng = Lcg(seed);
            for &n in &[1usize, 2, 3, 17, 64, 999] {
                let mut boxes = Vec::with_capacity(n * FLOATS_PER_BOX);
                for i in 0..n {
                    let x = rng.next_f64(-120.0, 120.0);
                    let y = rng.next_f64(-64.0, 64.0);
                    let z = rng.next_f64(-120.0, 120.0);
                    if i % 97 == 96 {
                        boxes.extend([f64::NAN, y, z, x, y + 1.8, z]);
                    } else if i % 31 == 30 {
                        // Degenerate: a point box, still a legal box.
                        boxes.extend([x, y, z, x, y, z]);
                    } else {
                        boxes.extend([x - 0.3, y, z - 0.3, x + 0.3, y + 1.8, z + 0.3]);
                    }
                }
                assert_parity(&boxes, &identity_planes());
            }
        }
    }

    #[test]
    fn parity_on_a_second_plane_set_culled_heavy() {
        // Planes that cull almost everything, so the vector path spends most
        // of its time in the "culled" state and the counts still match.
        let planes = vec![
            0.0, 0.0, -1.0, -50.0, // everything with z > 50? (d = -50 -> keep z <= -50 side)
            1.0, 0.0, 0.0, -60.0, -1.0, 0.0, 0.0, -60.0, 0.0, 1.0, 0.0, -64.0, 0.0, -1.0, 0.0,
            -64.0, 0.0, 0.0, 1.0, -1000.0,
        ];
        assert_eq!(planes.len(), PLANES * 4);
        let mut rng = Lcg(7);
        let n = 501; // odd
        let mut boxes = Vec::with_capacity(n * FLOATS_PER_BOX);
        for _ in 0..n {
            let x = rng.next_f64(-200.0, 200.0);
            let y = rng.next_f64(-100.0, 100.0);
            let z = rng.next_f64(-200.0, 200.0);
            boxes.extend([x, y, z, x + 0.6, y + 1.8, z + 0.6]);
        }
        assert_parity(&boxes, &planes);
    }
}
