//! Block-light propagation over one dense box of cells, bucketed BFS by level.
//!
//! Same algorithm as `native/light-bench` and `tools/ci/bench/lightparity`
//! (checksum parity proven there on a synthetic generator). This is NOT yet
//! vanilla light parity: vanilla `LightEngine` also handles sky light, section
//! boundaries and the chunk-neighbour queue. Do not enable on a tick path until
//! the server A/B in docs/NEXT.md (LIGHT-02) shows identical light data.

/// Index layout: `idx = x + dx * (y + dy * z)`.
pub const OK: i32 = 0;
pub const ERR_LEN: i32 = -1;
pub const ERR_DIM: i32 = -2;

/// Propagates block light into `light` (in place).
///
/// `light` must hold the emitted levels on entry (0..=15); on exit every cell
/// holds the maximum level reachable through non-opaque cells.
pub fn propagate(
    opaque: &[u8],
    light: &mut [u8],
    dx: usize,
    dy: usize,
    dz: usize,
) -> i32 {
    let n = match dx.checked_mul(dy).and_then(|v| v.checked_mul(dz)) {
        Some(v) if dx > 0 && dy > 0 && dz > 0 => v,
        _ => return ERR_DIM,
    };
    if opaque.len() < n || light.len() < n {
        return ERR_LEN;
    }
    let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); 16];
    for (i, &v) in light[..n].iter().enumerate() {
        let l = v as usize;
        if l > 0 {
            buckets[l.min(15)].push(i);
        }
    }
    let mut nb = [0usize; 6];
    for l in (1..=15usize).rev() {
        while let Some(idx) = buckets[l].pop() {
            if light[idx] as usize != l {
                continue;
            }
            let k = neighbours(idx, dx, dy, dz, &mut nb);
            for &m in &nb[..k] {
                if opaque[m] != 0 {
                    continue;
                }
                let nl = (l - 1) as u8;
                if nl > light[m] {
                    light[m] = nl;
                    buckets[nl as usize].push(m);
                }
            }
        }
    }
    OK
}

fn neighbours(idx: usize, dx: usize, dy: usize, dz: usize, out: &mut [usize; 6]) -> usize {
    let x = idx % dx;
    let y = (idx / dx) % dy;
    let z = idx / (dx * dy);
    let mut k = 0;
    if x > 0 {
        out[k] = idx - 1;
        k += 1;
    }
    if x + 1 < dx {
        out[k] = idx + 1;
        k += 1;
    }
    if y > 0 {
        out[k] = idx - dx;
        k += 1;
    }
    if y + 1 < dy {
        out[k] = idx + dx;
        k += 1;
    }
    if z > 0 {
        out[k] = idx - dx * dy;
        k += 1;
    }
    if z + 1 < dz {
        out[k] = idx + dx * dy;
        k += 1;
    }
    k
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_source_open_line() {
        // 5x1x1, no opaque cells, source 15 at x=0 -> 15,14,13,12,11
        let opaque = [0u8; 5];
        let mut light = [15u8, 0, 0, 0, 0];
        assert_eq!(propagate(&opaque, &mut light, 5, 1, 1), OK);
        assert_eq!(light, [15, 14, 13, 12, 11]);
    }

    #[test]
    fn opaque_blocks_light() {
        let opaque = [0u8, 1, 0];
        let mut light = [15u8, 0, 0];
        assert_eq!(propagate(&opaque, &mut light, 3, 1, 1), OK);
        assert_eq!(light, [15, 0, 0]);
    }

    #[test]
    fn bad_dims_refused() {
        let mut light = [0u8; 4];
        assert_eq!(propagate(&[0u8; 4], &mut light, 0, 2, 2), ERR_DIM);
        assert_eq!(propagate(&[0u8; 2], &mut light, 2, 2, 2), ERR_LEN);
    }
}

/// JNI surface (symbol checked by jni-wiring).
pub mod jni;
