//! The batched hopper timing decision (kernel #27) — vanilla timing
//! (8-tick cooldown, pull priority, push fallback) as a pure decision pass:
//! integers in, bytes out, zero allocations on the decision path.
//!
//! # The rule (one pass over the whole lot)
//!
//! * Cooldown still running → **IDLE** this tick; the counter decays in
//!   place. Vanilla does exactly this: a hopper that just moved an item
//!   waits 8 ticks before the next transfer.
//! * Cooldown expired and the hopper CAN pull → **PULL**, and the caller's
//!   cooldown is re-armed to 8 in place.
//! * Cannot pull but CAN push → **PUSH** (vanilla's fallback), re-arm 8.
//! * Neither → **IDLE** (a hopper above air, for instance).
//!
//! # What the hook does with it (FAZA 1)
//!
//! `HopperDecideHook.updateSkip` consults the kernel and counts the call
//! (`kernelCalls++` when rc is 0) but returns false — the receipts-only
//! phase. The verdicts in `out` are the FAZA-2 policy input: skip the
//! vanilla inventory tick for a confirmed IDLE hopper only when a measured
//! A/B says the skip is safe.
//!
//! # Fail open, always
//!
//! `OK` (0) means `out` carries `n` verdicts and `cooldown` was updated in
//! place; any negative code means "run the Java path for the whole batch".

/// Contract version, checked before the first call.
pub const ABI_VERSION: i32 = 1;

pub const OK: i32 = 0;
/// `n` was negative or a slice was too short.
pub const ERR_LEN: i32 = -1;
/// The kernel panicked. Fall back to Java.
pub const ERR_PANIC: i32 = -3;

/// Vanilla's transfer cooldown, in ticks.
pub const COOLDOWN_TICKS: i32 = 8;

/// Capabilities in, mirroring `H_CAN_*` in NativeLibrary.
pub const CAN_PULL: u8 = 1;
pub const CAN_PUSH: u8 = 2;

/// Verdicts out, mirroring `HO_O_*` in NativeLibrary.
pub const O_PULL: u8 = 1;
pub const O_PUSH: u8 = 2;
pub const O_IDLE: u8 = 4;

/// One hopper timing pass over `n` hoppers; `cooldown` is updated in place
/// (decay while waiting, re-arm on a transfer).
pub fn decide_all(cooldown: &mut [i32], can: &[u8], out: &mut [u8]) -> i32 {
    let n = out.len();
    if n == 0 || cooldown.len() < n || can.len() < n {
        return ERR_LEN;
    }
    for i in 0..n {
        if cooldown[i] > 0 {
            cooldown[i] -= 1;
            out[i] = O_IDLE;
        } else if can[i] & CAN_PULL != 0 {
            cooldown[i] = COOLDOWN_TICKS;
            out[i] = O_PULL;
        } else if can[i] & CAN_PUSH != 0 {
            cooldown[i] = COOLDOWN_TICKS;
            out[i] = O_PUSH;
        } else {
            out[i] = O_IDLE;
        }
    }
    OK
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Vanilla timing: after a transfer the hopper idles for exactly
    /// COOLDOWN_TICKS, then acts again.
    #[test]
    fn vanilla_cooldown_window() {
        let mut cd = [COOLDOWN_TICKS];
        let mut out = [0u8; 1];
        // 8 idle ticks...
        for t in 0..COOLDOWN_TICKS {
            let rc = decide_all(&mut cd, &[CAN_PULL], &mut out);
            assert_eq!(rc, OK);
            assert_eq!(out[0], O_IDLE, "tick {t}: still cooling down");
            assert_eq!(cd[0], COOLDOWN_TICKS - 1 - t);
        }
        // ...then it pulls and re-arms.
        let rc = decide_all(&mut cd, &[CAN_PULL], &mut out);
        assert_eq!(rc, OK);
        assert_eq!(out[0], O_PULL);
        assert_eq!(cd[0], COOLDOWN_TICKS);
    }

    /// Pull beats push when both are possible (vanilla priority).
    #[test]
    fn pull_priority() {
        let mut cd = [0i32];
        let mut out = [0u8; 1];
        let rc = decide_all(&mut cd, &[CAN_PULL | CAN_PUSH], &mut out);
        assert_eq!(rc, OK);
        assert_eq!(out[0], O_PULL);
    }

    /// Cannot pull, can push: the vanilla fallback, re-armed the same way.
    #[test]
    fn push_fallback() {
        let mut cd = [0i32];
        let mut out = [0u8; 1];
        let rc = decide_all(&mut cd, &[CAN_PUSH], &mut out);
        assert_eq!(rc, OK);
        assert_eq!(out[0], O_PUSH);
        assert_eq!(cd[0], COOLDOWN_TICKS);
    }

    /// Neither: idle, and the cooldown stays at zero (no negative decay).
    #[test]
    fn neither_is_idle_and_no_negative_decay() {
        let mut cd = [0i32];
        let mut out = [0u8; 1];
        for _ in 0..20 {
            let rc = decide_all(&mut cd, &[0u8], &mut out);
            assert_eq!(rc, OK);
            assert_eq!(out[0], O_IDLE);
            assert_eq!(cd[0], 0);
        }
    }

    /// Short inputs are a refusal, not a panic: Java decides for the batch.
    #[test]
    fn short_inputs_refuse() {
        let mut cd = [0i32; 2];
        let mut out = [0u8; 3];
        assert_eq!(decide_all(&mut cd, &[0; 3], &mut out), ERR_LEN);
        let mut cd_short = [0i32; 1];
        assert_eq!(decide_all(&mut cd_short, &[0; 3], &mut out), ERR_LEN);
    }
}

/// The JNI surface. Declared so the `#[export_name]` exports are compiled
/// into the `cdylib`; without this line the file is dead text and the `.so`
/// exports nothing the JVM can bind to (the spatial_hash lesson).
pub mod jni;
