//! Cat de ieftin e grila noastra fata de ce face Java acum: cautare O(n^2).
use std::time::Instant;

use oxihybrid_item_stack::{bruteforce, Items, Merge, Planner, MODE_CAP};

const N: usize = 10_000;

struct Campuri {
    x: Vec<f64>, y: Vec<f64>, z: Vec<f64>, w: Vec<f64>, h: Vec<f64>,
    item: Vec<i32>, tag: Vec<i64>, age: Vec<i32>, alive: Vec<u8>, max_stack: Vec<i32>,
}

fn campuri() -> Campuri {
    Campuri {
        x: (0..N).map(|i| (i % 64) as f64 * 0.25).collect(),
        y: vec![0.5; N],
        z: (0..N).map(|i| (i / 64) as f64 * 0.25).collect(),
        w: vec![0.25; N], h: vec![0.25; N],
        item: (0..N).map(|i| 258 + (i % 4) as i32).collect(),
        tag: (0..N).map(|i| (i % 3) as i64).collect(),
        age: (0..N).map(|i| (i % 200) as i32).collect(),
        alive: vec![1u8; N], max_stack: vec![64; N],
    }
}

fn numara<'a>(c: &'a Campuri, count: &'a mut Vec<i32>, merged: &'a mut Vec<i32>) -> Items<'a> {
    Items { x: &c.x, y: &c.y, z: &c.z, w: &c.w, h: &c.h, item: &c.item, tag: &c.tag,
            age: &c.age, alive: &c.alive, max_stack: &c.max_stack, count, merged_into: merged }
}

fn main() {
    let c = campuri();
    let initial: Vec<i32> = (0..N).map(|i| 1 + (i % 30) as i32).collect();
    let total: i64 = initial.iter().map(|v| *v as i64).sum();
    let mut planner = Planner::default();
    let mut cg = initial.clone();
    let mut mg = vec![-1i32; N];
    for _ in 0..5 {
        planner.run(&mut numara(&c, &mut cg, &mut mg), MODE_CAP);
        cg = initial.clone();
        mg = vec![-1i32; N];
    }
    let t = Instant::now();
    let mut fuziuni_grila = 0usize;
    for _ in 0..50 {
        fuziuni_grila = planner.run(&mut numara(&c, &mut cg, &mut mg), MODE_CAP).len();
        cg = initial.clone();
        mg = vec![-1i32; N];
    }
    let d_grila = t.elapsed().as_nanos() as f64 / 50.0 / 1000.0;

    let mut co = initial.clone();
    let mut mo = vec![-1i32; N];
    let mut out: Vec<Merge> = Vec::new();
    let t2 = Instant::now();
    let mut fuziuni_oracle = 0usize;
    for _ in 0..3 {
        fuziuni_oracle = bruteforce(&mut numara(&c, &mut co, &mut mo), MODE_CAP, &mut out);
        co = initial.clone();
        mo = vec![-1i32; N];
    }
    let d_oracle = t2.elapsed().as_nanos() as f64 / 3.0 / 1000.0;
    let volum: i64 = planner.run(&mut numara(&c, &mut cg, &mut mg), MODE_CAP)
        .iter().map(|m| m.delta as i64).sum();
    print!("obiecte_pe_tick: {}\n", N);
    print!("bucati_totala: {}\n", total);
    print!("grila_microsecunde_pe_tick: {:.1}\n", d_grila);
    print!("liniar_microsecunde_pe_tick: {:.1}\n", d_oracle);
    print!("de_ori_mai_repede_decat_O_n2: {:.1}\n", d_oracle / d_grila);
    print!("fuziuni_grila: {} | fuziuni_liniar: {}\n", fuziuni_grila, fuziuni_oracle);
    print!("bucati_mutate_de_grila: {}\n", volum);
}
