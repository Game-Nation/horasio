//! The batched AI decision (kernel #26) — Pufferfish-era ideas, industry
//! proven, reimplemented in the house style: integers in, bytes out, zero
//! allocations on the decision path.
//!
//! # The rule (one pass over the whole lot)
//!
//! * HURT or ATTACK → the mob runs its AI **now**, flagged URGENT. A hurt mob
//!   must path this tick or it dies to something it never saw; an attacking
//!   mob is mid-interaction with a player.
//! * IN_WATER → AI now. Vanilla water mobs sink and drown without their
//!   swim goals; there is no safe "skip" for them, so there is none here.
//! * Near a player (dist2 < FAR_DIST2) → AI now + path now. Everything a
//!   player can see runs exactly as vanilla.
//! * Far and calm → the AI pass is **staggered**: `(tick + id) % 4 == 0`
//!   gets AI_NOW, the other three ticks get 0, which the hook reads as
//!   "skip serverAiStep this tick". The `ids` the caller passes exist for
//!   exactly this: without them every far mob would decide on the same tick
//!   and the savings would collapse into one spike every fourth tick.
//!
//! # Fail open, always
//!
//! `OK` (0) means `out` carries `n` verdicts; any negative code means "run
//! the Java path for the whole batch", and the hook does exactly that. The
//! call site (`EntityDecideHook.aiSkip`) treats every Throwable, missing
//! library and negative code the same way and disables itself instead of
//! tick-looping errors.

/// Contract version, checked before the first call.
pub const ABI_VERSION: i32 = 1;

pub const OK: i32 = 0;
/// `n` was negative or a slice was too short.
pub const ERR_LEN: i32 = -1;
/// The kernel panicked. Fall back to Java.
pub const ERR_PANIC: i32 = -3;

/// Flags in, mirroring `AI_F_*` in NativeLibrary.
pub const F_GOAL: u8 = 1;
pub const F_HURT: u8 = 2;
pub const F_WATER: u8 = 4;
pub const F_ATTACK: u8 = 8;

/// Verdicts out, mirroring `AI_O_*` in NativeLibrary.
pub const O_AI_NOW: u8 = 1;
pub const O_PATH_NOW: u8 = 2;
pub const O_URGENT: u8 = 4;

/// Squared distance at which a mob counts as FAR (48 blocks) — the same
/// constant the hook carries; a disagreement here would split the decision.
pub const FAR_DIST2: i32 = 2304;

/// A far, calm mob runs its AI once in this many ticks.
pub const AI_EVERY: i64 = 4;

/// One decision pass over `n` entities.
///
/// `out[i]` is the verdict bit-set for entity `i`: 0 = skip AI this tick,
/// `O_AI_NOW`/`O_PATH_NOW`/`O_URGENT` = run now. The `ids` stagger the far
/// mobs so the skipped work does not bunch up on one tick.
pub fn decide_all(
    dist2: &[i32],
    flags: &[u8],
    ids: &[i32],
    tick: i64,
    out: &mut [u8],
) -> i32 {
    let n = out.len();
    if n == 0 || dist2.len() < n || flags.len() < n || ids.len() < n {
        return ERR_LEN;
    }
    for i in 0..n {
        let f = flags[i];
        let urgent = f & (F_HURT | F_ATTACK) != 0;
        let water = f & F_WATER != 0;
        let near = dist2[i] < FAR_DIST2;
        out[i] = if urgent || water || near {
            O_AI_NOW | O_PATH_NOW | if urgent { O_URGENT } else { 0 }
        } else if (tick + ids[i] as i64).rem_euclid(AI_EVERY) == 0 {
            O_AI_NOW
        } else {
            0
        };
    }
    OK
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A near mob always runs AI + path, whatever the tick and the id.
    #[test]
    fn near_runs_every_tick() {
        let mut out = [0u8; 5];
        let rc = decide_all(&[0; 5], &[0; 5], &[9, 3, 7, 1, 8], 1234, &mut out);
        assert_eq!(rc, OK);
        assert!(out.iter().all(|&v| v == O_AI_NOW | O_PATH_NOW));
    }

    /// Hurt is urgent at any distance; urgency survives even far away.
    #[test]
    fn hurt_is_urgent() {
        let mut out = [0u8; 1];
        let rc = decide_all(&[999_999], &[F_HURT], &[2], 1235, &mut out);
        assert_eq!(rc, OK);
        assert_eq!(out[0], O_AI_NOW | O_PATH_NOW | O_URGENT);
    }

    /// Water mobs never skip: sinking and drowning are not a "saving".
    #[test]
    fn water_never_skips() {
        let mut out = [0u8; 1];
        let rc = decide_all(&[999_999], &[F_WATER], &[2], 1236, &mut out);
        assert_eq!(rc, OK);
        assert_eq!(out[0], O_AI_NOW | O_PATH_NOW);
    }

    /// A far, calm mob runs AI on its staggered tick and skips the rest —
    /// and the skip lands on DIFFERENT ticks for different ids.
    #[test]
    fn far_mobs_stagger_by_id() {
        let n = 4;
        let mut out = [0u8; 4];
        let tick: i64 = 1000;
        let rc = decide_all(&[999_999; 4], &[0; 4], &[0, 1, 2, 3], tick, &mut out);
        assert_eq!(rc, OK);
        // Each id fires on exactly one of the four consecutive ticks, so
        // over an AI_EVERY window every far mob gets its pass and no two of
        // them (with distinct ids mod 4) fire on the same tick.
        for k in 0..4i64 {
            decide_all(&[999_999; 4], &[0; 4], &[0, 1, 2, 3], tick + k, &mut out);
            let fired: Vec<usize> = (0..n).filter(|&i| out[i] & O_AI_NOW != 0).collect();
            assert_eq!(fired.len(), 1, "tick {k}: exactly one id runs AI");
        }
    }

    /// Short inputs are a refusal, not a panic: Java decides for the batch.
    #[test]
    fn short_inputs_refuse() {
        let mut out = [0u8; 3];
        assert_eq!(decide_all(&[0; 2], &[0; 3], &[0; 3], 0, &mut out), ERR_LEN);
        assert_eq!(decide_all(&[0; 3], &[0; 2], &[0; 3], 0, &mut out), ERR_LEN);
        assert_eq!(decide_all(&[0; 3], &[0; 3], &[0; 2], 0, &mut out), ERR_LEN);
    }
}

/// The JNI surface. Declared so the `#[export_name]` exports are compiled
/// into the `cdylib`; without this line the file is dead text and the `.so`
/// exports nothing the JVM can bind to (the spatial_hash lesson).
pub mod jni;

/// The A* path planner (rs-248, kernel v2): the mobs the decision marks
/// PATH_NOW get a real plan, not just a bit. Same house rules — integers
/// in, packed indices out, zero allocation, fail-open on every bound.
pub mod path;
