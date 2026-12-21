//! Compression termination -- WILD rung 3: the front OWNS the compression
//! layer so the backend can run with `network-compression-threshold=-1`.
//!
//! WHY THIS IS AN OFFLOAD AND NOT A FORWARD
//! ----------------------------------------
//! Rung 2 proved pure forwarding does not pay (turn 16: +1.43 ms median,
//! unresolved from zero). The only CPU a 1:1 front can take off the Java
//! server is work the server would otherwise do itself: here, the Netty
//! compression codec (deflate on every outgoing packet, inflate on every
//! incoming one) moves to this process and the JVM stops touching it.
//!
//! The codec itself is NOT written from scratch (owner rule: take from other
//! projects): it is `flate2` with the `zlib-rs` backend -- the SAME crate
//! `native/kernels/packet_zlib` already ships, chosen there because Horizon
//! uses it for the identical job. What is new here is only the wiring: the
//! vanilla 1.16 framing rules around it.
//!
//! WIRE RULES IMPLEMENTED (1.16, verified against loadbot traces and
//! minecraft-data pc/1.16/protocol.json):
//!   frame            = varint(payload_len) + payload
//!   before set_compression, or packet < threshold:
//!       payload      = varint(0) + packet
//!   after set_compression, packet >= threshold:
//!       payload      = varint(uncompressed_len) + zlib(packet)
//!   set_compression = raw frame [0x03, varint(threshold)], sent BEFORE the
//!                     compression layer starts; this proxy INJECTS it toward
//!                     the client when the backend runs uncompressed.
//!
//! The backend must run with `network-compression-threshold=-1`; otherwise it
//! compresses toward the proxy and this mode would double-compress. The
//! A/B workflow (owner-mods `proxy_compress=true`) sets exactly that.

use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, AtomicU64};

use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;

/// Read one Minecraft varint: (value, bytes consumed). None = incomplete.
pub fn read_varint(buf: &[u8]) -> Option<(u32, usize)> {
    let mut val: u32 = 0;
    for i in 0..5 {
        let b = *buf.get(i)?;
        val |= ((b & 0x7F) as u32) << (7 * i);
        if b & 0x80 == 0 {
            return Some((val, i + 1));
        }
    }
    None
}

/// Append a varint to `out`.
pub fn write_varint(out: &mut Vec<u8>, mut v: u32) {
    loop {
        let mut b = (v & 0x7F) as u8;
        v >>= 7;
        if v != 0 {
            b |= 0x80;
        }
        out.push(b);
        if v == 0 {
            break;
        }
    }
}

/// If `buf` starts with a complete frame, return
/// (payload_start, payload_len, total_frame_len).
pub fn peek_frame(buf: &[u8]) -> Option<(usize, usize, usize)> {
    let (plen, vlen) = read_varint(buf)?;
    let total = vlen + plen as usize;
    if buf.len() >= total {
        Some((vlen, plen as usize, total))
    } else {
        None
    }
}

/// Wrap a payload into a frame: varint(len) + payload.
pub fn wrap_frame(payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(5 + payload.len());
    write_varint(&mut out, payload.len() as u32);
    out.extend_from_slice(payload);
    out
}

/// Compression-layer payload for one packet (see wire rules above).
pub fn encode_payload(packet: &[u8], threshold: u32) -> Vec<u8> {
    if (packet.len() as u32) < threshold {
        let mut out = Vec::with_capacity(5 + packet.len());
        write_varint(&mut out, 0);
        out.extend_from_slice(packet);
        out
    } else {
        let mut enc = ZlibEncoder::new(Vec::new(), Compression::fast());
        let _ = enc.write_all(packet);
        let deflated = enc.finish().unwrap_or_default();
        let mut out = Vec::with_capacity(5 + deflated.len());
        write_varint(&mut out, packet.len() as u32);
        out.extend_from_slice(&deflated);
        out
    }
}

/// Inverse of [`encode_payload`]. None = corrupt stream; the caller drops
/// the connection rather than forwarding bytes it cannot trust.
pub fn decode_payload(payload: &[u8]) -> Option<Vec<u8>> {
    let (orig, n) = read_varint(payload)?;
    if orig == 0 {
        return Some(payload[n..].to_vec());
    }
    let mut out = Vec::with_capacity(orig as usize);
    let mut dec = ZlibDecoder::new(&payload[n..]);
    dec.read_to_end(&mut out).ok()?;
    if out.len() != orig as usize {
        return None;
    }
    Some(out)
}

