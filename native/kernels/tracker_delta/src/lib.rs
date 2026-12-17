//! Batched tracking deltas for player/entity visibility.
//!
//! # What it replaces
//!
//! Every tick, the server asks for every entity, for every player, whether the
//! player is within tracking range, and then adds or removes that player from
//! the entity's tracked set. Most pairs do not change state between ticks, but
//! the Java code still hashes and probes a set for every pair.
//!
//! This kernel keeps the tracked state as a bitset per entity (one bit per
//! player) and returns only the pairs whose bit flipped. The Java side applies
//! those deltas to the real tracker. Unchanged pairs cost one compare.
//!
//! # Contract
//!
//! * Positions are the horizontal (x, z) pair of each player and entity, as
//!   flat `f64` arrays: `players = [x0, z0, x1, z1, ...]`.
//! * A pair is in range when `dx*dx + dz*dz <= radius2`. The tie goes to
//!   tracked: a player exactly on the radius stays tracked. This is the same
//!   tie rule the entity culler uses (keep rather than drop when in doubt).
//! * Output order is entity-major, then player ascending, identical to the
//!   naive reference, so the Java side can apply deltas in order.
//! * `state` holds `entities * words` u64 words, `words = ceil(players / 64)`.
//!   It is owned by the caller and persists across ticks. Zero-initialised
//!   state means "nobody tracked yet".
//!
//! # What this does not do
//!
//! It does not decide what a tracked entity sends to a player, does not touch
//! chunks, does not handle vanilla's chunk-based range rule, and does not
//! replace any Java callback. Whether vanilla's range rule equals this radius
//! test is a separate check that the Java side must make before wiring.

/// Number of u64 words needed to hold one bit per player.
/// JNI bridge. Not re-exported from the root; see `jni.rs`.
pub mod jni;

pub fn words_for(players: usize) -> usize {
    players.div_ceil(64)
}

/// One pair whose tracking state changed this tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Delta {
    pub entity: u32,
    pub player: u32,
    /// `true` = became tracked (add), `false` = stopped being tracked (remove).
    pub tracked: bool,
}

/// Advance the tracked state by one tick and append every changed pair.
///
/// Returns the number of deltas appended. Panics are not expected: a size
/// mismatch returns `Err` instead, so a JNI caller can fall back to Java.
pub fn step(
    players: &[f64],
    entities: &[f64],
    radius2: f64,
    state: &mut [u64],
    out: &mut Vec<Delta>,
) -> Result<usize, &'static str> {
    if !players.len().is_multiple_of(2) || !entities.len().is_multiple_of(2) {
        return Err("coordinate array must hold x,z pairs");
    }
    let np = players.len() / 2;
    let ne = entities.len() / 2;
    let words = words_for(np);
    if state.len() != ne * words {
        return Err("state size does not match entities * words");
    }
    if !radius2.is_finite() || radius2 < 0.0 {
        return Err("radius2 must be finite and non-negative");
    }
    let before = out.len();
    for e in 0..ne {
        let ex = entities[2 * e];
        let ez = entities[2 * e + 1];
        let row = &mut state[e * words..(e + 1) * words];
        for p in 0..np {
            let dx = players[2 * p] - ex;
            let dz = players[2 * p + 1] - ez;
            let inside = dx * dx + dz * dz <= radius2;
            let word = p >> 6;
            let bit = 1u64 << (p & 63);
            let was = row[word] & bit != 0;
            if inside != was {
                if inside {
                    row[word] |= bit;
                } else {
                    row[word] &= !bit;
                }
                out.push(Delta { entity: e as u32, player: p as u32, tracked: inside });
            }
        }
    }
    Ok(out.len() - before)
}

