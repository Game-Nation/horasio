//! Standalone CLI exercising the exact encoder integrated into the Feather overlay.
#[path = "overlay/forge_wire.rs"]
mod forge_wire;
use std::collections::BTreeMap;
use std::io::{self, BufRead};

fn varint(data: &[u8], at: &mut usize) -> Option<usize> {
    let mut value = 0usize;
    for n in 0..5 {
        let b = *data.get(*at)?; *at += 1;
        value |= ((b & 127) as usize) << (7 * n);
        if b & 128 == 0 { return Some(value); }
    }
    None
}
fn list(field: &str) -> Vec<String> {
    if field.is_empty() { Vec::new() } else { field.split(',').map(str::to_string).collect() }
}
fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.expect("stdin");
        let fields: Vec<_> = line.split('|').collect();
        assert_eq!(fields.len(), 3, "bad corpus line");
        let mods = list(fields[0]);
        let mut channels = BTreeMap::new();
        for entry in list(fields[1]) {
            let (key, value) = entry.split_once('=').expect("bad channel");
            assert!(channels.insert(key.to_owned(), value.to_owned()).is_none());
        }
        let registries = list(fields[2]);
        match forge_wire::mod_list(&mods, &channels, &registries) {
            Ok(frame) => {
                // Compare the actual Forge message body separately from the
                // custom wrapper; Forge's channel discriminator is outside it.
                let mut at = 0;
                let n = varint(&frame, &mut at).expect("channel length");
                assert_eq!(&frame[at..at+n], b"fml:handshake"); at += n;
                let n = varint(&frame, &mut at).expect("payload length");
                assert_eq!(n, frame.len() - at);
                assert_eq!(varint(&frame, &mut at), Some(1));
                print!("OK:");
                for b in &frame[at..] { print!("{:02x}", b); }
                println!();
            }
            Err("invalid Forge resource location") => println!("ERR:resource"),
            Err("Forge mod or marker too long") => println!("ERR:length"),
            Err(error) => panic!("unexpected Rust encoder error: {}", error),
        }
    }
}
