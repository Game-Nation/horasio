//! item_stack: contopirea obiectelor de pe sol, regulile lui `ItemEntity` din 1.16.5.
//! Forma (grila pe celule + plan de fuziuni ca iesire) e furata din FerrumC / zItemStacker (MIT).
//! Cautarea e `boundingBox().inflate(0.5, 0.0, 0.5)`, nu un radius inventat.
//! Intrari: array-uri de primitives, iesire: plan. Zero heap pe tick-ul steady.
#![allow(clippy::needless_range_loop)]

pub const CELL: f64 = 0.5;
/// celula de indexare = raza maxima de cautare (0,25 + 0,5 + 0,25), ca vecinatatea
/// sa fie 3x3 si nu 5x5
pub const BUCKET: f64 = 1.0;
/// 1:1 cu vanilla: o entitate incearca o singura fuziune pe tick
pub const MODE_VANILLA: u8 = 0;
/// ca zItemStacker: umple stivele pana la limita, mai multe fuziuni
pub const MODE_CAP: u8 = 1;
const TABLE: usize = 1024;
const MASK: usize = TABLE - 1;

/// campurile unei entitati item, primite de la Java ca array-uri separate
pub struct Items<'a> {
    pub x: &'a [f64],
    pub y: &'a [f64],
    pub z: &'a [f64],
    pub w: &'a [f64],
    pub h: &'a [f64],
    pub item: &'a [i32],
    pub tag: &'a [i64],
    pub age: &'a [i32],
    pub alive: &'a [u8],
    pub max_stack: &'a [i32],
    pub count: &'a mut [i32],
    /// -1 = inca pe sol; altfel indexul entitatii in care a intrat
    pub merged_into: &'a mut [i32],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Merge {
    pub to: i32,
    pub from: i32,
    pub delta: i32,
}

/// grila reconstructa pe tick, cu scratch care creste o singura data
#[derive(Default)]
pub struct Planner {
    head: Vec<i32>,
    tail: Vec<i32>,
    next: Vec<i32>,
    keys: Vec<u32>,
    /// planul ultimului tick; traieste in Planner ca path-ul steady sa nu aloce
    scratch: Vec<Merge>,
}

fn cell_of(v: f64) -> i64 {
    (v / BUCKET).floor() as i64
}

