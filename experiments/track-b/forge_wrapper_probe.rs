//! Exercise the exact wrapper used by the Feather Forge overlay.
#[path = "overlay/forge_wire.rs"]
mod forge_wire;
use std::io::{self, BufRead, Write};

fn main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line.expect("input");
        let (prefix, hex) = line.split_once(':').expect("bad corpus line");
        let prefix: usize = prefix.parse().expect("bad prefix");
        assert!(prefix <= 16 && hex.len() % 2 == 0);
        let bytes = hex.as_bytes();
        let mut input = Vec::with_capacity(bytes.len() / 2);
        for pair in bytes.chunks_exact(2) {
            let digit = |b: u8| -> u8 { (b as char).to_digit(16).expect("bad hex") as u8 };
            input.push((digit(pair[0]) << 4) | digit(pair[1]));
        }
        let result = forge_wire::wrap_handshake(&input).expect("wrapper refused corpus");
        write!(out, "OK:").unwrap();
        for byte in result { write!(out, "{:02x}", byte).unwrap(); }
        writeln!(out).unwrap();
    }
}
