//! Oxi Ping Gate — the Rust front door of the hybrid server.
//!
//! Why this exists: on a Mohist hybrid the server-list ping goes through the
//! JVM (Netty + the hybrid's patched pipeline) and that path is the one
//! players see failing — the list shows the server down while the game is
//! fine. This gate takes the public port and answers the ping itself, in
//! Rust, in microseconds, without touching the JVM. Real game connections
//! (login state) are forwarded untouched to the backend, so mods and plugins
//! never notice it exists.
//!
//! Protocol 754 (1.16.5). One file, zero dependencies: VarInt, strings,
//! big-endian ints, and two socket copies. The handshake packet is parsed,
//! not guessed:
//!   next_state 1 (status)  -> answered here: JSON + ping echo
//!   next_state 2 (login)   -> raw forward: handshake bytes + splice
//!
//! Deployment: gate on the public port, backend moved to 127.0.0.1. The
//! players' pings stop hitting the JVM for good.

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Instant;

static ONLINE: AtomicUsize = AtomicUsize::new(0);

/// VarInt off the wire, byte by byte. None = clean EOF before any byte.
fn read_varint_stream(stream: &mut TcpStream) -> io::Result<Option<i32>> {
    let mut value: i32 = 0;
    let mut shift = 0u32;
    loop {
        let mut b = [0u8; 1];
        let n = stream.read(&mut b)?;
        if n == 0 {
            return Ok(None);
        }
        value |= ((b[0] & 0x7F) as i32) << shift;
        if b[0] & 0x80 == 0 {
            return Ok(Some(value));
        }
        shift += 7;
        if shift >= 35 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "varint too long"));
        }
    }
}

fn push_varint(out: &mut Vec<u8>, value: i32) {
    let mut v = value as u32;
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

/// One framed packet, kept whole: `raw` (to forward verbatim), plus the
/// decoded id and payload (to decide with).
struct Packet {
    raw: Vec<u8>,
    id: i32,
    payload: Vec<u8>,
}

fn read_packet(stream: &mut TcpStream) -> io::Result<Option<Packet>> {
    // None from the wire = the peer closed before a frame arrived; that is
    // an idle probe, not an error.
    let len = match read_varint_stream(stream)? {
        Some(v) => v,
        None => return Ok(None),
    };
    if len <= 0 || len > 2_097_151 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "bad frame length"));
    }
    let mut body = vec![0u8; len as usize];
    stream.read_exact(&mut body)?;

    // Frame = varint(len) + varint(id) + payload. Rebuild raw exactly as read.
    let mut raw = Vec::with_capacity(len as usize + 5);
    push_varint(&mut raw, len);
    raw.extend_from_slice(&body);

    let mut id: i32 = 0;
    let mut shift = 0u32;
    let mut p = 0usize;
    loop {
        let b = body[p];
        p += 1;
        id |= ((b & 0x7F) as i32) << shift;
        if b & 0x80 == 0 {
            break;
        }
        shift += 7;
    }
    Ok(Some(Packet { raw, id, payload: body[p..].to_vec() }))
}

/// Handshake payload, WITH the packet id already stripped by read_packet:
/// protocol VarInt, server address (string), port (u16 BE), next state
/// (VarInt). Returns (protocol, next_state). The address is skipped: the
/// gate does not route by hostname.
fn parse_handshake(payload: &[u8]) -> Option<(i32, i32)> {
    let mut p = 0usize;
    let mut varint_at = |p: &mut usize| -> Option<i32> {
        let mut value: i32 = 0;
        let mut shift = 0u32;
        loop {
            if *p >= payload.len() {
                return None;
            }
            let b = payload[*p];
            *p += 1;
            value |= ((b & 0x7F) as i32) << shift;
            if b & 0x80 == 0 {
                return Some(value);
            }
            shift += 7;
            if shift >= 35 {
                return None;
            }
        }
    };
    let protocol = varint_at(&mut p)?;
    // The address is a Minecraft string: VarInt length + UTF-8 bytes — NOT a
    // u16 prefix (this one was the bug that closed every connection).
    let addr_len = varint_at(&mut p)? as usize;
    if p + addr_len > payload.len() {
        return None;
    }
    p += addr_len;
    if p + 2 > payload.len() {
        return None;
    }
    let _port = u16::from_be_bytes([payload[p], payload[p + 1]]);
    p += 2;
    let next = varint_at(&mut p)?;
    Some((protocol, next))
}

