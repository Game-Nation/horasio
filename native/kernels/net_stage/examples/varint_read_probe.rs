//! Probe the Rust decoder: one hex input per line, or `-` for empty.
use oxihybrid_net_stage::codec::{decode_varint, DecodeError};
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for line in io::stdin().lock().lines() {
        let line = line?;
        let text = if line == "-" { "" } else { line.as_str() };
        if text.len() % 2 != 0 || !text.is_ascii() {
            return Err("invalid hex".into());
        }
        let bytes = (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16))
            .collect::<Result<Vec<_>, _>>()?;
        let (result, consumed) = decode_varint(&bytes);
        match result {
            Ok(n) => println!("ok:{n}:{consumed}"),
            Err(DecodeError::Incomplete) => println!("incomplete:{consumed}"),
            Err(DecodeError::TooBig) => println!("too_big:{consumed}"),
        }
    }
    Ok(())
}
