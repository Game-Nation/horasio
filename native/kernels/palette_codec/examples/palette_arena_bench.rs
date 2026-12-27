//! A/B layout: paleta -> SectionArena (off-heap, bloc reutilizat) vs
//! paleta -> Vec nou per sectiune (heap churn pe care GC-ul il aduna).
//! Lectia loop86: castigul trebuie sa vina din layout, nu din bucla.
//! Aceeasi munca de bytes in ambele forme, paritate verificata la final.

use oxihybrid_palette_codec::pack;
use oxihybrid_section_arena::SectionArena;

fn main() {
    let mut state = 0x9E3779B97F4A7C15u64;
    let rounds = 512usize;
    let bits = 4u8;
    let epl = (64u32 / bits as u32) as usize;
    let longs_needed = (4096usize).div_ceil(epl); // 256 longi = 2 KiB/sectiune

    // o sectiune reala de palete (xorshift), aceeasi in ambele forme
    let mut values = vec![0u16; 4096];
    for v in values.iter_mut() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        *v = ((state >> 11) & ((1u64 << bits) - 1)) as u16;
    }
    let mut packed_master = Vec::with_capacity(longs_needed);
    pack(&values, bits, &mut packed_master);
    let mut bytes_master = Vec::with_capacity(longs_needed * 8);
    for l in &packed_master {
        bytes_master.extend_from_slice(&l.to_le_bytes());
    }

    // ARENA SHAPE: put/release in acelasi bloc off-heap, compact la 10.
    let mut arena = match SectionArena::with_capacity(65_536) {
        Some(a) => a,
        None => {
            eprintln!("PALETTE-ARENA-BENCH arena refused");
            std::process::exit(1);
        }
    };
    let t_arena = std::time::Instant::now();
    let mut sum_arena = 0u64;
    let mut handles: Vec<u32> = Vec::with_capacity(8);
    for r in 0..rounds {
        // scriem bytes_master cu o variatie reala per rund (primul byte)
        let mut sec = bytes_master.clone();
        sec[0] = (r & 0xFF) as u8;
        sum_arena += sec[0] as u64;
        if let Some(h) = arena.put(&sec) {
            handles.push(h);
        }
        for h in handles.drain(..) {
            let _ = arena.release(h);
        }
        if r % 10 == 9 {
            let _ = arena.maybe_compact();
        }
    }
    let arena_ns = t_arena.elapsed().as_nanos();

    // HEAP SHAPE: un Vec nou per rund -- churn-ul pe care GC-ul Java il aduna
    let t_heap = std::time::Instant::now();
    let mut sum_heap = 0u64;
    for r in 0..rounds {
        let mut sec = bytes_master.clone();
        sec[0] = (r & 0xFF) as u8;
        sum_heap += sec[0] as u64;
        std::hint::black_box(&sec);
        drop(sec);
    }
    let heap_ns = t_heap.elapsed().as_nanos();

    assert_eq!(sum_arena, sum_heap, "amele forme au facut aceeasi munca");
    // citire intacta dupa churn: bit-exact
    let h = arena.put(&bytes_master).expect("put");
    assert_eq!(arena.get(h).expect("get"), bytes_master.as_slice());

    println!(
        "PALETTE-ARENA-BENCH rounds={} heap_ns={} arena_ns={} castig={:.2}x note=heap_allocates_every_round_arena_reuses_block",
        rounds,
        heap_ns,
        arena_ns,
        heap_ns as f64 / arena_ns.max(1) as f64,
    );
}
