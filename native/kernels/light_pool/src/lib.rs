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

/// cei 6 vecini direcati ai unei celule, cu usize::MAX unde nu mai e bloc
pub fn neighbours(i: usize) -> [usize; 6] {
    let (x, y, z) = coord(i);
    [
        if x > 0 { index(x - 1, y, z) } else { usize::MAX },
        if x + 1 < SECTION { index(x + 1, y, z) } else { usize::MAX },
        if y > 0 { index(x, y - 1, z) } else { usize::MAX },
        if y + 1 < SECTION { index(x, y + 1, z) } else { usize::MAX },
        if z > 0 { index(x, y, z - 1) } else { usize::MAX },
        if z + 1 < SECTION { index(x, y, z + 1) } else { usize::MAX },
    ]
}

/// O sectiune: niveluri de lumina, masca de opacitate si bucketurile de lucru.
pub struct LightGrid {
    /// Nivelurile sunt `u8` simpli, nu atomici: o grila apartine unui singur
    /// thread deodata (de aceea si paralelismul corect e o grila per thread de
    /// Java, nu o grila impartita). Atomicele costau 20% din timp si nu
    /// cadeau pe nimic.
    level: Vec<u8>,
    opaque: Vec<bool>,
    buckets: Vec<Vec<u16>>,
    /// cat de sus a fost bagata ultima oara celula intr-un bucket; citeasca
    /// corectitudinea: o sursa mai puternica trebuie sa apuce sa urce
    queued: Vec<u8>,
    /// bufferul de lucru al lui `pas` -- isi pastreaza capacitatea, de aceea
    /// propagarea de echilibru nu aloaca deloc
    spare: Vec<u16>,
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
            level: vec![0u8; CELLS],
            opaque: vec![false; CELLS],
            buckets: vec![Vec::new(); MAX_LIGHT as usize + 1],
            queued: vec![0; CELLS],
            spare: Vec::new(),
            max_level: 0,
        }
    }

    pub fn set_opaque(&mut self, i: usize) {
        if i < CELLS {
            self.opaque[i] = true;
            self.level[i] = 0;
        }
    }

    pub fn level(&self, i: usize) -> u8 {
        if i < CELLS { self.level[i] } else { 0 }
    }

    /// suma nivelurilor: ca sa pot compara doua grile fara sa tipar 4096 numere
    pub fn sum(&self) -> u64 {
        (0..CELLS).map(|i| u64::from(self.level(i))).sum()
    }

    /// golim grila pastrand tot ce a alocat (capacitati, vectori, totul).
    /// Asta e diferenta fata de "construim o sectiune noua la fiecare tick".
    pub fn reset(&mut self) {
        for i in 0..CELLS {
            self.level[i] = 0;
        }
        for q in &mut self.queued {
            *q = 0;
        }
        for b in &mut self.buckets {
            b.clear();
        }
        self.spare.clear();
        self.max_level = 0;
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
        if self.opaque[i] || self.level[i] >= light {
            return false;
        }
        self.level[i] = light;
        self.push(i, light);
        if light > self.max_level {
            self.max_level = light;
        }
        true
    }

    fn push(&mut self, i: usize, level: u8) {
        // Aici a fost bugul pe care oracle-ul l-a prins: un bitset pe celula
        // oprea sursa noua, mai puternica, sa urce in bucketul ei, iar lumina
        // raminea blocata la nivelul vechi.
        if self.queued[i] >= level {
            return;
        }
        self.queued[i] = level;
        self.buckets[usize::from(level)].push(i as u16);
    }

    /// un singur pas: tot ce e la `level` imprastie `level - 1`
    fn pas(&mut self, level: usize) {
        if level == 0 {
            return;
        }
        // swap, nu take: `spare` isi tine capacitatea, `buckets[level]` ia
        // capacitatea lui `spare` -- dupa incalzire niciunul mai aloaca
        self.spare.clear();
        std::mem::swap(&mut self.spare, &mut self.buckets[level]);
        let out = level as u8 - 1;
        let mut k = 0usize;
        while k < self.spare.len() {
            let i = usize::from(self.spare[k]);
            k += 1;
            if out == 0 {
                continue;
            }
            for nb in neighbours(i) {
                if nb == usize::MAX || self.opaque[nb] {
                    continue;
                }
                if self.level[nb] < out {
                    self.level[nb] = out;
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
    let per = grids.len().div_ceil(n);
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
