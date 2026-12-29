//! Mob AI / pathfinding decision kernel (#26) — rs-158.
//!
//! Clean-room pe regulile PUBLICE din 1.16.5 (entity-activation-range) plus
//! ideile măsurate public de optimizatori pe mobs (Path finder / coderoasis
//! 2026): mobs departe de jucători rulează goal/target selectors rar și
//! eșalonat, pathfinding are BUGET fix pe tick, urgențele trec peste tot.
//! Codul de mai jos e scris de noi de la zero; batched integers in, bytes out
//! (forma care face Rust să câștige, nu per-entity — lecția spatial_hash).
//!
//! # Ce rezolvă
//!
//! „3.000 mobs = 3.000 cicluri AI în fiecare tick de 50ms" (coderoasis) și
//! „village dawn rush" (valfuri de pathfinding la răsărit, CurseForge) —
//! decizia are/nu are AI + are/nu are path se ia aici, în O trecere, zero
//! alocări; Java execută doar ce bifa spune. Fail-open: lungimi greșite =
//! cod negativ, JVM decide singur în Java.

/// OK.
pub const OK: i32 = 0;
/// Slices shorter than `n` (the caller re-sends the batch or uses Java).
pub const ERR_LEN: i32 = -1;

/// Flag input: mob-ul are un goal activ (goal selector running).
pub const F_GOAL: u8 = 1;
/// Flag input: rănit în ultimele 10s (urgent bypass).
pub const F_HURT: u8 = 2;
/// Flag input: în apă/lavă (niciodată throttle — nu trebuie să se înace).
pub const F_WATER: u8 = 4;
/// Flag input: are țintă de atac (urgent bypass).
pub const F_ATTACK: u8 = 8;

/// Output flag: mobul rulează AI-ul în tick-ul ăsta.
pub const O_AI_NOW: u8 = 1;
/// Output flag: mobul pornește un calcul de path în tick-ul ăsta.
pub const O_PATH_NOW: u8 = 2;
/// Output flag: urgent (a trecut peste throttle și peste buget).
pub const O_URGENT: u8 = 4;

/// Raza „departe": 48 blocuri (dist² > 2304) — pragul public al optimizatorului.
pub const FAR_DIST2: i32 = 2304;
/// Mobs departe: AI-ul (goal/target selectors) la fiecare al 4-lea tick.
pub const FAR_AI_INTERVAL: u64 = 4;
/// Path recompute departe: cel mult o dată la 60 tick-uri per mob.
pub const FAR_PATH_INTERVAL: u64 = 60;
/// Buget: cel mult 4 căi pornite per tick (valf anti-rush, public).
pub const PATH_BUDGET_PER_TICK: usize = 4;

