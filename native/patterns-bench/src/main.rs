//! Six std-only patterns, each timed as "before" and "after", with a parity check.
//! No crates.io dependencies (the sandbox and CI allowlist does not include crates.io).
//! smallvec is NOT here: it needs the external crate and is reported as not measured.
use std::collections::HashMap;
use std::fs::File;
use std::hint::black_box;
use std::io::{BufWriter, Write};
use std::time::Instant;

mod palette;
mod varint;

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 11
    }
}

fn report(name: &str, before_ms: f64, after_ms: f64) {
    println!(
        "pattern={name} before_ms={before_ms:.3} after_ms={after_ms:.3} speedup={:.2}x parity=ok",
        before_ms / after_ms
    );
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1e3
}

fn main() {
    palette::run(report);
    varint::run(report);
    // 1. buffered writes: 100k log lines, unbuffered vs BufWriter
    {
        let lines: Vec<String> = (0..100_000).map(|i| format!("request {i} ok\n")).collect();
        let dir = std::env::temp_dir();
        let (p1, p2) = (dir.join("pb_unbuf.txt"), dir.join("pb_buf.txt"));
        let t = Instant::now();
        {
            let mut f = File::create(&p1).unwrap();
            for l in &lines {
                f.write_all(l.as_bytes()).unwrap();
            }
            f.flush().unwrap();
        }
        let before = ms(t);
        let t = Instant::now();
        {
            let mut w = BufWriter::new(File::create(&p2).unwrap());
            for l in &lines {
                w.write_all(l.as_bytes()).unwrap();
            }
            w.flush().unwrap();
        }
        let after = ms(t);
        assert_eq!(std::fs::read(&p1).unwrap(), std::fs::read(&p2).unwrap());
        report("buffered_writes_100k_lines", before, after);
    }

    // 2. swap_remove: 1000 vectors of 10_000, remove index 20
    {
        let mut rng = Lcg(7);
        let base: Vec<Vec<u64>> = (0..1000).map(|_| (0..10_000).map(|_| rng.next()).collect()).collect();
        let mut a = base.clone();
        let mut b = base.clone();
        let t = Instant::now();
        for v in a.iter_mut() {
            black_box(v.remove(20));
        }
        let before = ms(t);
        let t = Instant::now();
        for v in b.iter_mut() {
            black_box(v.swap_remove(20));
        }
        let after = ms(t);
        for (x, y) in a.iter_mut().zip(b.iter_mut()) {
            x.sort_unstable();
            y.sort_unstable();
            assert_eq!(x, y); // same multiset: order is not preserved by design
        }
        report("swap_remove_1000x10k", before, after);
    }

    // 3. sort_by_cached_key: 100k mixed-case names, case-insensitive
    {
        let mut rng = Lcg(11);
        let names: Vec<String> = (0..100_000)
            .map(|_| {
                let n = 6 + (rng.next() % 6) as usize;
                (0..n)
                    .map(|_| {
                        let c = b'a' + (rng.next() % 26) as u8;
                        (if rng.next() % 2 == 0 { c.to_ascii_uppercase() } else { c }) as char
                    })
                    .collect()
            })
            .collect();
        let mut a = names.clone();
        let mut b = names.clone();
        let t = Instant::now();
        a.sort_by(|x, y| x.to_lowercase().cmp(&y.to_lowercase()));
        let before = ms(t);
        let t = Instant::now();
        b.sort_by_cached_key(|s| s.to_lowercase());
        let after = ms(t);
        let ka: Vec<String> = a.iter().map(|s| s.to_lowercase()).collect();
        let kb: Vec<String> = b.iter().map(|s| s.to_lowercase()).collect();
        assert_eq!(ka, kb); // same key order
        report("sort_by_cached_key_100k_names", before, after);
    }

    // 4. select_nth_unstable: top 3 slowest of 10M request durations
    {
        let mut rng = Lcg(13);
        let durs: Vec<u32> = (0..10_000_000).map(|_| (rng.next() % 1_000_000) as u32).collect();
        let mut a = durs.clone();
        let t = Instant::now();
        a.sort_by(|x, y| y.cmp(x));
        let top_a: Vec<u32> = a[..3].to_vec();
        let before = ms(t);
        let mut b = durs.clone();
        let t = Instant::now();
        b.select_nth_unstable_by(3, |x, y| y.cmp(x));
        let mut top_b: Vec<u32> = b[..3].to_vec();
        top_b.sort_by(|x, y| y.cmp(x));
        let after = ms(t);
        assert_eq!(top_a, top_b);
        report("select_nth_unstable_top3_of_10M", before, after);
    }

    // 5. entry or_insert_with: 100k lookups, 90% already cached, build is CPU work
    {
        fn build(id: u64) -> u64 {
            let mut h = id;
            for _ in 0..2000 {
                h = h.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            }
            h
        }
        let ids: Vec<u64> = (0..100_000).collect();
        let pre: HashMap<u64, u64> = ids.iter().filter(|i| *i % 10 != 0).map(|&i| (i, build(i))).collect();
        let mut a = pre.clone();
        let t = Instant::now();
        for &id in &ids {
            let v = build(id); // eager: built even when present
            a.entry(id).or_insert(v);
        }
        let before = ms(t);
        let mut b = pre.clone();
        let t = Instant::now();
        for &id in &ids {
            b.entry(id).or_insert_with(|| build(id));
        }
        let after = ms(t);
        assert_eq!(a, b);
        report("entry_or_insert_with_100k_90pct_cached", before, after);
    }

    // 6. binary_search vs contains: 1000 searches over 1M sorted ids
    {
        let ids: Vec<u32> = (0..1_000_000u32).map(|i| i * 3).collect();
        let mut rng = Lcg(17);
        let qs: Vec<u32> = (0..1000).map(|_| (rng.next() % 3_000_000) as u32).collect();
        let t = Instant::now();
        let ra: Vec<bool> = qs.iter().map(|q| black_box(ids.contains(q))).collect();
        let before = ms(t);
        let t = Instant::now();
        let rb: Vec<bool> = qs.iter().map(|q| black_box(ids.binary_search(q).is_ok())).collect();
        let after = ms(t);
        assert_eq!(ra, rb);
        report("binary_search_vs_contains_1000q_1M", before, after);
    }

    println!("pattern=smallvec_inline4 status=not_measured reason=smallvec crate not available offline");
}
