//! Hopper transfer decision kernel (#27) — rs-163.
//!
//! Vanilla 1.16.5 hopper loop (public mechanics): every hopper ticks every
//! game tick, checks "can I push into the container I face / below?" and
//! "can I pull from the container above / item entities?", with an 8-tick
//! cooldown after a successful transfer. 200+ hoppers spend 5–10 ms of the
//! 50 ms tick (modready 2026) because Java re-walks inventories per hopper.
//!
//! This kernel takes the DECISION out: one batched pass, integers in, byte
//! flags out, zero allocations. Java executes only what the flag says and
//! keeps the inventory-touching code (containers, item stacks) — the part
//! mods hook into stays untouched.
//!
//! Rules (vanilla order, cleaned):
//! 1. cooldown > 0: decrement, no action this tick.
//! 2. cooldown == 0 AND can pull (item above / entity in range) AND space
//!    above-target: PULL, cooldown = 8.
//! 3. else if cooldown == 0 AND can push (space in facing container):
//!    PUSH, cooldown = 8.
//! 4. else: idle.
//!
//! Fail-open: length mismatch = negative code, Java does its vanilla loop.

/// OK.
pub const OK: i32 = 0;
/// Slices must be EXACTLY `n` long (caller bug = refusal, not silent skip).
pub const ERR_LEN: i32 = -1;

/// Vanilla hopper cooldown after a successful transfer (8 game ticks).
pub const HOPPER_COOLDOWN: i32 = 8;

/// Input flag: the hopper can pull (item above or entity in range).
pub const H_CAN_PULL: u8 = 1;
/// Input flag: the hopper has somewhere to push (space in facing/below).
pub const H_CAN_PUSH: u8 = 2;

/// Output flag: perform the PULL this tick (then Java sets cooldown 8).
pub const O_PULL: u8 = 1;
/// Output flag: perform the PUSH this tick (then Java sets cooldown 8).
pub const O_PUSH: u8 = 2;
/// Output flag: idle (cooldown was running or nothing to do).
pub const O_IDLE: u8 = 4;

/// One pass over the hopper lot. `cooldown` is read AND written in place
/// (Java keeps the array across ticks — no Rust state, no allocation).
pub fn decide_hoppers(
    cooldown: &mut [i32],
    can: &[u8],
    out: &mut [u8],
) -> i32 {
    let n = cooldown.len();
    if can.len() != n || out.len() != n {
        return ERR_LEN;
    }
    for ((c, o), &cv) in cooldown
        .iter_mut()
        .zip(out.iter_mut())
        .zip(can.iter())
    {
        *o = if *c > 0 {
            *c -= 1;
            O_IDLE
        } else if cv & H_CAN_PULL != 0 {
            *c = HOPPER_COOLDOWN;
            O_PULL
        } else if cv & H_CAN_PUSH != 0 {
            *c = HOPPER_COOLDOWN;
            O_PUSH
        } else {
            O_IDLE
        };
    }
    OK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pull_wins_and_sets_vanilla_cooldown() {
        let mut cd = [0i32; 2];
        let can = [H_CAN_PULL | H_CAN_PUSH, H_CAN_PULL];
        let mut out = [0u8; 2];
        assert_eq!(decide_hoppers(&mut cd, &can, &mut out), OK);
        assert_eq!(out[0], O_PULL, "pull are prioritate (vanilla)");
        assert_eq!(cd[0], HOPPER_COOLDOWN);
        assert_eq!(out[1], O_PULL);
    }

    #[test]
    fn push_only_when_no_pull() {
        let mut cd = [0i32];
        let can = [H_CAN_PUSH];
        let mut out = [0u8; 1];
        assert_eq!(decide_hoppers(&mut cd, &can, &mut out), OK);
        assert_eq!(out[0], O_PUSH);
        assert_eq!(cd[0], HOPPER_COOLDOWN);
    }

    #[test]
    fn cooldown_counts_down_then_acts_again() {
        // vanilla: pull la tick 1 (cooldown 8), 8 tick-uri de pauză
        // (t2..t9 scad 8→0), iar la t10 pull din nou = 2 transferuri în 10
        let mut cd = [0i32; 1];
        let can = [H_CAN_PULL; 1];
        let mut out = [0u8; 1];
        let mut pulls = 0;
        for _ in 0..10 {
            assert_eq!(decide_hoppers(&mut cd, &can, &mut out), OK);
            if out[0] == O_PULL {
                pulls += 1;
            }
        }
        assert_eq!(pulls, 2, "transfer la 1 și la 10 = cooldown vanilla corect");
        assert_eq!(out[0], O_PULL);
    }

    #[test]
    fn idle_when_nothing_to_do() {
        let mut cd = [0i32; 1];
        let can = [0u8; 1];
        let mut out = [0u8; 1];
        assert_eq!(decide_hoppers(&mut cd, &can, &mut out), OK);
        assert_eq!(out[0], O_IDLE, "fără pull/push: idle, cooldown rămâne 0");
        assert_eq!(cd[0], 0);
    }

    #[test]
    fn empty_hopper_farm_worst_case_is_one_pass() {
        // 500 burlane goale (cea mai rea crucișătoare de sortare): o trecere,
        // toate idle, cooldown-urile rămân 0 — zero alocări, zero ramuri grele
        let mut cd = [0i32; 500];
        let can = [0u8; 500];
        let mut out = [0u8; 500];
        assert_eq!(decide_hoppers(&mut cd, &can, &mut out), OK);
        assert!(out.iter().all(|&o| o == O_IDLE));
    }

    #[test]
    fn exact_lengths_enforced() {
        let mut cd = [0i32; 2];
        assert_eq!(decide_hoppers(&mut cd, &[0u8], &mut [0u8; 2]), ERR_LEN);
        assert_eq!(decide_hoppers(&mut cd, &[0u8; 2], &mut [0u8; 1]), ERR_LEN);
    }
}

/// JNI surface (hoppersDecideAll) — same batch/fail-open contract as ai/physics.
pub mod jni;
