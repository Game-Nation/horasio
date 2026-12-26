use oxihybrid_gc_arena::{Arena, Slots, DEFAULT_WORDS, NIL};

#[test]
fn arena_da_si ia la loc_fara_a_aloca() {
    let mut a = Arena::with_capacity(64);
    let before = a.capacity();
    let h1 = a.alloc(8);
    let h2 = a.alloc(16);
    assert_ne!(h1, NIL);
    assert_ne!(h2, NIL);
    assert_eq!(a.used(), 24);
    a.slice_mut(h2, 16)[3] = 99;
    assert_eq!(a.slice(h2, 16)[3], 99);
    a.reset();
    assert_eq!(a.used(), 0);
    assert_eq!(a.capacity(), before);
    assert_eq!(a.peak(), 24);
    assert_eq!(a.cycles(), 1);
}

#[test]
fn cand_nu_mai_e_loc_nu_se_aloca_nimic() {
    let mut a = Arena::with_capacity(16);
    assert_eq!(a.alloc(16), 0);
    assert_eq!(a.alloc(1), NIL);
    assert_eq!(a.alloc(0), NIL);
    assert_eq!(a.capacity(), 16);
}

#[test]
fn citirea_in_afara_limitelor_este_cand_este_in_afara_limitelor() {
    let a = Arena::with_capacity(8);
    assert!(a.slice(6, 8).is_empty());
    assert!(a.slice(0, 0).is_empty());
}

#[test]
fn sloturile_refuza_handle_versi() {
    let mut s = Slots::with_capacity(4);
    let h = s.insert(7);
    assert_eq!(s.get(h), Some(7));
    assert!(s.remove(h));
    assert_eq!(s.get(h), None);
    let h2 = s.insert(11);
    // acelasi index, alta generatie: handle-ul vechi trebuie sa pice
    assert_ne!(h, h2);
    assert_eq!(s.get(h), None);
    assert_eq!(s.get(h2), Some(11));
}

#[test]
fn sloturi_pline_intoate_nicfara_nu_apanicheaza() {
    let mut s = Slots::with_capacity(2);
    let a = s.insert(1);
    let b = s.insert(2);
    assert_ne!(a, NIL as u64);
    assert_ne!(b, NIL as u64);
    assert_eq!(s.live(), 2);
    assert_eq!(s.insert(3), NIL as u64);
    assert!(s.remove(b));
    assert_ne!(s.insert(4), NIL as u64);
}

#[test]
fn zece_mii_de_tick_uri_aceeasi_memorie() {
    let mut a = Arena::with_capacity(DEFAULT_WORDS);
    let cap_inainte = a.capacity();
    for _ in 0..10_000 {
        let at = a.alloc(32);
        if at == NIL {
            a.reset();
            continue;
        }
        a.slice_mut(at, 32)[0] = at as u64;
        a.reset();
    }
    assert_eq!(a.capacity(), cap_inainte, "arena a crescut in afara primului set");
    assert!(a.cycles() >= 10_000);
    assert!(a.peak() <= DEFAULT_WORDS);
}
