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

fn sectiuni() -> Vec<LightGrid> {
    let mut v = Vec::with_capacity(SECTIUNI);
    for s in 0..SECTIUNI {
        let mut g = LightGrid::new();
        let x = (s * 5) % SECTION;
        let z = (s * 3) % SECTION;
        for k in 0..SURSE {
            let y = (k as usize * 2) % SECTION;
            let nivel = 4 + (k % (MAX_LIGHT - 3));
            g.add_light(x, y, z, nivel);
        }
        g.set_opaque(index(x, 3, z));
        v.push(g);
    }
    v
}

fn raporte(t: String) {
    print!("{}\n", t);
}

fn main() {
    let baza = sectiuni();
    let suma_asteptata: u64 = baza.iter().map(LightGrid::sum).sum::<u64>();
    let mut g_serial = sectiuni();
    let munti_serial = g_serial.iter_mut().map(LightGrid::spread_serial).sum::<usize>();
    let suma_serial: u64 = g_serial.iter().map(LightGrid::sum).sum();

    // incalzesc bucketurile, ca sa masor calea steady si nu primul apel
    let mut cald = sectiuni();
    for _ in 0..3 {
        for g in &mut cald {
            g.spread_serial();
        }
        drop(std::mem::take(&mut cald));
        cald = sectiuni();
    }
    let inainte = ALLOCS.load(Ordering::Relaxed);
    let t0 = Instant::now();
    let rotunde = 200usize;
    for _ in 0..rotunde {
        let mut lot = sectiuni();
        for g in &mut lot {
            g.spread_serial();
        }
    }
    let d_serial = t0.elapsed().as_nanos() as f64 / rotunde as f64 / 1000.0;
    let aloc_serial = ALLOCS.load(Ordering::Relaxed).saturating_sub(inainte);

    let t1 = Instant::now();
    let mut suma_par = 0u64;
    let mut munti_par = 0usize;
    for _ in 0..rotunde {
        let mut lot = sectiuni();
        munti_par += spread_parallel(&mut lot, 4);
        suma_par += lot.iter().map(LightGrid::sum).sum::<u64>();
    }
    let d_par = t1.elapsed().as_nanos() as f64 / rotunde as f64 / 1000.0;
    let aloc_par = ALLOCS.load(Ordering::Relaxed).saturating_sub(inainte).saturating_sub(aloc_serial);

    raporte(format!("sectiuni_per_lot: {}", SECTIUNI));
    raporte(format!("celule_mutate_serial: {}", munti_serial));
    raporte(format!("suma_lumina_serial: {} | paralel: {} | la_fara_propagare: {}", suma_serial, suma_par, suma_asteptata));
    raporte(format!("serial_microsecunde_per_lot: {:.1}", d_serial));
    raporte(format!("paralel4_microsecunde_per_lot: {:.1}", d_par));
    raporte(format!("castig_threaduri: {:.2}x", d_serial / d_par));
    raporte(format!("alocari_serial_200_loturi: {}", aloc_serial));
    raporte(format!("alocari_paralel_200_loturi: {}", aloc_par));
    if suma_serial == suma_par && munti_serial == munti_par {
        raporte("verdict: calea paralela da exact aceeasi lumina".to_string());
    } else {
        raporte("verdict: CELULE DIFERA -- paralelul nu e sigur".to_string());
    }
}
