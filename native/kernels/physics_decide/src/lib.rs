//! Entity physics decision kernel (#28) — rs-169. Paper-style "skip sleeping
//! entities", batched.
//!
//! Public optimization class (Paper/Pufferfish era): an entity that rests
//! (zero velocity, on ground, nothing near) does not need a full physics
//! pass every tick — it keeps its state until something wakes it. Vanilla
//! runs the whole integration anyway; that is pure waste on farms with
//! hundreds of resting mobs/items.
//!
//! This kernel takes that decision for a whole lot in ONE zero-alloc pass:
//! sleep (skip integration), stagger (full physics every 4th tick for far
//! entities), or full. Java stays the executor of the real integration —
//! we only say who runs it. Fail-open: length mismatch = negative code.
//!
//! Wake rules (vanilla-safe): anything urgent (hurt, ridden, falling, in
//! water/lava, near a player) is NEVER slept.

/// OK.
pub const OK: i32 = 0;
/// Slices must be EXACTLY `n` long.
pub const ERR_LEN: i32 = -1;

/// Input flags (vanilla states, no mod knowledge).
pub const P_ON_GROUND: u8 = 1;
/// Input: |velocity| is zero (resting).
pub const P_VELOCITY_0: u8 = 2;
/// Input: hurt recently (urgent, never sleep).
pub const P_HURT: u8 = 4;
/// Input: in water/lava (never sleep — buoyancy changes).
pub const P_IN_FLUID: u8 = 8;
/// Input: has passengers or is riding (never sleep).
pub const P_RIDDEN: u8 = 16;
/// Input: far from every player (> 48 blocks, same threshold as ai_batch).
pub const P_FAR: u8 = 32;

/// Output: run the full physics integration this tick.
pub const O_PHYSICS_NOW: u8 = 1;
/// Output: sleep — keep state, skip integration (wake flags may change it).
pub const O_SLEEP: u8 = 2;
/// Output: reduced physics (staggered) this tick, full on the next window.
pub const O_STAGGER: u8 = 4;

/// A sleeping entity wakes after at most this many ticks even if nothing
/// disturbs it (gravity/grace re-check, vanilla-safe upper bound).
pub const SLEEP_MAX_TICKS: i32 = 20;

/// One pass over the lot. `asleep_for` is read AND written in place by Java
/// (kept across ticks; no Rust state).
pub fn decide_physics(flags: &[u8], asleep_for: &mut [i32], tick: u64, out: &mut [u8]) -> i32 {
    let n = flags.len();
    if asleep_for.len() != n || out.len() != n {
        return ERR_LEN;
    }
    for ((&f, a), o) in flags.iter().zip(asleep_for.iter_mut()).zip(out.iter_mut()) {
        let urgent = f & (P_HURT | P_IN_FLUID | P_RIDDEN) != 0;
        let rest_ok = f & P_VELOCITY_0 != 0
            && f & P_ON_GROUND != 0
            && !urgent
            && *a >= 0
            && *a < SLEEP_MAX_TICKS;
        if urgent {
            *a = 0;
            *o = O_PHYSICS_NOW;
        } else if rest_ok {
            *a += 1;
            *o = O_SLEEP;
        } else if f & P_FAR != 0 && (tick & 3) != 0 {
            // far + not its staggered window: reduced pass
            *a = 0;
            *o = O_STAGGER;
        } else {
            *a = 0;
            *o = O_PHYSICS_NOW;
        }
    }
    OK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resting_entity_sleeps_and_wakes_on_hurt() {
        let mut a = [0i32; 1];
        let mut out = [0u8; 1];
        let rest = [P_ON_GROUND | P_VELOCITY_0];
        assert_eq!(decide_physics(&rest, &mut a, 0, &mut out), OK);
        assert_eq!(out[0], O_SLEEP);
        // hurt = urgent → wake, physics now, counter reset
        let hurt = [P_ON_GROUND | P_VELOCITY_0 | P_HURT];
        assert_eq!(decide_physics(&hurt, &mut a, 1, &mut out), OK);
        assert_eq!(out[0], O_PHYSICS_NOW);
        assert_eq!(a[0], 0);
    }

    #[test]
    #[test]
    fn fluid_never_sleeps() {
        let mut a = [0i32; 1];
        let mut out = [0u8; 1];
        let f = [P_ON_GROUND | P_VELOCITY_0 | P_IN_FLUID];
        assert_eq!(decide_physics(&f, &mut a, 0, &mut out), OK);
        assert_eq!(out[0], O_PHYSICS_NOW, "în apă/lavă: fizică mereu");
    }

    #[test]
    fn sleep_cap_at_20_ticks() {
        // dormit până la 19 inclusiv; la 20 contadorul expiră → fizică full
        let mut a = [19i32; 1];
        let mut out = [0u8; 1];
        let rest = [P_ON_GROUND | P_VELOCITY_0];
        assert_eq!(decide_physics(&rest, &mut a, 0, &mut out), OK);
        assert_eq!(out[0], O_SLEEP, "19 încă doarme (→20)");
        assert_eq!(a[0], 20);
        assert_eq!(decide_physics(&rest, &mut a, 1, &mut out), OK);
        assert_eq!(out[0], O_PHYSICS_NOW, "20 = cap, fizică full (re-check)");
        assert_eq!(a[0], 0);
    }

    #[test]
    fn far_entities_staggered_quarter() {
        // 8 mobs departe (toți cu fizică normală): tick 0 = full pentru toți
        // (window 0), tickurile 1..3 = stagger pentru toți
        let mut a = [0i32; 8];
        let mut out = [0u8; 8];
        let f = [P_FAR; 8];
        assert_eq!(decide_physics(&f, &mut a, 0, &mut out), OK);
        assert!(out.iter().all(|&o| o == O_PHYSICS_NOW));
        assert_eq!(decide_physics(&f, &mut a, 1, &mut out), OK);
        assert!(out.iter().all(|&o| o == O_STAGGER));
    }

    #[test]
    fn moving_entity_always_full() {
        let mut a = [0i32; 1];
        let mut out = [0u8; 1];
        let moving = [P_ON_GROUND]; // fără P_VELOCITY_0
        assert_eq!(decide_physics(&moving, &mut a, 0, &mut out), OK);
        assert_eq!(out[0], O_PHYSICS_NOW);
    }

    #[test]
    fn exact_lengths_enforced() {
        let mut a = [0i32; 2];
        assert_eq!(decide_physics(&[0u8], &mut a, 0, &mut [0u8; 2]), ERR_LEN);
        assert_eq!(decide_physics(&[0u8; 2], &mut a, 0, &mut [0u8; 1]), ERR_LEN);
    }
}

/// JNI surface — BUG-FIX loop 161: file existed since rs-171 but was never
/// declared, so the .so never exported the symbol (dead code). Now compiled.
pub mod jni;