/// `VarInt len` + `VarInt id` + body — the frame both directions speak.
fn frame(id: i32, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(body.len() + 10);
    let inner = body.len() + {
        let mut n = 1;
        let mut v = id as u32;
        while v >= 0x80 {
            v >>= 7;
            n += 1;
        }
        n
    };
    push_varint(&mut out, inner as i32);
    push_varint(&mut out, id);
    out.extend_from_slice(body);
    out
}

fn status_json(motd: &str, max: usize, protocol: i32) -> String {
    let online = ONLINE.load(Ordering::SeqCst);
    format!(
        "{{\"version\":{{\"name\":\"1.16.5\",\"protocol\":{}}},\"players\":{{\"max\":{},\"online\":{}}},\"description\":{{\"text\":\"{}\"}}}}",
        protocol, max, online, motd
    )
}

/// The status state, answered entirely here. 0x00 -> JSON, 0x01 -> echo.
/// The JVM is never involved; this is the whole point of the gate.
fn handle_status(stream: &mut TcpStream, motd: &str, max: usize, protocol: i32) -> io::Result<()> {
    loop {
        let pkt = match read_packet(stream)? {
            Some(p) => p,
            None => return Ok(()),
        };
        match pkt.id {
            0x00 => {
                let body = status_json(motd, max, protocol);
                stream.write_all(&frame(0x00, body.as_bytes()))?;
                stream.flush()?;
                eprintln!("[ping-gate] status answered ({} bytes)", body.len());
            }
            0x01 => {
                // Ping: echo the payload (8-byte long) unchanged.
                stream.write_all(&frame(0x01, &pkt.payload))?;
                stream.flush()?;
            }
            _ => return Ok(()), // anything else: not our state, close politely
        }
    }
}

/// A game connection: forward the handshake bytes untouched, then splice
/// both directions until either side closes. No parsing past this point —
/// the backend (Mohist or OxiMC) sees exactly what the client sent.
fn forward_game(client: TcpStream, backend_addr: &str, hs_raw: &[u8]) -> io::Result<()> {
    let mut backend = TcpStream::connect(backend_addr)?;
    backend.write_all(hs_raw)?;
    backend.flush()?;
    let mut client_r = client.try_clone()?;
    let mut client_w = client;
    let mut backend_r = backend.try_clone()?;

    // backend -> client on its own thread; client -> backend below. The
    // closure owns its end of the backend socket; joining it closes that
    // direction, and the copy below ends when the client goes away.
    let up = thread::spawn(move || {
        let _ = io::copy(&mut backend, &mut client_w);
    });
    let _ = io::copy(&mut client_r, &mut backend_r);
    let _ = up.join();
    Ok(())
}

