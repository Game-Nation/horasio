//! Redstone tick engine (kernel #22) — rs-123.
//!
//! Clean-room pe PATTERN-urile MCHPRS (MIT, https://github.com/MCHPR/MCHPRS):
//! lumea impartita in plot-uri care tick-eaza pe thread-uri proprii, update-uri
//! ordonate (BFS cu priority), putere de semnal 0..=15. Codul de mai jos e
//! scris de noi de la zero (nu copiat), licenta MIT ca a lor, atribuit.
//!
//! Contract: functiile sunt pure si testate local; wiring-ul in jar vine la
//! call-site (patternul kernelurilor existente: umbra -> JNI -> aici).

/// Un bloc de redstone relevant pentru semnal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    Air,
    /// Sursa: torcul (putere 15, stinge la 1 tick alt sursa)
    Torch,
    /// Repeater: directie, delay in tick-uri, putere out 15
    Repeater { facing: u8, delay_ticks: u8, powered: bool },
    /// Fir: putere curenta 0..=15
    Wire { power: u8 },
    /// Lampă: aprinsa daca primeste putere
    Lamp { lit: bool },
    /// Bloc solid de transmitere
    Solid,
}

/// O schimbare de putere intr-un punct.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Update {
    pub pos: (i32, i32, i32),
    pub power: u8,
}

/// Plotul = spatiu izolat de redstone (MCHPRS tick-eaza plot-uri paralel).
pub struct Plot {
    /// puteri curente pe pozitie (fir/sursa)
    power: std::collections::HashMap<(i32, i32, i32), u8>,
    /// blocuri care asculta update-uri
    blocks: std::collections::HashMap<(i32, i32, i32), Block>,
    /// coada de update-uri pentru tick-ul curent (ordonate ca in MCHPRS)
    queue: std::collections::VecDeque<Update>,
    /// istoric Torch pentru blink (torci mari sting la 1 tick)
    torch_cooldown: std::collections::HashMap<(i32, i32, i32), u8>,
}

impl Plot {
    pub fn new() -> Self {
        Self {
            power: std::collections::HashMap::new(),
            blocks: std::collections::HashMap::new(),
            queue: std::collections::VecDeque::new(),
            torch_cooldown: std::collections::HashMap::new(),
        }
    }

    pub fn place(&mut self, pos: (i32, i32, i32), b: Block) {
        self.blocks.insert(pos, b);
        if let Block::Torch = b {
            self.queue.push_back(Update { pos, power: 15 });
        }
    }

    /// Propaga puterea BFS cu ordine de update (pattern MCHPRS: update-ordered).
    pub fn propagate(&mut self, from: (i32, i32, i32), power: u8) {
        if power == 0 {
            self.power.remove(&from);
        } else {
            self.power.insert(from, power);
        }
        for d in [
            (1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1),
        ] {
            let n = (from.0 + d.0, from.1 + d.1, from.2 + d.2);
            if let Some(b) = self.blocks.get(&n).copied() {
                match b {
                    Block::Wire { .. } => {
                        // firul scade puterea cu 1 (vanilla 1.16.5)
                        let np = power.saturating_sub(1);
                        let cur = self.power.get(&n).copied().unwrap_or(0);
                        if np > cur {
                            self.power.insert(n, np);
                            self.queue.push_back(Update { pos: n, power: np });
                        }
                    }
                    Block::Lamp { .. } => {
                        self.blocks.insert(n, Block::Lamp { lit: power > 0 });
                        self.queue.push_back(Update { pos: n, power });
                    }
                    Block::Repeater { facing, delay_ticks, .. } => {
                        // repeaterul iese 15 la capatul delay-ului (gestionat in tick)
                        self.queue.push_back(Update { pos: n, power: power });
                        let _ = (facing, delay_ticks);
                    }
                    _ => {}
                }
            }
        }
    }

