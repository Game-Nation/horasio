//! JSON-free line protocol for the real PacketBuffer oracle; not a JNI test.
use std::io::{self, BufRead};
use std::fmt::Write;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for line in io::stdin().lock().lines() {
        let line = line?;
        let words: Vec<i64> = if line.trim() == "-" { Vec::new() } else {
            line.split_whitespace().map(|s| u64::from_str_radix(s, 16).map(|v| v as i64))
                .collect::<Result<_, _>>()?
        };
        if words.len() > 8192 { return Err("too many words".into()); }
        let mut frame = Vec::with_capacity(words.len() * 8 + 5);
        let mut n = words.len() as u32;
        while n & !127 != 0 { frame.push(((n & 127) | 128) as u8); n >>= 7; }
        frame.push(n as u8);
        let start = frame.len();
        frame.resize(start + words.len() * 8, 0);
        oxihybrid_packet_zlib::encode_words_be(&words, &mut frame[start..]).ok_or("short output")?;
        let mut hex = String::with_capacity(frame.len() * 2);
        for b in frame { write!(&mut hex, "{b:02x}")?; }
        println!("{hex}");
    }
    Ok(())
}
