//! Standalone microbenchmark; not a Minecraft server benchmark.
use oxihybrid_long_map::{LongMap, EMPTY};
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let mode = std::env::args().nth(1).expect("churn or update");
    let mut m = LongMap::new(1024);
    let start_count = if mode == "update" { 767 } else { 500 };
    for i in 0..start_count { assert_eq!(m.put(i, i + 1), Ok(EMPTY)); }
    let start = Instant::now();
    let mut checksum = 0i64;
    if mode == "churn" {
        for i in 0..200_000_i64 {
            checksum ^= m.remove(black_box(i));
            assert_eq!(m.put(black_box(i + 500), i + 501), Ok(EMPTY));
            checksum ^= m.get(black_box(i + 500));
        }
    } else if mode == "update" {
        for i in 0..2_000_000_i64 {
            let key = black_box(i % 767);
            checksum ^= m.put(key, i + 1).unwrap();
        }
    } else { panic!("unknown mode"); }
    println!("{} {} {} {}", mode, start.elapsed().as_nanos(), m.capacity(), black_box(checksum));
}
