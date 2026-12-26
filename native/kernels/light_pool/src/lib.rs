//! Lumina intr-o sectiune de 16x16x16, in Rust, pe doua cai care trebuie sa
//! dea acelasi rezultat:
//!
//! 1. [`LightGrid::spread_serial`] -- propagare cu bucketuri pe nivel (algoritmul
//!    din spatele Raylight, rescris de la zero aici), cu toata memoria de lucru
//!    ascunsa in structura: dupa incalzire, un tick nu aloca nimic.
//! 2. [`spread_parallel`] -- aceeasi propagare, dar sectiunile sunt impartite pe
//!    nucleele boxului. O sectiune nu depinde de alta, deci rezultatul e identic
//!    bit cu bit cu calea seriala, nu "aproximativ la fel".
//!
//! [`bruteforce`] este oracle-ul: relaxare simpla pana la punct fix, fara
//! bucketuri si fara threaduri. Testele de parity compara cele trei cai si
//! aprind build-ul daca grila fast-path grebeste macar intr-o celula.
//!
//! Limitare anuntata din start: propagarea de aici opreste la granita sectiunii.
//! Lumina intre sectiuni ramane in Java pana cand contractul JNI duce si
//! frontierele; altfel as masura un castig pe jumatate din problema.

use std::sync::atomic::{AtomicU8, Ordering};

/// latura unei sectiuni
pub const SECTION: usize = 16;
/// celule intr-o sectiune
pub const CELLS: usize = SECTION * SECTION * SECTION;
/// cel mai mare nivel de lumina din Minecraft
pub const MAX_LIGHT: u8 = 15;

#[inline]
pub fn index(x: usize, y: usize, z: usize) -> usize {
    (y * SECTION + z) * SECTION + x
}

#[inline]
fn coord(i: usize) -> (usize, usize, usize) {
    let x = i % SECTION;
    let rest = i / SECTION;
    (x, rest / SECTION, rest % SECTION)
}

/// cei 6 vecini direcati ale unei celule, cu usize::MAX pentru locurile libere
pub fn neighbours(i: usize) -> [usize; 6] {
    let (x, y, z) = coord(i);
    let mut out = [usize::MAX; 6];
    let mut n = 0;
    if x > 0 { out[n] = index(x - 1, y, z); n += 1; }
    if x + 1 < SECTION { out[n] = index(x + 1, y, z); n += 1; }
    if y > 0 { out[n] = index(x, y - 1, z); n += 1; }
    if y + 1 < SECTION { out[n] = index(x, y + 1, z); n += 1; }
    if z > 0 { out[n] = index(x, y, z - 1); n += 1; }
    if z + 1 < SECTION { out[n] = index(x, y, z + 1); n += 1; }
    out
}

/// O sectiune: niveluri de lumina, masca de opacitate si bucketurile de lucru.
pub struct LightGrid {
    level: Vec<AtomicU8>,
    opaque: Vec<bool>,
    buckets: Vec<Vec<u16>>,
    purtate: Vec<u64>,
    max_level: u8,
}

impl Default for LightGrid {
    fn default() -> Self {
        Self::new()
    }
}

impl LightGrid {
    pub fn new() -> Self {
        LightGrid {
            level: (0..CELLS).map(|_| AtomicU8::new(0)).collect(),
            opaque: vec![false; CELLS],
            buckets: vec![Vec::new(); MAX_LIGHT as usize + 1],
            purtate: vec![0; (CELLS + 63) / 64],
            max_level: 0,
        }
    }

    pub fn set_opaque(&mut self, i: usize) {
        if i < CELLS {
            self.opaque[i] = true;
            self.level[i].store(0, Ordering::Relaxed);
        }
    }

    pub fn level(&self, i: usize) -> u8 {
        if i < CELLS { self.level[i].load(Ordering::Relaxed) } else { 0 }
    }

    /// suma nivelurilor: ca sa pot compara doua grile fara sa tipar 4096 numere
    pub fn sum(&self) -> u64 {
        (0..CELLS).map(|i| u64::from(self.level(i))).sum()
    }

    pub fn pending(&self) -> usize {
        self.buckets.iter().map(Vec::len).sum()
    }