/// Batched vanilla chunk-rule step (one call per tick, all entities x players).
///
/// Per entity `e`: `range = min(passenger_ranges[e], (view_distance - 1) * 16)`.
/// Pair is inside iff `entity_ok[e] != 0 && |dx| <= range && |dz| <= range`.
/// `entity_ok` carries the entity-side spectator term (0 = never tracked).
/// The viewer-spectator term is NOT handled here: the Java side must fall back
/// to its own path when any viewer is a spectator. Same delta/state contract
/// as `step`. Parity is checked in tests and in ChunkDeltaBench.
pub fn chunk_step(
    players: &[f64],
    entities: &[f64],
    passenger_ranges: &[f64],
    entity_ok: &[i32],
    view_distance: i32,
    state: &mut [u64],
    out: &mut Vec<Delta>,
) -> Result<usize, &'static str> {
    if !players.len().is_multiple_of(2) || !entities.len().is_multiple_of(2) {
        return Err("coordinate array must hold x,z pairs");
    }
    let np = players.len() / 2;
    let ne = entities.len() / 2;
    let words = words_for(np);
    if state.len() != ne * words {
        return Err("state size does not match entities * words");
    }
    if passenger_ranges.len() != ne || entity_ok.len() != ne {
        return Err("per-entity arrays must match entity count");
    }
    if view_distance < 1 {
        return Err("view_distance must be >= 1");
    }
    if passenger_ranges.iter().any(|r| !r.is_finite() || *r < 0.0) {
        return Err("passenger ranges must be finite and non-negative");
    }
    let vd_range = ((view_distance - 1) * 16) as f64;
    let before = out.len();
    for e in 0..ne {
        let ex = entities[2 * e];
        let ez = entities[2 * e + 1];
        let range = passenger_ranges[e].min(vd_range);
        let ok = entity_ok[e] != 0;
        let row = &mut state[e * words..(e + 1) * words];
        for p in 0..np {
            let dx = players[2 * p] - ex;
            let dz = players[2 * p + 1] - ez;
            let inside = ok && dx.abs() <= range && dz.abs() <= range;
            let word = p >> 6;
            let bit = 1u64 << (p & 63);
            let was = row[word] & bit != 0;
            if inside != was {
                if inside {
                    row[word] |= bit;
                } else {
                    row[word] &= !bit;
                }
                out.push(Delta { entity: e as u32, player: p as u32, tracked: inside });
            }
        }
    }
    Ok(out.len() - before)
}

