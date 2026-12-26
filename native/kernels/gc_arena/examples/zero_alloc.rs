//! Cate alocari cere un tick de server, masurat, nu crezut.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use oxihybrid_gc_arena::{Arena, Slots, NIL};

static ALLOCS: AtomicUsize = AtomicUsize::new(0);

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout);
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn un_tick(arena: &mut Arena, slots: &mut Slots) {
    let at = arena.alloc(24);
    if at != NIL {
        let s = arena.slice_mut(at, 24);
        for (i, v) in s.iter_mut().enumerate() {
            *v = i as u64;
        }
    }
    let h = slots.insert(1234);
    let _ = slots.get(h);
    let _ = slots.remove(h);
    arena.reset();
}

fn main() {
    let mut arena = Arena::with_capacity(1 << 16);
    let mut slots = Slots::with_capacity(4096);
    for _ in 0..2000 {
        un_tick(&mut arena, &mut slots);
    }
    let inainte = ALLOCS.load(Ordering::Relaxed);
    let start = Instant::now();
    const TICKS: usize = 200_000;
    for _ in 0..TICKS {
        un_tick(&mut arena, &mut slots);
    }
    let dur = start.elapsed();
    let dupa = ALLOCS.load(Ordering::Relaxed);
    let cat = dupa.saturating_sub(inainte);
    println!("tick_simulate: {}", TICKS);
    println("allocatii_in_timpul_masuratorii: {}", cat);
    println("tick_per_secunda: {}", (TICKS as f64) / dur.as_secs_f64());
    println("cuvinte_rezumate_de_tick: {}", arena.peak());
    println!("octeti_scutiti_de_heap_pe_ora_la_20tps: {}", arena.bytes_recycled_per_hour(20));
    println!(
        "verdict: {}",
        if cat == 0 { "calea steady nu produce gunoi pentru JVM" } else { "MAI EXISTA ALOCARI PE CALEA STEADY" }
    );
}