    /// pune o sursa de lumina. false = nu se intampla nimic (afara, nivel zero,
    /// celula opaca, sau deja la fel de luminoasa ori mai luminoasa)
    pub fn add_light(&mut self, x: usize, y: usize, z: usize, light: u8) -> bool {
        if x >= SECTION || y >= SECTION || z >= SECTION || light == 0 {
            return false;
        }
        let i = index(x, y, z);
        if self.opaque[i] || self.level[i].load(Ordering::Relaxed) >= light {
            return false;
        }
        self.level[i].store(light, Ordering::Relaxed);
        self.push(i, light);
        if light > self.max_level {
            self.max_level = light;
        }
        true
    }

    fn push(&mut self, i: usize, level: u8) {
        let cuvant = i / 64;
        let bit = 1u64 << (i % 64);
        if self.purtate[cuvant] & bit != 0 {
            return;
        }
        self.purtate[cuvant] |= bit;
        self.buckets[usize::from(level)].push(i as u16);
    }

    fn goala(&mut self, level: usize) -> Vec<u16> {
        let mut out = Vec::new();
        std::mem::swap(&mut out, &mut self.buckets[level]);
        for i in &out {
            let i = usize::from(*i);
            self.purtate[i / 64] &= !(1u64 << (i % 64));
        }
        out
    }

    /// un singur pas: tot ce e la `level` imprastie `level - 1`
    fn pas(&mut self, level: usize) {
        if level == 0 {
            return;
        }
        let dar = self.goala(level);
        let out = level as u8 - 1;
        if out == 0 {
            return;
        }
        for i in dar {
            let i = usize::from(i);
            for nb in neighbours(i) {
                if nb == usize::MAX || self.opaque[nb] {
                    continue;
                }
                if self.level[nb].load(Ordering::Relaxed) < out {
                    self.level[nb].store(out, Ordering::Relaxed);
                    self.push(nb, out);
                }
            }
        }
    }

    /// Propagare completa. Intoarce cate celule au fost trimise mai departe.
    /// Dupa primul apel, `buckets` au capacitate si nu se mai aloaca: calea
    /// steady este zero alocari (masurat in examples/light_bench.rs).
    pub fn spread_serial(&mut self) -> usize {
        let mut munci = 0usize;
        while self.max_level > 0 {
            let level = usize::from(self.max_level);
            if self.buckets[level].is_empty() {
                self.max_level -= 1;
                continue;
            }
            munci += self.buckets[level].len();
            self.pas(level);
        }
        munci
    }
}

/// Oracle: aceeasi lume, calculata altfel. Relaxare pana nu mai schimba nimic.
pub fn bruteforce(level: &mut [u8], opaque: &[bool]) {
    if level.len() != CELLS || opaque.len() != CELLS {
        return;
    }
    loop {
        let mut schimbat = false;
        for i in 0..CELLS {
            let l = level[i];
            if l <= 1 {
                continue;
            }
            for nb in neighbours(i) {
                if nb == usize::MAX || opaque[nb] {
                    continue;
                }
                if level[nb] < l - 1 {
                    level[nb] = l - 1;
                    schimbat = true;
                }
            }
        }
        if !schimbat {
            return;
        }
    }
}

/// Imparte sectiunile pe nuclee. O sectiune nu atinge alta, deci aceasta cale
/// intoarce exact aceleasi grile ca [`LightGrid::spread_serial`] -- parity-ul
/// din tests/parity.rs nu e o speranta, e un assert.
pub fn spread_parallel(grids: &mut [LightGrid], muncitori: usize) -> usize {
    if grids.is_empty() {
        return 0;
    }
    let n = muncitori.clamp(1, grids.len());
    if n == 1 {
        return grids.iter_mut().map(LightGrid::spread_serial).sum();
    }
    let per = (grids.len() + n - 1) / n;
    let mut total = 0usize;
    std::thread::scope(|s| {
        let mut manere = Vec::with_capacity(n);
        for chunk in grids.chunks_mut(per) {
            manere.push(s.spawn(move || {
                let mut acum = 0usize;
                for g in chunk {
                    acum += g.spread_serial();
                }
                acum
            }));
        }
        for m in manere {
            if let Ok(v) = m.join() {
                total += v;
            }
        }
    });
    total
}

/// Numara cat de multa lume a atins o sursa: util ca sa stiu ca propagarea
/// s-a oprit unde trebuie, nu unde mi-a convenit mie.
pub fn reached(grid: &LightGrid) -> usize {
    (0..CELLS).filter(|i| grid.level(*i) > 0).count()
}
