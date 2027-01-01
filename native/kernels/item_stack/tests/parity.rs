//! aur de referinta: regulile scrise in SQL de teste, nu banuite din memorie.
use oxihybrid_item_stack::*;

struct Pen {
    x: Vec<f64>, y: Vec<f64>, z: Vec<f64>, w: Vec<f64>, h: Vec<f64>, item: Vec<i32>, tag: Vec<i64>,
    age: Vec<i32>, alive: Vec<u8>, max_stack: Vec<i32>, count: Vec<i32>, merged: Vec<i32>,
}

fn pen(counts: &[i32], items: &[i32], xs: &[f64], ages: &[i32]) -> Pen {
    let n = counts.len();
    Pen { x: xs.to_vec(), y: vec![0.5; n], z: vec![0.5; n], w: vec![0.25; n], h: vec![0.25; n],
          item: items.to_vec(), tag: vec![0; n], age: ages.to_vec(), alive: vec![1; n],
          max_stack: vec![64; n], count: counts.to_vec(), merged: vec![-1; n] }
}

fn go(p: &mut Pen, mode: u8) -> Vec<Merge> {
    let mut it = Items { x: &p.x, y: &p.y, z: &p.z, w: &p.w, h: &p.h, item: &p.item, tag: &p.tag,
                         age: &p.age, alive: &p.alive, max_stack: &p.max_stack,
                         count: &mut p.count, merged_into: &mut p.merged };
    Planner::default().run(&mut it, mode).to_vec()
}

#[test]
fn aceiasi_item_se_contopeste_si_goleste_sursa() {
    let mut p = pen(&[1, 1], &[260, 260], &[0.4, 0.6], &[10, 10]);
    let m = go(&mut p, MODE_VANILLA);
    assert_eq!(m.len(), 1);
    assert_eq!((m[0].delta, p.count[0], p.count[1], p.merged[1]), (1, 2, 0, 0));
}

#[test]
fn alt_id_sau_distanta_mare_nu_merge() {
    assert_eq!(go(&mut pen(&[1, 1], &[260, 261], &[0.4, 0.6], &[10, 10]), MODE_VANILLA).len(), 0);
    assert_eq!(go(&mut pen(&[1, 1], &[260, 260], &[0.0, 9.0], &[10, 10]), MODE_VANILLA).len(), 0);
}

#[test]
fn regula_de_varsta_pune_fuziunea_in_cel_batran() {
    // vanilla: regulul oprise pe cel NOU sa inghita pe cel batran, nu fuziunea in sine;
    // batranul il absoarbe pe cel nou cand ii vine randul, deci planul are DIRECTIE.
    let m = go(&mut pen(&[1, 1], &[260, 260], &[0.4, 0.6], &[0, 100]), MODE_VANILLA);
    assert_eq!(m.len(), 1);
    assert_eq!(m[0].to, 1);
    let n = go(&mut pen(&[1, 1], &[260, 260], &[0.4, 0.6], &[100, 0]), MODE_VANILLA);
    assert_eq!(n.len(), 1);
    assert_eq!(n[0].to, 0);
}

#[test]
fn alt_hash_de_nbt_resta_separat() {
    let mut p = pen(&[1, 1], &[260, 260], &[0.4, 0.6], &[10, 10]);
    p.tag[1] = 7;
    assert_eq!(go(&mut p, MODE_VANILLA).len(), 0);
}

#[test]
fn cap_mode_umple_pan_la_limita_fara_a_inmulti_dincolo() {
    let mut p = pen(&[40, 40, 40], &[260, 260, 260], &[0.4, 0.5, 0.6], &[10, 10, 10]);
    let m = go(&mut p, MODE_CAP);
    let total: i32 = m.iter().map(|x| x.delta).sum();
    assert_eq!(p.count.iter().sum::<i32>(), 120);
    assert!(total > 0 && p.count.iter().all(|&c| c <= 64));
}

#[test]
fn zece_mii_de_obiecte_conserva_totalul_si_nu_depasesc_stiva() {
    let n = 10_000usize;
    let mut p = Pen { x: (0..n).map(|i| (i % 64) as f64 * 0.25).collect(),
                      y: vec![0.5; n], z: vec![0.5; n], w: vec![0.25; n], h: vec![0.25; n],
                      item: vec![260; n], tag: vec![0; n], age: vec![20; n], alive: vec![1; n],
                      max_stack: vec![64; n], count: vec![8; n], merged: vec![-1; n] };
    let total_inainte: i32 = p.count.iter().sum();
    let m = go(&mut p, MODE_VANILLA);
    assert_eq!(p.count.iter().sum::<i32>(), total_inainte);
    assert!(p.count.iter().all(|&c| c <= 64));
    assert!(m.len() > 0 && m.len() <= n);
    assert_eq!(p.merged.iter().filter(|&&v| v >= 0).count(), p.count.iter().filter(|&&c| c == 0).count());
}
/// LCG determinist: testul ramane rosu sau verde la fel in fiecare rulare.
struct Rng(u64);

