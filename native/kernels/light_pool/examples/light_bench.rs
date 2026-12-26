//! Cate alocari costa o propagare si cat castiga cele 12 nuclee.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use oxihybrid_light_pool::{index, LightGrid, MAX_LIGHT, SECTION};

static ALLOCS: AtomicUsize = AtomicUsize::new(0);

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l);
    }
}

#[global_allocator]
static A: Counting = Counting;

const SECTIUNI: usize = 64;
const SURSE: u8 = 12;

/// aseaza sursele aceleasi, mereu, pe o grila goală
fn surse(g: &mut LightGrid, s: usize) {
    let x = (s * 5) % SECTION;
    let z = (s * 3) % SECTION;
    for k in 0..SURSE {
        let y = (k as usize * 2) % SECTION;
        let nivel = 4 + (k % (MAX_LIGHT - 3));
        g.add_light(x, y, z, nivel);
    }
}

fn sectiuni() -> Vec<LightGrid> {
    let mut v = Vec::with_capacity(SECTIUNI);
    for s in 0..SECTIUNI {
        let mut g = LightGrid::new();
        surse(&mut g, s);
        g.set_opaque(index(x_of(s), 3, z_of(s)));
        v.push(g);
    }
    v
}

fn x_of(s: usize) -> usize { (s * 5) % SECTION }
fn z_of(s: usize) -> usize { (s * 3) % SECTION }

/// un tick de lumina: grila se golaste si se reaprinde, fara nicio reconstructie
fn lot_de_tick(lot: &mut [LightGrid]) -> usize {
    let mut m = 0usize;
    for (s, g) in lot.iter_mut().enumerate() {
        g.reset();
        surse(g, s);
        m += g.spread_serial();
    }
    m
}

fn raporte(t: String) {
    print!("{}\n", t);
}

fn main() {
    const ROTUNDE: usize = 500;

    // un lot, incalzit de el insusi: altfel masor prima crestere a bucketurilor
    let mut lot = sectiuni();
    for _ in 0..8 {
        lot_de_tick(&mut lot);
    }
    let suma_referinta: u64 = lot.iter().map(LightGrid::sum).sum();
    let inainte = ALLOCS.load(Ordering::Relaxed);
    let t0 = Instant::now();
    for _ in 0..ROTUNDE {
        lot_de_tick(&mut lot);
    }
    let d_serial = t0.elapsed().as_nanos() as f64 / ROTUNDE as f64 / 1000.0;
    let aloc_serial = ALLOCS.load(Ordering::Relaxed).saturating_sub(inainte);
    let suma_serial: u64 = lot.iter().map(LightGrid::sum).sum();

    // Si acum paralelismul cum il foloseste de fapt JVM-ul: o grila per thread,
    // threadurile sunt deja pornite (costul unui spawn la fiecare lot l-am masurat
    // separat si el ucige orice castig).
    let mut esantion = Vec::with_capacity(4);
    for n in [1usize, 2, 4, 8] {
        let start = Instant::now();
        std::thread::scope(|s| {
            for _ in 0..n {
                s.spawn(|| {
                    let mut loturi = sectiuni();
                    for _ in 0..8 {
                        lot_de_tick(&mut loturi);
                    }
                    for _ in 0..ROTUNDE / n {
                        lot_de_tick(&mut loturi);
                    }
                });
            }
        });
        let per_lot = start.elapsed().as_nanos() as f64 / (ROTUNDE as f64) / 1000.0;
        esantion.push((n, per_lot));
    }
    let baza = esantion[0].1;

    // drumul nativ exact cum il vede JVM-ul: aceiasi byte[4096], in si afara
    let mut nivel = vec![0u8; 4096];
    let mut opac = vec![0u8; 4096];
    let mut nativ = LightGrid::new();
    nativ.load_from(&nivel, &opac);
    nativ.spread_serial();
    let inainte2 = ALLOCS.load(Ordering::Relaxed);
    let t2 = Instant::now();
    const APELE: usize = 4000;
    let mut munci_nativ = 0usize;
    for s in 0..APELE {
        for (i, v) in nivel.iter_mut().enumerate() {
            *v = if i % 97 == 0 { 14 } else { 0 };
        }
        for (i, v) in opac.iter_mut().enumerate() {
            *v = if i % 4093 == 0 { 1 } else { 0 };
        }
        let _ = s;
        if nativ.load_from(&nivel, &opac) {
            munci_nativ += nativ.spread_serial();
        }
        let _ = nativ.write_to(&mut nivel);
    }
    let d_nativ = t2.elapsed().as_nanos() as f64 / APELE as f64 / 1000.0;
    let aloc_nativ = ALLOCS.load(Ordering::Relaxed).saturating_sub(inainte2);
    raporte(format!("apel_nativ_microsecunde: {:.2}", d_nativ));
    raporte(format!("apel_nativ_celule_ultimele: {}", munci_nativ));
    raporte(format!("alocari_4000_apele_nativ: {}", aloc_nativ));
    raporte(format!("sectiuni_per_lot: {}", SECTIUNI));
    raporte(format!("suma_lumina_referinta: {}", suma_referinta));
    raporte(format!("suma_lumina_serial: {}", suma_serial));
    raporte(format!("serial_microsecunde_per_lot: {:.1}", d_serial));
    raporte(format!("alocari_serial_{}: {}", ROTUNDE, aloc_serial));
    for (n, per_lot) in &esantion {
        raporte(format!("threaduri_{}_microsecunde_per_lot: {:.1} | scalare: {:.2}x", n, per_lot, baza / per_lot));
    }
    let aloc_per_lot = aloc_serial as f64 / ROTUNDE as f64;
    if suma_serial == suma_referinta && aloc_serial == 0 {
        raporte("verdict: aceeasi lumina, zero alocari pe calea steady".to_string());
    } else if aloc_serial == 0 {
        raporte("verdict: zero alocari, dar suma s-a schimbat -- de verificat".to_string());
    } else {
        raporte(format!("verdict: inca {} alocari pe lot, de sapat", aloc_per_lot));
    }
    raporte(format!("alocari_pe_lot: {:.2}", aloc_per_lot));
}