fn handle_connection(mut stream: TcpStream, backend_addr: &str, motd: &str, max: usize) {
    static JUNK: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let _ = stream.set_nodelay(true);
    // A port scanner or flood that sends junk must not hold a thread for
    // ever: 30 s to produce a handshake, then the socket is gone.
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(30)));
    let first = match read_packet(&mut stream) {
        Ok(Some(p)) => p,
        Ok(None) => {
            let n = JUNK.fetch_add(1, Ordering::SeqCst) + 1;
            eprintln!("[ping-gate] conexiune fara date (peer a inchis inainte de handshake), nr={}", n);
            return;
        }
        Err(e) => {
            let n = JUNK.fetch_add(1, Ordering::SeqCst) + 1;
            eprintln!("[ping-gate] EROARE citire handshake nr={}: {} (kind={:?})", n, e, e.kind());
            return;
        }
    };
    if first.id != 0x00 {
        return; // no handshake, no service
    }
    let (protocol, next) = match parse_handshake(&first.payload) {
        Some(v) => v,
        None => {
            let hex: Vec<String> = first.payload.iter().take(24).map(|b| format!("{:02x}", b)).collect();
            eprintln!("[ping-gate] handshake unparsable ({} bytes body): {} (posibil PROXY protocol sau middleware)", first.payload.len(), hex.join(" "));
            return;
        }
    };
    match next {
        1 => {
            eprintln!("[ping-gate] status state, answering here (client protocol {})", protocol);
            let _ = handle_status(&mut stream, motd, max, protocol);
        }
        2 => {
            eprintln!("[ping-gate] login state, forwarding to {}", backend_addr);
            ONLINE.fetch_add(1, Ordering::SeqCst);
            let _ = forward_game(stream, backend_addr, &first.raw);
            ONLINE.fetch_sub(1, Ordering::SeqCst);
        }
        _ => eprintln!("[ping-gate] unknown next_state {} — closing", next),
    }
}

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let listen = args.get(1).cloned().unwrap_or_else(|| "0.0.0.0:25565".into());
    let backend = args.get(2).cloned().unwrap_or_else(|| "127.0.0.1:25565".into());
    let motd = args
        .get(3)
        .cloned()
        .unwrap_or_else(|| "OxiHybrid - Rust ping".into());
    let max: usize = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(100);

    let start = Instant::now();
    let listener = TcpListener::bind(&listen)?;
    println!(
        "[ping-gate] {} -> backend {} (bound in {} ms, no JVM)",
        listen,
        backend,
        start.elapsed().as_millis()
    );
    println!("[ping-gate] status pings answered in Rust; login connections forwarded raw");

    for conn in listener.incoming() {
        match conn {
            Ok(stream) => {
                let backend = backend.clone();
                let motd = motd.clone();
                thread::spawn(move || handle_connection(stream, &backend, &motd, max));
            }
            Err(e) => eprintln!("[ping-gate] accept failed: {}", e),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn varint_bytes(v: i32) -> Vec<u8> {
        let mut out = Vec::new();
        push_varint(&mut out, v);
        out
    }

    #[test]
    fn varint_known_encodings() {
        assert_eq!(varint_bytes(0), vec![0x00]);
        assert_eq!(varint_bytes(127), vec![0x7F]);
        assert_eq!(varint_bytes(128), vec![0x80, 0x01]);
        assert_eq!(varint_bytes(754), vec![0xF2, 0x05]);
    }

    #[test]
    fn handshake_login_parses() {
        // payload dupa id: protocol 754, "gate" (lungime VarInt!), port 25565,
        // next 2 (login)
        let mut p = Vec::new();
        p.extend_from_slice(&varint_bytes(754));
        let addr = b"gate";
        p.extend_from_slice(&varint_bytes(addr.len() as i32));
        p.extend_from_slice(addr);
        p.extend_from_slice(&25565u16.to_be_bytes());
        p.extend_from_slice(&varint_bytes(2));
        assert_eq!(parse_handshake(&p), Some((754, 2)));
    }

    #[test]
    fn handshake_status_parses() {
        let mut p = Vec::new();
        p.extend_from_slice(&varint_bytes(754));
        let addr = b"gate";
        p.extend_from_slice(&varint_bytes(addr.len() as i32));
        p.extend_from_slice(addr);
        p.extend_from_slice(&25565u16.to_be_bytes());
        p.extend_from_slice(&varint_bytes(1));
        assert_eq!(parse_handshake(&p), Some((754, 1)));
    }

    #[test]
    fn handshake_truncated_is_rejected() {
        assert_eq!(parse_handshake(&[]), None);
        assert_eq!(parse_handshake(&[0xF2]), None); // protocol truncated
        assert_eq!(parse_handshake(&[0xF2, 0x05]), None); // no address
    }

    #[test]
    fn frame_shapes_correctly() {
        let f = frame(0x00, b"{}");
        // inner len = 1 (id) + 2 (body) = 3
        assert_eq!(f, vec![0x03, 0x00, b'{', b'}']);
    }

    #[test]
    fn status_json_carries_protocol_and_counts() {
        let j = status_json("test", 100, 754);
        assert!(j.contains("\"protocol\":754"));
        assert!(status_json("test", 100, 765).contains("\"protocol\":765"));
        assert!(j.contains("\"max\":100"));
        assert!(j.contains("\"online\":0"));
        assert!(j.contains("\"text\":\"test\""));
    }
}
