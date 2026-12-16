//! Probe the existing net_stage VarInt encoder, one signed integer per line.
use std::fmt::Write;
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for line in io::stdin().lock().lines() {
        let n: i32 = line?.trim().parse()?;
        let mut bytes = [0u8; 5];
        let len = oxihybrid_net_stage::encode_varint(&mut bytes, 0, n);
        let mut output = String::new();
        for b in &bytes[..len] { write!(&mut output, "{b:02x}")?; }
        println!("{output}");
    }
    Ok(())
}