/// The injected set_compression packet, as a RAW frame (pid 0x03).
pub fn set_compression_frame(threshold: u32) -> Vec<u8> {
    let mut payload = Vec::with_capacity(6);
    payload.push(0x03);
    write_varint(&mut payload, threshold);
    wrap_frame(&payload)
}

/// Per-connection state shared by the two terminating pumps.
pub struct Term {
    pub threshold: u32,
    /// handshake declared next-state = login (2): this connection may be
    /// given a set_compression. Status connections stay raw end to end.
    pub login: AtomicBool,
    /// login_start seen going up: every later frame uses the compression layer.
    pub active: AtomicBool,
    /// set_compression already injected toward the client (down side only).
    pub injected: AtomicBool,
    /// payloads that passed through the compressor (both directions).
    pub terminated: AtomicU64,
}

impl Term {
    pub fn new(threshold: u32) -> Self {
        Term {
            threshold,
            login: AtomicBool::new(false),
            active: AtomicBool::new(false),
            injected: AtomicBool::new(false),
            terminated: AtomicU64::new(0),
        }
    }
}

/// nextState of a handshake payload (pid 0x00), or None if it is not one.
/// 1 = status, 2 = login.
pub fn handshake_next_state(payload: &[u8]) -> Option<u32> {
    if payload.first() != Some(&0x00) {
        return None;
    }
    let mut i = 1;
    let (_, n) = read_varint(payload.get(i..)?)?;
    i += n; // protocol version
    let (alen, n) = read_varint(payload.get(i..)?)?;
    i += n + alen as usize; // server address
    if i + 2 > payload.len() {
        return None;
    }
    i += 2; // port
    let (state, _) = read_varint(payload.get(i..)?)?;
    Some(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packet(n: usize) -> Vec<u8> {
        (0..n).map(|i| (i % 251) as u8).collect()
    }

    #[test]
    fn varint_roundtrip() {
        for v in [0u32, 1, 127, 128, 255, 300, 256, 65535, 2_000_000_000] {
            let mut b = Vec::new();
            write_varint(&mut b, v);
            let (got, n) = read_varint(&b).expect("complete");
            assert_eq!(got, v);
            assert_eq!(n, b.len());
        }
    }

    #[test]
    fn encode_decode_around_threshold() {
        let threshold = 256u32;
        for n in [0usize, 1, 255, 256, 1024, 64 * 1024] {
            let p = packet(n.max(1));
            let payload = encode_payload(&p, threshold);
            let back = decode_payload(&payload).expect("decode");
            assert_eq!(back, p, "n={}", n);
            // below threshold must be the raw marker form
            let (marker, _) = read_varint(&payload).unwrap();
            if n < threshold as usize {
                assert_eq!(marker, 0, "n={} expected raw marker", n);
            } else {
                assert_eq!(marker, n as u32, "n={} expected orig len", n);
            }
        }
    }

    #[test]
    fn decode_rejects_truncated_stream() {
        let p = packet(1000);
        let mut payload = encode_payload(&p, 256);
        payload.truncate(payload.len() / 2);
        assert!(decode_payload(&payload).is_none());
    }

    #[test]
    fn set_compression_frame_shape() {
        let f = set_compression_frame(256);
        let (start, plen, total) = peek_frame(&f).expect("frame");
        assert_eq!(total, f.len());
        let payload = &f[start..start + plen];
        assert_eq!(payload[0], 0x03);
        let (t, _) = read_varint(&payload[1..]).unwrap();
        assert_eq!(t, 256);
    }

    #[test]
    fn handshake_states() {
        // pid 0x00, proto 754, addr "localhost", port 25565, state 2
        let mut hs = vec![0x00];
        write_varint(&mut hs, 754);
        write_varint(&mut hs, 9);
        hs.extend_from_slice(b"localhost");
        hs.extend_from_slice(&[0x63, 0xDD]); // 25565
        write_varint(&mut hs, 2);
        assert_eq!(handshake_next_state(&hs), Some(2));
        // state 1 = status
        let mut st = hs.clone();
        let last = st.pop().unwrap();
        assert_eq!(last, 2);
        write_varint(&mut st, 1);
        assert_eq!(handshake_next_state(&st), Some(1));
        assert_eq!(handshake_next_state(&[0x01, 0x02]), None);
    }
}
