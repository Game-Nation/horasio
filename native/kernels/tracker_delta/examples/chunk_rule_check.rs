// Reads ChunkRuleOracle case lines from a file and prints the Rust chunk_rule
// decision per line in the same format as the Java expected file.
use oxihybrid_tracker_delta::chunk_rule as cr;
use std::io::{self, BufRead, Write};

fn hexd(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).expect("hex double"))
}

fn main() {
    let path = std::env::args().nth(1).expect("usage: chunk_rule_check <cases>");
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
