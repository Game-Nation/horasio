//! Grila noastra impotriva a ceea ce face Java azi: cautare O(n^2) prin entitati.
use std::time::Instant;

use oxihybrid_item_stack::{bruteforce, Items, Merge, Planner, MODE_CAP};

const N: usize = 10_000;

struct Campuri {
    x: Vec<f64>,
    y: Vec<f64>,
    z: Vec<f64>,
    w: Vec<f64>,
    h: Vec<f64>,
    item: Vec<i32>,
    tag: Vec<i64>,
    age: Vec<i32>,
    alive: Vec<u8>,
    max_stack: Vec<i32>,
}

fn campuri() -> Campuri {
    Campuri {
        x: (0..N).map(|i| (i % 512) as f64 * 0.5).collect(),
        y: vec![0.5; N],
        z: (0..N).map(|i| (i / 512) as f64 * 0.5).collect(),
        w: vec![0.25; N],
        h: vec![0.25; N],
        item: (0..N).map(|i| 258 + (i % 4) as i32).collect(),
        tag: (0..N).map(|i| (i % 3) as i64).collect(),
        age: (0..N).map(|i| (i % 200) as i32).collect(),
        alive: vec![1u8; N],
        max_stack: vec![64; N],
    }
}

fn main() {
    let c = campuri();
    let total: i64 = (0..N).map(|i| 1 + (i % 30) as i64).sum();
    let mut cg: Vec<i32> = (0..N).map(|i| 1 + (i % 30) as i32).collect();
    let mut mg: Vec<i32> = vec![-1; N];
    let mut planner = Planner::default();
    for _ in 0..3 {
        let mut it = Items {
            x: &c.x, y: &c.y, z: &c.z, w: &c.w, h: &c.h, item: &c.item, tag: &c.tag, age: &c.age,
            alive: &c.alive, max_stack: &c.max_stack, count: &mut cg, merged_into: &mut mg,
        };
        planner.run(&mut it, MODE_CAP);
        cg = (0..N).map(|i| 1 + (i % 30) as i32).collect();
        mg = vec![-1; N];
    }
    let t_grila = Instant::now();
    let mut fuziuni_grila = 0usize;
    for _ in 0..20 {
        let mut it = Items {
            x: &c.x, y: &c.y, z: &c.z, w: &c.w, h: &c.h, item: &c.item, tag: &c.tag, age: &c.age,
            alive: &c.alive, max_stack: &c.max_stack, count: &mut cg, merged_into: &mut mg,
        };
        fuziuni_grila = planner.run(&mut it, MODE_CAP).len();
        cg = (0..N).map(|i| 1 + (i % 30) as i32).collect();
        mg = vec![-1; N];
    }
    let d_grila = t_grila.elapsed();

    let mut co: Vec<i32> = (0..N).map(|i| 1 + (i % 30) as i32).collect();
    let mut mo: Vec<i32> = vec![-1; N];
    let mut out: Vec<Merge> = Vec::new();
    let t_oracle = Instant::now();
    let mut fuziuni_oracle = 0usize;
    for _ in 0..3 {
        let mut it = Items {
            x: &c.x, y: &c.y, z: &c.z, w: &c.w, h: &c.h, item: &c.item, tag: &c.tag, age: &c.age,
            alive: &c.alive, max_stack: &c.max_stack, count: &mut co, merged_into: &mut mo,
        };
        fuziuni_oracle = bruteforce(&mut it, MODE_CAP, &mut out);
        co = (0..N).map(|i| 1 + (i % 30) as i32).collect();
        mo = vec![-1; N];
    }
    let d_oracle = t_oracle.elapsed();
    let per_grila = d_grila.as_nanos() as f64 / 20.0;
    let per_oracle = d_oracle.as_nanos() as f64 / 3.0;
    println!("obiecte_pe_tick: {}", N);
    println("bucati_total_inalainte: {}", total);
    println("grila_us_pe_tick: {:.1}", per_grila);
    println("oracle_on2_us_pe_tick: {:.1}", per_oracle);
    println("de_ori_mai_repede_decat_cautarea_liniara: {:.1}", per_oracle / per_grila);
    println("fuziuni_grila: {} | fuziuni_oracle: {}", fuziuni_grila, fuziuni_oracle);
    println!(
        "volum_contopit_grila: {}",
        planner.run(&mut Items {
            x: &c.x, y: &c.y, z: &c.z, w: &c.w, h: &c.h, item: &c.item, tag: &c.tag, age: &c.age,
            alive: &c.alive, max_stack: &c.max_stack, count: &mut cg, merged_into: &mut mg,
        }, MODE_CAP).iter().map(|m| m.delta as i64).sum::<i64>()
    );
}
