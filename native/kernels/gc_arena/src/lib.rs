//! gc_arena: memorie care nu ajunge niciodata in heap-ul JVM-ului.
//!
//! Teza: GC-ul dispare cand nu mai producem gunoi. Un tick aloca, foloseaza si
//! arunca mii de array-uri (entitati, sectiuni, pachete). Aici aceeasi memorie
//! traieste intr-un singur bloc, inlocuita prin `reset()` (bump=0), cu handles
//! cu generatii ca sa nu citim niciodatadate dezbatuta intr-un slot reciclat.
//!
//! Contract: dupa primele cateva tick-uri, `alloc`, `reset`, `insert`, `remove`
//! si `get` nu mai cer allocator nimic.
#![allow(clippy::needless_range_loop)]

/// cat cuvant de 8 octeti incap in arena
pub const DEFAULT_WORDS: usize = 1 << 16;
/// handle invalid, returnat in loc de panic
pub const NIL: u32 = u32::MAX;

/// Arena cu bump pointer: `alloc` = o adunare, `reset` = o scriere.
#[derive(Debug)]
pub struct Arena {
    words: Vec<u64>,
    bump: usize,
    peak: usize,
    cycles: u64,
}

impl Arena {
    /// Blocul se aloca o singura data, aici; calea steady nu mai aloceaza.
    pub fn with_capacity(cap: usize) -> Self {
        let n = if cap == 0 { DEFAULT_WORDS } else { cap };
        Arena { words: vec![0u64; n], bump: 0, peak: 0, cycles: 0 }
    }

    /// Intoate offset-ul in cuvinte, sau NIL daca nu mai e loc.
    pub fn alloc(&mut self, nwords: usize) -> u32 {
        if nwords == 0 {
            return NIL;
        }
        let next = self.bump + nwords;
        if next > self.words.len() {
            return NIL;
        }
        let at = self.bump as u32;
        self.bump = next;
        if next > self.peak {
            self.peak = next;
        }
        at
    }

    /// Citire fara legare de frontiera: cititorul e codul nostru, nu JVM-ul.
    pub fn words(&self) -> &[u64] {
        &self.words
    }

    pub fn slice(&self, at: u32, n: usize) -> &[u64] {
        let a = at as usize;
        if n == 0 || a + n > self.words.len() {
            return &[];
        }
        &self.words[a..a + n]
    }

    pub fn slice_mut(&mut self, at: u32, n: usize) -> &mut [u64] {
        let a = at as usize;
        if n == 0 || a + n > self.words.len() {
            return &mut [];
        }
        &mut self.words[a..a + n]
    }

    /// Inceput de tick: nu eliberam nimic, doar intoatem degetul aratator.
    pub fn reset(&mut self) {
        self.bump = 0;
        self.cycles += 1;
    }

    pub fn used(&self) -> usize {
        self.bump
    }

    pub fn capacity(&self) -> usize {
        self.words.len()
    }

    /// Cate cuvinte a cerut cel mai ocupat tick de la pornire.
    pub fn peak(&self) -> usize {
        self.peak
    }

    pub fn cycles(&self) -> u64 {
        self.cycles
    }

    /// Cate octeti din JVM am scutit: peak * 8, inmultit cu tick-urile de la
    /// 20 TPS intr-o ora. Numaratorie, nu promisiune de performanta.
    pub fn bytes_recycled_per_hour(&self, tps: u32) -> u64 {
        (self.peak as u64) * 8 * (tps as u64) * 3600
    }
}

impl Default for Arena {
    fn default() -> Self {
        Self::with_capacity(DEFAULT_WORDS)
    }
}

/// Sloturi cu generatie: handle-ul vechi nu vede niciodata datele unui slot nou.
#[derive(Debug)]
pub struct Slots {
    data: Vec<u64>,
    gen: Vec<u32>,
    used: Vec<bool>,
    live: usize,
    cursor: usize,
}

impl Slots {
    pub fn with_capacity(cap: usize) -> Self {
        let n = if cap == 0 { DEFAULT_WORDS } else { cap };
        Slots { data: vec![0u64; n], gen: vec![0u32; n], used: vec![false; n], live: 0, cursor: 0 }
    }

    /// handle = (index, generatie). Intoate NIL cand e plin, fara a aloce.
    pub fn insert(&mut self, value: u64) -> u64 {
        let n = self.data.len();
        let mut tries = 0usize;
        while tries < n {
            let i = self.cursor;
            self.cursor = if i + 1 >= n { 0 } else { i + 1 };
            tries += 1;
            if !self.used[i] {
                self.data[i] = value;
                self.used[i] = true;
                self.gen[i] = self.gen[i].wrapping_add(1);
                self.live += 1;
                return ((i as u64) << 32) | self.gen[i] as u64;
            }
        }
        NIL as u64
    }

    pub fn get(&self, handle: u64) -> Option<u64> {
        let i = (handle >> 32) as usize;
        let g = handle as u32;
        if i >= self.data.len() || !self.used[i] || self.gen[i] != g {
            return None;
        }
        Some(self.data[i])
    }

    pub fn remove(&mut self, handle: u64) -> bool {
        let i = (handle >> 32) as usize;
        let g = handle as u32;
        if i >= self.data.len() || !self.used[i] || self.gen[i] != g {
            return false;
        }
        self.used[i] = false;
        self.live -= 1;
        true
    }

    pub fn live(&self) -> usize {
        self.live
    }

    pub fn capacity(&self) -> usize {
        self.data.len()
    }
}

impl Default for Slots {
    fn default() -> Self {
        Self::with_capacity(DEFAULT_WORDS)
    }
}
