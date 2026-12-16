// Reads ChunkRuleOracle case lines from a file and prints the Rust chunk_rule
// decision per line in the same format as the Java expected file.
use oxihybrid_tracker_delta::chunk_rule as cr;
use std::io::{self, BufRead, Write};

fn hexd(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).expect("hex double"))
}

fn main() {
    let path = std::env::args().nth(1).expect("usage: chunk_rule_check <cases> [--bench]");
    if std::env::args().nth(2).as_deref() == Some("--bench") {
        return bench(&path);
    }
    let f = std::fs::File::open(&path).expect("open cases");
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    let mut n = 0usize;
    for line in io::BufReader::new(f).lines() {
        let line = line.expect("read line");
        if line.trim().is_empty() {
            continue;
        }
        let t: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(t.len(), 9, "bad case line");
        let (dx, dz, pass) = (hexd(t[0]), hexd(t[1]), hexd(t[2]));
        let vd: i32 = t[3].parse().expect("vd");
        let spec = t[4] == "1";
        let (ex, ez, vx, vz) = (hexd(t[5]), hexd(t[6]), hexd(t[7]), hexd(t[8]));
        let range = cr::effective_range(pass, vd);
        let ins = cr::inside(dx, dz, range, spec);
        let dist = cr::chunk_distance(
            cr::block_to_chunk(ex),
            cr::block_to_chunk(ez),
            cr::block_to_chunk(vx),
            cr::block_to_chunk(vz),
        );
        writeln!(out, "{} {:016x} {}", ins as u8, range.to_bits(), dist).expect("write");
        n += 1;
    }
    out.flush().expect("flush");
    eprintln!("RUST cases {}", n);
}

struct Case {
    d: [f64; 7],
    vd: i32,
    spec: bool,
}

fn load(path: &str) -> Vec<Case> {
    let text = std::fs::read_to_string(path).expect("read cases");
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let t: Vec<&str> = line.split_whitespace().collect();
            Case {
                d: [hexd(t[0]), hexd(t[1]), hexd(t[2]), hexd(t[5]), hexd(t[6]), hexd(t[7]), hexd(t[8])],
                vd: t[3].parse().expect("vd"),
                spec: t[4] == "1",
            }
        })
        .collect()
}

fn run(cases: &[Case]) -> u64 {
    let mut s: u64 = 0;
    for c in cases {
        let range = cr::effective_range(c.d[2], c.vd);
        let ins = cr::inside(c.d[0], c.d[1], range, c.spec);
        let dist = cr::chunk_distance(
            cr::block_to_chunk(c.d[3]),
            cr::block_to_chunk(c.d[4]),
            cr::block_to_chunk(c.d[5]),
            cr::block_to_chunk(c.d[6]),
        );
        s = s.wrapping_mul(31).wrapping_add(ins as u64);
        s = s.wrapping_mul(31).wrapping_add(range.to_bits());
        s = s.wrapping_mul(31).wrapping_add(dist as u32 as u64);
    }
    s
}

fn bench(path: &str) {
    let cases = load(path);
    let n = cases.len();
    let mut sink: u64 = 0;
    for _ in 0..40 {
        sink = sink.wrapping_add(std::hint::black_box(run(std::hint::black_box(&cases))));
    }
    let mut best = std::time::Duration::MAX;
    let mut checksum = 0u64;
    for _ in 0..30 {
        let t0 = std::time::Instant::now();
        checksum = std::hint::black_box(run(std::hint::black_box(&cases)));
        let el = t0.elapsed();
        if el < best {
            best = el;
        }
        sink = sink.wrapping_add(checksum);
    }
    println!(
        "RUST_NS_PER_CASE {:.2} CHECKSUM {} SINK {}",
        best.as_nanos() as f64 / n as f64,
        checksum,
        sink
    );
}