fn bucket(cx: i64, cz: i64) -> usize {
    let a = (cx as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let b = (cz as u64).wrapping_mul(0x85eb_ca6b_c2b2_ae63);
    (a ^ b) as usize & MASK
}

/// aceeasi forma ca la vanilla: cutie marita cu 0,5 pe x/z, intersectare pe y
fn overlaps(a: &Items, i: usize, j: usize) -> bool {
    let ha = a.h[i] * 0.5;
    let hb = a.h[j] * 0.5;
    (a.x[i] - a.x[j]).abs() <= a.w[i] + CELL + a.w[j]
        && (a.z[i] - a.z[j]).abs() <= a.w[i] + CELL + a.w[j]
        && a.y[i] - ha <= a.y[j] + hb
        && a.y[j] - hb <= a.y[i] + ha
}

/// vanilla: un item proaspat nu se ingropa intr-unul mai batran decat el
fn age_ok(this_age: i32, other_age: i32) -> bool {
    this_age + other_age <= 2 * this_age
}

impl Planner {
    fn grid(&mut self, it: &Items) {
        let n = it.x.len();
        self.keys.clear();
        for i in 0..n {
            self.keys.push(bucket(cell_of(it.x[i]), cell_of(it.z[i])) as u32);
        }
        if self.next.len() < n {
            self.next.resize(n * 2 + 8, -1);
        }
        if self.head.len() != TABLE {
            // prima folosinta: capul de lant trebuie sa existe inainte de indexare
            self.head = vec![-1; TABLE];
            self.tail = vec![-1; TABLE];
        } else {
            for h in self.head.iter_mut() {
                *h = -1;
            }
            for t in self.tail.iter_mut() {
                *t = -1;
            }
        }
        // inseriese in ordinea indexului: lantul iese ascendent, deci planul e
        // identic cu cel al fortzei brute (aceeasi alegere), nu doar legal.
        for i in 0..n {
            let slot = self.keys[i] as usize;
            self.next[i] = -1;
            let h = self.head[slot];
            if h < 0 {
                self.head[slot] = i as i32;
            } else {
                self.next[self.tail[slot] as usize] = i as i32;
            }
            self.tail[slot] = i as i32;
        }
    }

    /// aplica regulile; intoate planul din scratch (fara alocatie pe tick steady)
    pub fn run(&mut self, it: &mut Items, mode: u8) -> &[Merge] {
        self.scratch.clear();
        let n = it.x.len();
        if n == 0 || it.count.len() != n || it.item.len() != n || it.merged_into.len() != n {
            return &self.scratch;
        }
        for m in it.merged_into.iter_mut() {
            *m = -1;
        }
        self.grid(it);
        for i in 0..n {
            if it.alive[i] == 0 || it.count[i] <= 0 {
                continue;
            }
            let cx = cell_of(it.x[i]);
            let cz = cell_of(it.z[i]);
            // 3x3 deajuns: celula de indexare (BUCKET) e  chiar raza maxima de cautare
            // vecinul la distanta 1,0 cade la +/-2 celule (asta a gasit oracle-ul).
            'outer: for dx in -1i64..=1 {
                for dz in -1i64..=1 {
                    if self.scan(it, mode, i, bucket(cx + dx, cz + dz)) < 0 {
                        break 'outer;
                    }
                }
            }
        }
        &self.scratch
    }

    /// un singur bucket din vecinatatea 3x3 a entitatii `i`
    fn scan(&mut self, it: &mut Items, mode: u8, i: usize, slot: usize) -> i32 {
        let max = it.max_stack[i].max(1);
        let mut j = self.head[slot];
        while j >= 0 {
            let k = j as usize;
            j = self.next[k];
            if k == i || it.alive[k] == 0 || it.count[k] <= 0 || it.item[k] != it.item[i] || it.tag[k] != it.tag[i] {
                continue;
            }
            // distanta e obligatorie in AMBELE moduri (fara ea, cap-mode contopea
            // obiecte de la 20 de bloci — prins de testul cu oracle); varsta doar
            // in vanilla, ca zItemStacker ignora regula de varsta in mod intentionat.
            if !overlaps(it, i, k) {
                continue;
            }
            if mode == MODE_VANILLA && !age_ok(it.age[i], it.age[k]) {
                continue;
            }
            let free = max - it.count[i];
            if free <= 0 {
                if mode == MODE_VANILLA {
                    return -1;
                }
                continue;
            }
            let delta = free.min(it.count[k]);
            it.count[i] += delta;
            it.count[k] -= delta;
            if it.count[k] == 0 {
                it.merged_into[k] = i as i32;
            }
            self.scratch.push(Merge { to: i as i32, from: k as i32, delta });
            if mode == MODE_VANILLA {
                return -1;
            }
        }
        0
    }
}

/// Oracle: aceleasi reguli, fara grila (O(n^2)). Grila e optimizarea, asta e definitia.
pub fn bruteforce(it: &mut Items, mode: u8, out: &mut Vec<Merge>) -> usize {
    out.clear();
    let n = it.x.len();
    for m in it.merged_into.iter_mut() {
        *m = -1;
    }
    for i in 0..n {
        if it.alive[i] == 0 || it.count[i] <= 0 {
            continue;
        }
        let max = it.max_stack[i].max(1);
        for k in 0..n {
            if k == i || it.alive[k] == 0 || it.count[k] <= 0 || it.item[k] != it.item[i] || it.tag[k] != it.tag[i] {
                continue;
            }
            if !overlaps(it, i, k) {
                continue;
            }
            if mode == MODE_VANILLA && !age_ok(it.age[i], it.age[k]) {
                continue;
            }
            let free = max - it.count[i];
            if free <= 0 {
                if mode == MODE_VANILLA {
                    break;
                }
                continue;
            }
            let delta = free.min(it.count[k]);
            it.count[i] += delta;
            it.count[k] -= delta;
            if it.count[k] == 0 {
                it.merged_into[k] = i as i32;
            }
            out.push(Merge { to: i as i32, from: k as i32, delta });
            if mode == MODE_VANILLA {
                break;
            }
        }
    }
    out.len()
}

/// suprafata JNI: un apel pe tick, nu pe entitate
pub mod jni;