/// O trecere pe tot lotul de mobs. `out` primește per mob
/// `O_AI_NOW | O_PATH_NOW | O_URGENT`.
///
/// Regulile, în ordine:
/// 1. urgent (F_HURT | F_ATTACK): AI acum + path acum, peste buget.
/// 2. apă (F_WATER): AI acum (se înacă altfel), path doar din buget.
/// 3. departe (> 48 blocuri): AI eșalonat — mobul cu `id & 3 == tick & 3`
///    e cel care rulează în tick-ul ăsta (exact 1/4 din lot, rotație stabilă);
///    path cel mult la 60 tick-uri per mob, tot din buget.
/// 4. aproape: AI mereu; path doar din buget.
pub fn decide_all(
    dist2: &[i32],
    flags: &[u8],
    ids: &[i32],
    tick: u64,
    out: &mut [u8],
) -> i32 {
    let n = dist2.len();
    // EXACT lengths: a longer flags/out slice means the caller batched a
    // different mob count and the kernel would silently ignore data — that
    // is a caller bug we refuse, not tolerate.
    if flags.len() != n || ids.len() != n || out.len() != n {
        return ERR_LEN;
    }
    let mut budget = PATH_BUDGET_PER_TICK;
    for i in 0..n {
        let f = flags[i];
        let mut o: u8 = 0;
        let urgent = f & (F_HURT | F_ATTACK) != 0;
        let wet = f & F_WATER != 0;
        let far = dist2[i] > FAR_DIST2;

        let ai_now = urgent || !far || wet || (ids[i] as u64 & 3) == (tick & 3);
        let path_want = urgent
            || (!far && f & F_GOAL != 0)
            || (far && tick % FAR_PATH_INTERVAL == ids[i] as u64 % FAR_PATH_INTERVAL);

        let path_now = if path_want && (urgent || budget > 0) {
            if !urgent {
                budget -= 1;
            }
            true
        } else {
            false
        };

        if ai_now {
            o |= O_AI_NOW;
        }
        if path_now {
            o |= O_PATH_NOW;
        }
        if urgent {
            o |= O_URGENT;
        }
        out[i] = o;
    }
    OK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn far_mobs_staggered_exact_quarter() {
        // 40 mobs departe, id-uri 0..40: în fiecare tick exact 1/4 rulează AI,
        // iar în 4 tick-uri fiecare a rulat EXACT o dată (rotație stabilă)
        let dist2 = [9999i32; 40];
        let flags = [0u8; 40];
        let ids: Vec<i32> = (0..40).collect();
        let mut ran = vec![0u32; 40];
        let mut out = vec![0u8; 40];
        for t in 0..4u64 {
            assert_eq!(decide_all(&dist2, &flags, &ids, t, &mut out), OK);
            for i in 0..40 {
                if out[i] & O_AI_NOW != 0 {
                    ran[i] += 1;
                }
            }
        }
        assert!(ran.iter().all(|&r| r == 1), "fiecare mob departe exact o dată în 4 tick-uri: {ran:?}");
        // în UN tick: exact 10 din 40
        assert_eq!(decide_all(&dist2, &flags, &ids, 0, &mut out), OK);
        assert_eq!(out.iter().filter(|&&o| o & O_AI_NOW != 0).count(), 10);
    }

    #[test]
    fn urgent_bypasses_everything() {
        // rănit sau cu țintă: AI + path chiar departe, chiar după buget gol
        let dist2 = [99999i32; 3];
        let flags = [F_HURT | F_ATTACK, F_ATTACK, F_HURT];
        let ids = [1, 2, 3];
        let mut out = vec![0u8; 3];
        assert_eq!(decide_all(&dist2, &flags, &ids, 0, &mut out), OK);
        for o in out.iter() {
            assert_eq!(o & (O_AI_NOW | O_PATH_NOW | O_URGENT), O_AI_NOW | O_PATH_NOW | O_URGENT);
        }
    }

    #[test]
    fn water_mobs_never_throttled_but_consume_budget() {
        // în apă departe: AI mereu; path doar dacă bugetul permite
        let dist2 = [9999i32; 2];
        let flags = [F_WATER, F_WATER];
        let ids = [0, 1];
        let mut out = vec![0u8; 2];
        assert_eq!(decide_all(&dist2, &flags, &ids, 1, &mut out), OK);
        assert!(out[0] & O_AI_NOW != 0, "apă = AI mereu");
    }

    #[test]
    fn path_budget_capped_at_four_per_tick() {
        // 10 mobs APROAPE cu goal activ: exact 4 primesc path; ai_now la toți
        let dist2 = [100i32; 10];
        let flags = [F_GOAL; 10];
        let ids: Vec<i32> = (0..10).collect();
        let mut out = vec![0u8; 10];
        assert_eq!(decide_all(&dist2, &flags, &ids, 0, &mut out), OK);
        assert_eq!(out.iter().filter(|&&o| o & O_PATH_NOW != 0).count(), PATH_BUDGET_PER_TICK);
        assert_eq!(out.iter().filter(|&&o| o & O_AI_NOW != 0).count(), 10, "aproape = AI toți");
    }

    #[test]
    fn far_path_at_most_every_60_ticks_staggered() {
        // mobul 5 departe: la tick 5 prinde path, la 64 nu (5+60=65), la 65 da
        let dist2 = [9999i32];
        let flags = [F_GOAL];
        let ids = [5];
        let mut out = vec![0u8; 1];
        assert_eq!(decide_all(&dist2, &flags, &ids, 5, &mut out), OK);
        assert!(out[0] & O_PATH_NOW != 0, "tick 5 = fereastra lui");
        assert_eq!(decide_all(&dist2, &flags, &ids, 64, &mut out), OK);
        assert!(out[0] & O_PATH_NOW == 0, "prea devreme (65 e fereastra următoare)");
        assert_eq!(decide_all(&dist2, &flags, &ids, 65, &mut out), OK);
        assert!(out[0] & O_PATH_NOW != 0);
    }

    #[test]
    fn len_mismatch_refused() {
        let mut out = [0u8; 2];
        assert_eq!(decide_all(&[100], &[F_GOAL, F_GOAL], &[0], 0, &mut out), ERR_LEN);
        assert_eq!(decide_all(&[100, 200], &[F_GOAL], &[0, 1], 0, &mut out), ERR_LEN);
        assert_eq!(decide_all(&[100, 200], &[F_GOAL, F_GOAL], &[0, 1], 0, &mut [0u8; 1]), ERR_LEN);
    }
}

/// JNI surface — BUG-FIX loop 161: file existed since rs-171 but was never
/// declared, so the .so never exported the symbol (dead code). Now compiled.
pub mod jni;