/// Independent reference: one `bool` per pair, no bit tricks. Used as the
/// oracle in tests. Kept deliberately naive so a shared bug is unlikely.
pub fn step_naive(
    players: &[(f64, f64)],
    entities: &[(f64, f64)],
    radius2: f64,
    tracked: &mut [Vec<bool>],
) -> Vec<Delta> {
    let mut out = Vec::new();
    for (e, &(ex, ez)) in entities.iter().enumerate() {
        for (p, &(px, pz)) in players.iter().enumerate() {
            let dx = px - ex;
            let dz = pz - ez;
            let inside = dx * dx + dz * dz <= radius2;
            if tracked[e][p] != inside {
                tracked[e][p] = inside;
                out.push(Delta { entity: e as u32, player: p as u32, tracked: inside });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(v: &[(f64, f64)]) -> Vec<f64> {
        v.iter().flat_map(|&(x, z)| [x, z]).collect()
    }

    #[test]
    fn boundary_is_tracked_and_just_outside_is_not() {
        // radius 10 at origin; player exactly on the circle at (10, 0).
        let players = flat(&[(10.0, 0.0), (10.000001, 0.0)]);
        let entities = flat(&[(0.0, 0.0)]);
        let mut state = vec![0u64; words_for(2)];
        let mut out = Vec::new();
        let n = step(&players, &entities, 100.0, &mut state, &mut out).unwrap();
        assert_eq!(n, 1);
        assert_eq!(out[0], Delta { entity: 0, player: 0, tracked: true });
    }

    #[test]
    fn no_change_means_no_deltas() {
        let players = flat(&[(1.0, 1.0), (50.0, 50.0)]);
        let entities = flat(&[(0.0, 0.0)]);
        let mut state = vec![0u64; words_for(2)];
        let mut out = Vec::new();
        step(&players, &entities, 9.0, &mut state, &mut out).unwrap();
        out.clear();
        let n = step(&players, &entities, 9.0, &mut state, &mut out).unwrap();
        assert_eq!(n, 0);
    }

    #[test]
    fn leaving_range_emits_remove() {
        let entities = flat(&[(0.0, 0.0)]);
        let mut state = vec![0u64; words_for(1)];
        let mut out = Vec::new();
        step(&flat(&[(1.0, 0.0)]), &entities, 4.0, &mut state, &mut out).unwrap();
        out.clear();
        step(&flat(&[(9.0, 0.0)]), &entities, 4.0, &mut state, &mut out).unwrap();
        assert_eq!(out, vec![Delta { entity: 0, player: 0, tracked: false }]);
    }

    #[test]
    fn chunk_step_matches_naive_chunk_rule() {
        let mut seed: u64 = 0x9e3779b97f4a7c15;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        let np = 70;
        let ne = 33;
        let vd = 6;
        let mut players = Vec::new();
        for _ in 0..np {
            players.push(rnd() * 800.0 - 400.0);
            players.push(rnd() * 800.0 - 400.0);
        }
        let mut ents = Vec::new();
        let mut pass = Vec::new();
        let mut ok = Vec::new();
        for _ in 0..ne {
            ents.push(rnd() * 800.0 - 400.0);
            ents.push(rnd() * 800.0 - 400.0);
            pass.push([64.0, 128.0, 256.0][(rnd() * 3.0) as usize % 3]);
            ok.push(if rnd() < 0.9 { 1 } else { 0 });
        }
        let words = words_for(np);
        let mut state = vec![0u64; ne * words];
        let mut tracked = vec![vec![false; np]; ne];
        let mut out = Vec::new();
        for _tick in 0..20 {
            for p in 0..np {
                players[2 * p] += rnd() * 6.0 - 3.0;
                players[2 * p + 1] += rnd() * 6.0 - 3.0;
            }
            let before = out.len();
            chunk_step(&players, &ents, &pass, &ok, vd, &mut state, &mut out).unwrap();
            let got: Vec<Delta> = out[before..].to_vec();
            // naive oracle
            let mut want = Vec::new();
            for e in 0..ne {
                let range = pass[e].min(((vd - 1) * 16) as f64);
                for p in 0..np {
                    let dx = players[2 * p] - ents[2 * e];
                    let dz = players[2 * p + 1] - ents[2 * e + 1];
                    let inside = ok[e] != 0 && dx.abs() <= range && dz.abs() <= range;
                    if tracked[e][p] != inside {
                        tracked[e][p] = inside;
                        want.push(Delta { entity: e as u32, player: p as u32, tracked: inside });
                    }
                }
            }
            assert_eq!(got, want);
        }
    }

    #[test]
    fn rejects_bad_shapes() {
        let mut out = Vec::new();
        assert!(step(&[1.0], &[0.0, 0.0], 1.0, &mut [0u64; 1], &mut out).is_err());
        assert!(step(&[1.0, 2.0], &[0.0, 0.0], 1.0, &mut [0u64; 3], &mut out).is_err());
        assert!(step(&[1.0, 2.0], &[0.0, 0.0], f64::NAN, &mut [0u64; 1], &mut out).is_err());
        assert!(step(&[1.0, 2.0], &[0.0, 0.0], -1.0, &mut [0u64; 1], &mut out).is_err());
    }

    /// Parity against the naive oracle over many ticks, including more than
    /// 64 players so the multi-word path is exercised.
    #[test]
    fn matches_naive_reference_over_moving_population() {
        let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut rnd = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        let np = 131usize;
        let ne = 57usize;
        let mut players: Vec<(f64, f64)> =
            (0..np).map(|_| (rnd() * 200.0 - 100.0, rnd() * 200.0 - 100.0)).collect();
        let entities: Vec<(f64, f64)> =
            (0..ne).map(|_| (rnd() * 200.0 - 100.0, rnd() * 200.0 - 100.0)).collect();
        let r2 = 40.0 * 40.0;

        let words = words_for(np);
        let mut state = vec![0u64; ne * words];
        let mut naive_tracked = vec![vec![false; np]; ne];
        let mut total = 0usize;

        for _tick in 0..300 {
            for p in players.iter_mut() {
                p.0 += rnd() * 6.0 - 3.0;
                p.1 += rnd() * 6.0 - 3.0;
            }
            let mut fast = Vec::new();
            step(&flat(&players), &flat(&entities), r2, &mut state, &mut fast).unwrap();
            let slow = step_naive(&players, &entities, r2, &mut naive_tracked);
            assert_eq!(fast, slow, "delta mismatch");
            total += fast.len();
            // The bitset must agree with the naive table after every tick.
            for e in 0..ne {
                for p in 0..np {
                    let bit = state[e * words + (p >> 6)] & (1u64 << (p & 63)) != 0;
                    assert_eq!(bit, naive_tracked[e][p]);
                }
            }
        }
        assert!(total > 0, "test population never crossed the radius");
    }
}

/// Vanilla `EntityTracker` chunk-rule primitives, transcribed from the 1.16.5
/// server bytecode (`EntityTracker.func_219400_b`, `func_229843_b_`,
/// `func_241091_a_`, `ChunkManager.access$400`, `func_219232_a`).
/// Pure functions; parity is NOT yet established against Java.
pub mod chunk_rule {
    /// Effective block range: min(passenger-aware tracking range, (viewDistance - 1) * 16).
    /// `func_241091_a_` is an identity on its argument (MinecraftServer.func_230512_b_ returns it).
    pub fn effective_range(passenger_range_blocks: f64, view_distance: i32) -> f64 {
        let vd_range = ((view_distance - 1) * 16) as f64;
        if passenger_range_blocks < vd_range { passenger_range_blocks } else { vd_range }
    }

    /// Inside iff |dx| <= range and |dz| <= range and the entity's spectator term allows it.
    pub fn inside(dx: f64, dz: f64, range: f64, spectator_ok: bool) -> bool {
        spectator_ok && dx.abs() <= range && dz.abs() <= range
    }

    /// Floor division of a block coordinate into a chunk coordinate.
    pub fn block_to_chunk(b: f64) -> i32 {
        (b / 16.0).floor() as i32
    }

    /// Chebyshev chunk distance `max(|cx - vx|, |cz - vz|)` (`func_219232_a`).
    pub fn chunk_distance(cx: i32, cz: i32, vx: i32, vz: i32) -> i32 {
        (cx - vx).abs().max((cz - vz).abs())
    }

    /// Vanilla add gate (`EntityTracker.func_219400_b`, bytecode run 49998162798):
    /// the pair is tracked iff `inside && (forced || (holder_full && chunk_distance <= view))`.
    /// `holder_full` is `ChunkHolder.func_219298_c() != null` (the chunk's FULL future is complete).
    pub fn add_gate(inside: bool, forced: bool, holder_full: bool, chunk_dist: i32, view: i32) -> bool {
        inside && (forced || (holder_full && chunk_dist <= view))
    }

    /// One (tracked entity, viewer) pair in the batch form.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct PairIn {
        pub dx: f64,
        pub dz: f64,
        pub passenger_range: f64,
        pub view: i32,
        pub spectator_ok: bool,
        pub forced: bool,
        pub holder_full: bool,
        pub entity_cx: i32,
        pub entity_cz: i32,
        pub viewer_cx: i32,
        pub viewer_cz: i32,
    }

    /// Batch decision: out[i] = add_gate(...) for each pair. Pure, no allocation beyond `out`.
    pub fn decide_batch(pairs: &[PairIn], out: &mut Vec<bool>) {
        out.clear();
        out.reserve(pairs.len());
        for p in pairs {
            let range = effective_range(p.passenger_range, p.view);
            let ins = inside(p.dx, p.dz, range, p.spectator_ok);
            let dist = chunk_distance(p.entity_cx, p.entity_cz, p.viewer_cx, p.viewer_cz);
            out.push(add_gate(ins, p.forced, p.holder_full, dist, p.view));
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn range_is_clamped_by_view_distance() {
            assert_eq!(effective_range(256.0, 6), 80.0);
            assert_eq!(effective_range(64.0, 6), 64.0);
            assert_eq!(effective_range(256.0, 1), 0.0);
        }

        #[test]
        fn inside_is_square_and_respects_spectator_term() {
            assert!(inside(80.0, -80.0, 80.0, true));
            assert!(!inside(80.5, 0.0, 80.0, true));
            assert!(!inside(0.0, 0.0, 80.0, false));
        }

        #[test]
        fn chunk_distance_is_chebyshev() {
            assert_eq!(chunk_distance(3, -2, 0, 0), 3);
            assert_eq!(chunk_distance(-5, 4, -2, 1), 3);
        }

        #[test]
        fn block_to_chunk_floors_negatives() {
            assert_eq!(block_to_chunk(-0.5), -1);
            assert_eq!(block_to_chunk(15.9), 0);
            assert_eq!(block_to_chunk(16.0), 1);
        }

        #[test]
        fn add_gate_truth_table() {
            // inside is required
            assert!(!add_gate(false, true, true, 0, 10));
            // forced bypasses the chunk gate entirely
            assert!(add_gate(true, true, false, 99, 1));
            // not forced: needs FULL holder AND chunk distance <= view
            assert!(add_gate(true, false, true, 10, 10));
            assert!(!add_gate(true, false, false, 0, 10));
            assert!(!add_gate(true, false, true, 11, 10));
        }

        /// Independent reference, written from the bytecode description, not from add_gate.
        fn reference(p: &PairIn) -> bool {
            let vd_range = ((p.view - 1) * 16) as f64;
            let range = if p.passenger_range < vd_range { p.passenger_range } else { vd_range };
            let ins = p.spectator_ok && p.dx.abs() <= range && p.dz.abs() <= range;
            if !ins {
                return false;
            }
            if p.forced {
                return true;
            }
            let d = (p.entity_cx - p.viewer_cx).abs().max((p.entity_cz - p.viewer_cz).abs());
            p.holder_full && d <= p.view
        }

        #[test]
        fn decide_batch_matches_reference_on_a_grid() {
            let mut pairs = Vec::new();
            let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
            let mut next = || {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                seed
            };
            for _ in 0..20_000 {
                let r = next();
                pairs.push(PairIn {
                    dx: ((r % 600) as f64) - 300.0,
                    dz: (((r >> 10) % 600) as f64) - 300.0,
                    passenger_range: [64.0, 80.0, 160.0, 256.0][((r >> 20) % 4) as usize],
                    view: 1 + ((r >> 24) % 12) as i32,
                    spectator_ok: (r >> 30) % 5 != 0,
                    forced: (r >> 33) % 7 == 0,
                    holder_full: (r >> 36) % 3 != 0,
                    entity_cx: ((r >> 40) % 40) as i32 - 20,
                    entity_cz: ((r >> 46) % 40) as i32 - 20,
                    viewer_cx: ((r >> 52) % 40) as i32 - 20,
                    viewer_cz: ((r >> 56) % 40) as i32 - 20,
                });
            }
            let mut out = Vec::new();
            decide_batch(&pairs, &mut out);
            assert_eq!(out.len(), pairs.len());
            let mut trues = 0usize;
            for (p, got) in pairs.iter().zip(out.iter()) {
                assert_eq!(*got, reference(p), "pair {:?}", p);
                if *got { trues += 1; }
            }
            assert!(trues > 0 && trues < pairs.len(), "grid must exercise both outcomes");
        }
    }
}
