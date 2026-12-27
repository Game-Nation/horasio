//! Decode the same bounded reply body used by the experimental overlay.
#[path = "overlay/forge_wire.rs"]
mod forge_wire;
use std::io::{self, BufRead};
fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{:02x}", b)).collect() }
fn main() {
    for line in io::stdin().lock().lines() {
        let text = line.expect("input");
        assert!(text.len() % 2 == 0);
        let bytes: Vec<u8> = text.as_bytes().chunks_exact(2).map(|c| {
            let digit = |x: u8| (x as char).to_digit(16).expect("bad hex") as u8;
            digit(c[0]) * 16 + digit(c[1])
        }).collect();
        let mut input = bytes.as_slice();
        let (mods, channels, registries) = forge_wire::read_reply_body(&mut input).expect("corpus rejected");
        let mods = mods.iter().map(|v| hex(v.as_bytes())).collect::<Vec<_>>().join(",");
        let map = |values: &std::collections::BTreeMap<String, String>| values.iter()
            .map(|(k,v)| format!("{}={}", hex(k.as_bytes()), hex(v.as_bytes())))
            .collect::<Vec<_>>().join(",");
        println!("OK:{}|{}|{}|{}", mods, map(&channels), map(&registries), input.len());
    }
}