impl Rng {
    fn next(&mut self, m: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) % m
    }
}

#[test]
fn grila_canta_cu_oracle_pe_intrari_aleatorii() {
    let mut rng = Rng(0x5eed_1234_beef);
    for runda in 0..12u64 {
        let n = 12 + rng.next(24) as usize;
        let x: Vec<f64> = (0..n).map(|_| rng.next(64) as f64 * 0.5).collect();
        let y: Vec<f64> = (0..n).map(|_| rng.next(4) as f64).collect();
        let z: Vec<f64> = (0..n).map(|_| rng.next(64) as f64 * 0.5).collect();
        let item: Vec<i32> = (0..n).map(|_| 258 + rng.next(4) as i32).collect();
        let tag: Vec<i64> = (0..n).map(|_| rng.next(3) as i64).collect();
        let age: Vec<i32> = (0..n).map(|_| rng.next(200) as i32).collect();
        let count: Vec<i32> = (0..n).map(|_| 1 + rng.next(30) as i32).collect();
        let w = vec![0.25; n];
        let h = vec![0.25; n];
        let mx = vec![64; n];
        let al = vec![1u8; n];
        let total_inainte: i32 = count.iter().sum();

        let mut c_grid = count.clone();
        let mut mg_grid = vec![-1i32; n];
        let mut p = Pen { x: x.clone(), y: y.clone(), z: z.clone(), w: w.clone(), h: h.clone(),
                          item: item.clone(), tag: tag.clone(), age: age.clone(), alive: al.clone(),
                          max_stack: mx.clone(), count: c_grid, merged: mg_grid };
        let plan_grid = go(&mut p, MODE_VANILLA);

        let mut c_or = count.clone();
        let mut mg_or = vec![-1i32; n];
        let mut it = Items { x: &x, y: &y, z: &z, w: &w, h: &h, item: &item, tag: &tag, age: &age,
                             alive: &al, max_stack: &mx, count: &mut c_or, merged_into: &mut mg_or };
        let mut oracle = Vec::new();
        bruteforce(&mut it, MODE_VANILLA, &mut oracle);

        assert_eq!(p.count.iter().sum::<i32>(), total_inainte, "conservare runda {}", runda);
        assert_eq!(c_or.iter().sum::<i32>(), total_inainte, "conservare oracle runda {}", runda);
        // MODE_VANILLA: amandoi iau PRIMUL candidat care incapa, dar ordinea
        // candidatilor difera (grila pe celule, oracle pe index global), deci
        // volumul nu e comparabil; ceea ce e comparabil e LEGALITATEA si faptul
        // ca grila nu rateaza un vecin pe care oracle-ul il vede.
        for m in &plan_grid {
            assert_ne!(m.to, m.from, "self-merge runda {}", runda);
            assert_eq!(item[m.to as usize], item[m.from as usize], "id diferit runda {}", runda);
            assert_eq!(tag[m.to as usize], tag[m.from as usize], "NBT diferit runda {}", runda);
            assert!((x[m.to as usize] - x[m.from as usize]).abs() <= 1.0 + 1e-9, "prea departe runda {}", runda);
            assert!((z[m.to as usize] - z[m.from as usize]).abs() <= 1.0 + 1e-9, "prea departe runda {}", runda);
        }
        assert_eq!(plan_grid.is_empty(), oracle.is_empty(), "grila rateaza un vecin, runda {}", runda);
        // MODE_CAP umple fiecare tinta pana la limita, deci ordinea candidatului
        // nu mai schimba totalul: aici volumul SE compara batat-cu-bat.
        let mut cg = count.clone();
        let mut mg = vec![-1i32; n];
        let mut pc = Pen { x: x.clone(), y: y.clone(), z: z.clone(), w: w.clone(), h: h.clone(),
                           item: item.clone(), tag: tag.clone(), age: age.clone(), alive: al.clone(),
                           max_stack: mx.clone(), count: cg.clone(), merged: mg.clone() };
        let plan_cap = go(&mut pc, MODE_CAP);
        let mut co = count.clone();
        let mut mo = vec![-1i32; n];
        let mut it2 = Items { x: &x, y: &y, z: &z, w: &w, h: &h, item: &item, tag: &tag, age: &age,
                              alive: &al, max_stack: &mx, count: &mut co, merged_into: &mut mo };
        let mut oracle_cap = Vec::new();
        bruteforce(&mut it2, MODE_CAP, &mut oracle_cap);
        assert_eq!(plan_cap.iter().map(|m| m.delta).sum::<i32>(),
                   oracle_cap.iter().map(|m| m.delta).sum::<i32>(),
                   "cap-mode: volum diferit fata de oracle, runda {}", runda);
        assert_eq!(pc.count.iter().sum::<i32>(), total_inainte, "conservare cap runda {}", runda);
    }
}
