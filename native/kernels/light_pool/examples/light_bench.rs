//! Cate alocari costa o propagare si cat castiga cele 12 nuclee.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use oxihybrid_light_pool::{index, spread_parallel, LightGrid, MAX_LIGHT, SECTION};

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
    let mut lot = sectiuni();
    let munti = lot.iter_mut().map(LightGrid::spread_serial).sum::<usize>();
    let suma_referinta: u64 = lot.iter().map(LightGrid::sum).sum();

    // incalzim bucketurile, masuram calea steady, nu primul apel
    let mut cald = sectiuni();
    for _ in 0..5 {
        lot_de_tick(&mut cald);
    }

    const ROTUNDE: usize = 500;
    let inainte = ALLOCS.load(Ordering::Relaxed);
    let t0 = Instant::now();
    for _ in 0..ROTUNDE {
        lot_de_tick(&mut lot);
    }
    let d_serial = t0.elapsed().as_nanos() as f64 / ROTUNDE as f64 / 1000.0;
    let aloc_serial = ALLOCS.load(Ordering::Relaxed).saturating_sub(inainte);
    let suma_serial: u64 = lot.iter().map(LightGrid::sum).sum();

    let t1 = Instant::now();
    let mut suma_paralel = 0u64;
    for _ in 0..ROTUNDE {
        let mut l2 = sectiuni();
        for g in &mut l2 {
            g.reset();
        }
        for (s, g) in l2.iter_mut().enumerate() {
            surse(g, s);
        }
        spread_parallel(&mut l2, 4);
        suma_paralel = l2.iter().map(LightGrid::sum).sum();
    }
    let d_paralel = t1.elapsed().as_nanos() as f64 / ROTUNDE as f64 / 1000.0;
    let aloc_paralel = ALLOCS.load(Ordering::Relaxed).saturating_sub(inainte).saturating_sub(aloc_serial);

    raporte(format!("sectiuni_per_lot: {}", SECTIUNI));
    raporte(format!("celule_mutate_primal_lot: {}", munti));
    raporte(format!("suma_lumina_referinta: {}", suma_referinta));
    raporte(format!("suma_lumina_serial: {} | paralel: {}", suma_serial, suma_paralel));
    raporte(format!("serial_microsecunde_per_lot: {:.1}", d_serial));
    raporte(format!("paralel4_microsecunde_per_lot: {:.1}", d_paralel));
    raporte(format!("castig_threaduri: {:.2}x", d_serial / d_paralel));
    raporte(format!("alocari_serial_{}: {}", ROTUNDE, aloc_serial));
    raporte(format!("alocari_paralel_{}: {}", ROTUNDE, aloc_paralel));
    if suma_serial == suma_paralel && aloc_serial == 0 {
        raporte("verdict: aceeasi lumina, zero alocari pe calea steady".to_string());
    } else if suma_serial != suma_paralel {
        raporte("verdict: LUMINA DIFERA -- paralelul nu e sigur".to_string());
    } else {
        raporte("verdict: inca aloca pe calea steady, de sapat".to_string());
    }
}
