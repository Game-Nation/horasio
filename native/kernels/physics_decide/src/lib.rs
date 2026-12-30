//! The batched physics decision (kernel #28) — the Pufferfish "skip sleeping
//! entities" idea, reimplemented in the house style: integers in, bytes out,
//! zero allocations on the decision path.
//!
//! # The rule (one pass over the whole lot)
//!
//! * Hurt, in fluid or ridden → integrate **now**, and reset the rest
//!   counter. Anything that is being hurt, swimming or carrying a rider is
//!   visibly interacting with the world.
//! * Not resting (no onGround+velocity-0 pair) → integrate now, reset.
//! * Resting and far → **SLEEP**: the entity stands on the ground with zero
//!   velocity, so integration is a visual no-op; the hook skips travel for
//!   this tick. The `STAGGER` bit rides along so receipts can count how
//!   much integration was deferred.
//! * Resting but near a player → integrate now (vanilla), the rest counter
//!   still grows in place for whoever adds a sleep-after-N rule later.
//!
//! # The state is the CALLER's, and that is deliberate
//!
//! `asleepFor` is an in/out array: the kernel increments it while the entity
//! rests and zeroes it the moment it does not. The kernel owns no per-entity
//! table — a Rust-side HashMap would be a lock and an allocation per tick.
//! The current hook passes a fresh counter per call, which is exactly the
//! shape "no state yet": SLEEP then fires on the flags alone (far + resting),
//! and a caller that keeps the counter across ticks gets the longer sleep
//! for free, no kernel change needed.
//!
//! # Fail open, always
//!
//! `OK` (0) means `out` carries `n` verdicts; any negative code means "run
//! the Java path for the whole batch".

/// Contract version, checked before the first call.
pub const ABI_VERSION: i32 = 1;

pub const OK: i32 = 0;
/// `n` was negative or a slice was too short.
pub const ERR_LEN: i32 = -1;
/// The kernel panicked. Fall back to Java.
pub const ERR_PANIC: i32 = -3;

/// Flags in, mirroring `PH_*` in NativeLibrary.
pub const F_ON_GROUND: u8 = 1;
pub const F_VELOCITY_0: u8 = 2;
pub const F_HURT: u8 = 4;
pub const F_IN_FLUID: u8 = 8;
pub const F_RIDDEN: u8 = 16;
pub const F_FAR: u8 = 32;

/// Verdicts out, mirroring `PH_O_*` in NativeLibrary.
pub const O_NOW: u8 = 1;
pub const O_SLEEP: u8 = 2;
pub const O_STAGGER: u8 = 4;

/// One physics decision pass over `n` entities; `asleep` is updated in
/// place (increment while resting, zero the moment the entity moves or is
/// acted upon).
pub fn decide_all(
    flags: &[u8],
    asleep: &mut [i32],
    tick: i64,
    out: &mut [u8],
) -> i32 {
    let _ = tick; // reserved for a per-tick stagger policy; the flags rule is complete
    let n = out.len();
    if n == 0 || flags.len() < n || asleep.len() < n {
        return ERR_LEN;
    }
    for i in 0..n {
        let f = flags[i];
        let urgent = f & (F_HURT | F_IN_FLUID | F_RIDDEN) != 0;
        let resting = f & (F_ON_GROUND | F_VELOCITY_0) == (F_ON_GROUND | F_VELOCITY_0);
        if urgent || !resting {
            asleep[i] = 0;
            out[i] = O_NOW;
        } else {
            asleep[i] = asleep[i].saturating_add(1);
            if f & F_FAR != 0 {
                out[i] = O_SLEEP | O_STAGGER;
            } else {
                out[i] = O_NOW;
            }
        }
    }
    OK
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hurt, in fluid or ridden: always integrate now, counter reset.
    #[test]
    fn urgent_integrates_now() {
        for f in [F_HURT, F_IN_FLUID, F_RIDDEN] {
            let mut asleep = [17i32];
            let mut out = [0u8; 1];
            let rc = decide_all(&[f], &mut asleep, 100, &mut out);
            assert_eq!(rc, OK);
            assert_eq!(out[0], O_NOW, "flag {f} must integrate");
            assert_eq!(asleep[0], 0, "urgent resets the rest counter");
        }
    }

    /// A resting FAR entity sleeps this tick; the counter keeps growing.
    #[test]
    fn resting_far_sleeps() {
        let mut asleep = [0i32];
        let mut out = [0u8; 1];
        let rc = decide_all(
            &[F_ON_GROUND | F_VELOCITY_0 | F_FAR],
            &mut asleep,
            100,
            &mut out,
        );
        assert_eq!(rc, OK);
        assert_eq!(out[0], O_SLEEP | O_STAGGER);
        assert_eq!(asleep[0], 1);
    }

    /// A resting NEAR entity integrates (players watch it) — but the rest
    /// counter still grows, so a stateful caller can sleep it later.
    #[test]
    fn resting_near_integrates_but_counts_rest() {
        let mut asleep = [0i32];
        let mut out = [0u8; 1];
        let rc = decide_all(
            &[F_ON_GROUND | F_VELOCITY_0],
            &mut asleep,
            100,
            &mut out,
        );
        assert_eq!(rc, OK);
        assert_eq!(out[0], O_NOW);
        assert_eq!(asleep[0], 1);
    }

    /// Moving (no onGround+velocity-0 pair) resets the counter and integrates.
    #[test]
    fn moving_resets_rest() {
        let mut asleep = [59i32];
        let mut out = [0u8; 1];
        let rc = decide_all(&[F_FAR], &mut asleep, 100, &mut out);
        assert_eq!(rc, OK);
        assert_eq!(out[0], O_NOW);
        assert_eq!(asleep[0], 0);
    }

    /// Short inputs are a refusal, not a panic: Java decides for the batch.
    #[test]
    fn short_inputs_refuse() {
        let mut asleep = [0i32; 2];
        let mut out = [0u8; 3];
        assert_eq!(decide_all(&[0; 2], &mut asleep, 0, &mut out), ERR_LEN);
        let mut asleep_short = [0i32; 1];
        assert_eq!(decide_all(&[0; 3], &mut asleep_short, 0, &mut out), ERR_LEN);
    }
}

/// The JNI surface. Declared so the `#[export_name]` exports are compiled
/// into the `cdylib`; without this line the file is dead text and the `.so`
/// exports nothing the JVM can bind to (the spatial_hash lesson).
pub mod jni;