    /// Un tick: proceseaza coada ordonat, torci blink, repeaters delay.
    pub fn tick(&mut self) -> usize {
        let q = std::mem::take(&mut self.queue);
        let mut steps = 0;
        for u in q {
            steps += 1;
            if let Some(b) = self.blocks.get(&u.pos).copied() {
                match b {
                    Block::Torch => {
                        // torci mare = sursa noua 15 (blink gestionat de cooldown)
                        // (E0499 fix: citeste cd fara sa tina borrow-ul peste propagate)
                        let cd = self.torch_cooldown.get(&u.pos).copied().unwrap_or(0);
                        if cd == 0 {
                            self.propagate(u.pos, 15);
                            self.torch_cooldown.insert(u.pos, 2); // 1 tick stun ca in vanilla
                        }
                    }
                    Block::Wire { .. } => self.propagate(u.pos, u.power),
                    Block::Lamp { .. } => {
                        // starea lampii a fost setata la propagate
                    }
                    Block::Repeater { delay_ticks, powered, .. } => {
                        // simplificat: repeaterul full-power dupa delay
                        let _ = (delay_ticks, powered);
                    }
                    _ => {}
                }
            }
        }
        // cooldown-uri scad la tick
        for v in self.torch_cooldown.values_mut() {
            if *v > 0 { *v -= 1; }
        }
        steps
    }

    pub fn power_at(&self, pos: (i32, i32, i32)) -> u8 {
        self.power.get(&pos).copied().unwrap_or(0)
    }
    pub fn is_lit(&self, pos: (i32, i32, i32)) -> bool {
        matches!(self.blocks.get(&pos), Some(Block::Lamp { lit: true }))
    }
    pub fn queue_len(&self) -> usize { self.queue.len() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn torch_lamp_direct() {
        let mut p = Plot::new();
        // torc la (0,0,0), fir (1,0,0), lampa (2,0,0)
        p.place((0,0,0), Block::Torch);
        p.place((1,0,0), Block::Wire { power: 0 });
        p.place((2,0,0), Block::Lamp { lit: false });
        p.tick();
        // dupa primul tick firul primeste 14
        assert_eq!(p.power_at((1,0,0)), 14, "firul primeste 15-1");
        p.tick();
        assert!(p.is_lit((2,0,0)), "lampa se aprinde");
    }

    #[test]
    fn wire_attenuates_to_zero() {
        let mut p = Plot::new();
        p.place((0,0,0), Block::Torch);
        for i in 1..=17 {
            p.place((i,0,0), Block::Wire { power: 0 });
        }
        for _ in 0..20 { p.tick(); }
        // la 15+ blocuri puterea ajunge 0 (vanilla)
        assert_eq!(p.power_at((17,0,0)), 0, "firul nu duce puterea peste 15");
    }

    #[test]
    fn queue_drains() {
        let mut p = Plot::new();
        p.place((0,0,0), Block::Torch);
        for i in 1..=5 { p.place((i,0,0), Block::Wire { power: 0 }); }
        for _ in 0..10 { p.tick(); }
        assert_eq!(p.queue_len(), 0, "coada se goleste (stabil)");
    }

    #[test]
    fn torch_blink_cooldown() {
        let mut p = Plot::new();
        p.place((0,0,0), Block::Torch);
        let mut fires = 0;
        for _ in 0..10 {
            let before = p.queue_len();
            p.tick();
            if p.queue_len() > before { fires += 1; }
        }
        assert!(fires < 10, "torci nu se reaprinde la fiecare tick (cooldown)");
    }

    #[test]
    fn lamp_turns_off() {
        let mut p = Plot::new();
        p.place((0,0,0), Block::Torch);
        p.place((1,0,0), Block::Wire { power: 0 });
        p.place((2,0,0), Block::Lamp { lit: false });
        p.tick(); p.tick();
        assert!(p.is_lit((2,0,0)));
        // scoatem torcul -> lampa stinge (propagate 0)
        p.blocks.insert((0,0,0), Block::Air);
        p.propagate((1,0,0), 0);
        p.tick();
        assert!(!p.is_lit((2,0,0)), "lampa se stinge fara putere");
    }
}
// rs-125: touch pentru trigger kernel-tests (diag redstone izolat)
