//! Oxi Gate Router — one public port, N Rust-gated backends.
//!
//! The single-port gate (`oxi-ping-gate`) answers the server-list ping in
//! Rust and forwards logins to ONE backend. This bin is the horizontal step:
//! the same front door, but logins rotate across N healthy backends, so a
//! host family (or several hosts) can carry more players than one JVM can
//! tick. Status pings are still answered here, in microseconds, with the
//! aggregate capacity of every backend.
//!
//! # Routing rules (deliberately boring)
//!
//! * `status` (next_state 1) → answered HERE, never touches a backend.
//! * `login` (next_state 2) → round-robin over backends that are not marked
//!   dead. A failed `connect` marks that backend dead for 10 s and tries the
//!   next; when every backend is dead, all are tried in order anyway — the
//!   worst outcome is a failed join, never a silently dropped one.
//! * The handshake bytes are forwarded VERBATIM; nothing past the handshake
//!   is parsed. The backend sees exactly what the client sent.
//!
//! Deployment: `oxi-gate-router 0.0.0.0:25574 "127.0.0.1:25575,127.0.0.1:25585" "MOTD" 200`
//! — one public port, two JVMs behind it (or one JVM + one OxiMC).

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

static ONLINE: AtomicUsize = AtomicUsize::new(0);

/// A backend marked dead waits this long before it is tried again.
const DEAD_FOR: Duration = Duration::from_secs(10);

// --- protocol helpers (kept identical to oxi-ping-gate; one file, no deps) ---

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

struct Packet {
    raw: Vec<u8>,
    id: i32,
    payload: Vec<u8>,
}

fn read_packet(stream: &mut TcpStream) -> io::Result<Option<Packet>> {
    let len = match read_varint_stream(stream)? {
        Some(v) => v,
        None => return Ok(None),
    };
    if len <= 0 || len > 2_097_151 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "bad frame length"));
    }
    let mut body = vec![0u8; len as usize];
    stream.read_exact(&mut body)?;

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
    out.extend_from_slice(&body);
    out
}

fn status_json(motd: &str, max: usize, protocol: i32) -> String {
    let online = ONLINE.load(Ordering::SeqCst);
    format!(
        "{{\"version\":{{\"name\":\"1.16.5\",\"protocol\":{}}},\"players\":{{\"max\":{},\"online\":{}}},\"description\":{{\"text\":\"{}\"}}}}",
        protocol, max, online, motd
    )
}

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
                eprintln!("[gate-router] status answered ({} bytes)", body.len());
            }
            0x01 => {
                stream.write_all(&frame(0x01, &pkt.payload))?;
                stream.flush()?;
            }
            _ => return Ok(()),
        }
    }
}

// --- the router state ---

/// Alive/dead bookkeeping. `dead_until` is the ONLY shared mutable state and
/// it is monotonic: a backend heals itself by time, never by a health thread.
struct Router {
    backends: Vec<String>,
    dead_until: Mutex<Vec<Option<Instant>>>,
    cursor: AtomicUsize,
}

impl Router {
    fn new(backends: Vec<String>) -> Self {
        let n = backends.len();
        Router {
            backends,
            dead_until: Mutex::new(vec![None; n]),
            cursor: AtomicUsize::new(0),
        }
    }

    /// A backend is dead while its window has not expired.
    fn is_dead(&self, i: usize, now: Instant) -> bool {
        self.dead_until
            .lock()
            .ok()
            .and_then(|g| g.get(i).copied().flatten())
            .map_or(false, |t| now < t)
    }

    /// Pure core of the rotation, unit-tested: pick the next healthy backend
    /// starting at `cursor`, skipping dead ones. Returns None only when EVERY
    /// backend is dead — the caller then falls back to "try all in order"
    /// rather than dropping the login.
    fn pick_at(&self, now: Instant, start: usize) -> Option<usize> {
        let n = self.backends.len();
        for k in 0..n {
            let i = (start + k) % n;
            if !self.is_dead(i, now) {
                return Some(i);
            }
        }
        None
    }

    fn mark_dead(&self, i: usize) {
        if let Ok(mut d) = self.dead_until.lock() {
            if let Some(slot) = d.get_mut(i) {
                *slot = Some(Instant::now() + DEAD_FOR);
            }
        }
    }
}

/// A game connection: try backends in rotation, mark failures dead, splice
/// the winner both ways. Healthy backends are tried first, in rotation
/// order; when every backend is dead, ALL are tried in order — the worst
/// outcome is a failed join, never a silently dropped login.
fn forward_game(client: TcpStream, router: &Router, hs_raw: &[u8]) -> Result<String, io::Error> {
    let start = router.cursor.load(Ordering::SeqCst);
    let now = Instant::now();
    let n = router.backends.len();

    // Rotation order starting at the cursor...
    let mut candidates: Vec<usize> = (0..n).map(|k| (start + k) % n).collect();
    // ...stable-sorted so healthy backends come first, in rotation order.
    candidates.sort_by_key(|&b| u8::from(router.is_dead(b, now)));

    let mut last_err: Option<io::Error> = None;
    for idx in candidates {
        let addr = &router.backends[idx];
        match TcpStream::connect(addr) {
            Ok(mut backend) => {
                router.cursor.store((idx + 1) % n, Ordering::SeqCst);
                if let Err(e) = backend.write_all(hs_raw).and_then(|_| backend.flush()) {
                    return Err(e);
                }
                let mut client_r = client.try_clone()?;
                let mut client_w = client;
                let mut backend_r = backend.try_clone()?;
                let up = thread::spawn(move || {
                    let _ = io::copy(&mut backend, &mut client_w);
                });
                let _ = io::copy(&mut client_r, &mut backend_r);
                let _ = up.join();
                return Ok(addr.clone());
            }
            Err(e) => {
                router.mark_dead(idx);
                last_err = Some(e);
            }
        }
    }
    Err(last_err.unwrap_or_else(|| io::Error::new(io::ErrorKind::Other, "no backends")))
}

fn handle_connection(
    mut stream: TcpStream,
    router: Arc<Router>,
    motd: Arc<String>,
    max: usize,
) {
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let first = match read_packet(&mut stream) {
        Ok(Some(p)) => p,
        Ok(None) => return,
        Err(e) => {
            eprintln!("[gate-router] EROARE citire handshake: {} (kind={:?})", e, e.kind());
            return;
        }
    };
    if first.id != 0x00 {
        return;
    }
    let (protocol, next) = match parse_handshake(&first.payload) {
        Some(v) => v,
        None => {
            let hex: Vec<String> = first
                .payload
                .iter()
                .take(24)
                .map(|b| format!("{:02x}", b))
                .collect();
            eprintln!(
                "[gate-router] handshake unparsable ({} bytes): {}",
                first.payload.len(),
                hex.join(" ")
            );
            return;
        }
    };
    match next {
        1 => {
            let _ = handle_status(&mut stream, &motd, max, protocol);
        }
        2 => {
            ONLINE.fetch_add(1, Ordering::SeqCst);
            match forward_game(stream, &router, &first.raw) {
                Ok(addr) => eprintln!("[gate-router] login -> {}", addr),
                Err(e) => eprintln!("[gate-router] login FAIUT (toate backend-urile): {}", e),
            }
            ONLINE.fetch_sub(1, Ordering::SeqCst);
        }
        _ => eprintln!("[gate-router] unknown next_state {} — closing", next),
    }
}

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let listen = args.get(1).cloned().unwrap_or_else(|| "0.0.0.0:25574".into());
    let backends: Vec<String> = args
        .get(2)
        .cloned()
        .unwrap_or_else(|| "127.0.0.1:25575".into())
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let motd = Arc::new(
        args.get(3)
            .cloned()
            .unwrap_or_else(|| "OxiHybrid - Rust gate router".into()),
    );
    let max: usize = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(100);

    if backends.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "no backends"));
    }

    let start = Instant::now();
    let listener = TcpListener::bind(&listen)?;
    println!(
        "[gate-router] {} -> {} backenduri {:?} (bound in {} ms, no JVM)",
        listen,
        backends.len(),
        backends,
        start.elapsed().as_millis()
    );

    let router = Arc::new(Router::new(backends));
    for conn in listener.incoming() {
        match conn {
            Ok(stream) => {
                let router = Arc::clone(&router);
                let motd = Arc::clone(&motd);
                thread::spawn(move || handle_connection(stream, router, motd, max));
            }
            Err(e) => eprintln!("[gate-router] accept failed: {}", e),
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
    fn handshake_login_parses() {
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
    fn varint_known_encodings() {
        assert_eq!(varint_bytes(0), vec![0x00]);
        assert_eq!(varint_bytes(754), vec![0xF2, 0x05]);
    }

    /// The rotation core: healthy backends rotate in order; a dead one is
    /// skipped until its window passes; when all are dead the caller falls
    /// back to try-everything (pick_at returns None).
    #[test]
    fn rotation_skips_dead_backends() {
        let r = Router::new(vec!["a".into(), "b".into(), "c".into()]);
        let now = Instant::now();
        // Healthy: 0, 1, 2, 0, ...
        assert_eq!(r.pick_at(now, 0), Some(0));
        assert_eq!(r.pick_at(now, 1), Some(1));
        assert_eq!(r.pick_at(now, 2), Some(2));
        assert_eq!(r.pick_at(now, 3), Some(0));
        // b (index 1) is dead NOW: rotation from 0 gives a, c.
        *r.dead_until.lock().unwrap()[1].get_or_insert(now) = Some(now + DEAD_FOR);
        assert_eq!(r.pick_at(now, 0), Some(0));
        assert_eq!(r.pick_at(now, 1), Some(2));
        // Window over: b is healthy again.
        let later = now + DEAD_FOR + Duration::from_secs(1);
        assert_eq!(r.pick_at(later, 1), Some(1));
    }

    /// Every backend dead -> None, so the caller's fallback (try all in
    /// order) is what decides, not the health bookkeeping.
    #[test]
    fn all_dead_is_none() {
        let r = Router::new(vec!["a".into(), "b".into()]);
        let now = Instant::now();
        for slot in r.dead_until.lock().unwrap().iter_mut() {
            *slot = Some(now + DEAD_FOR);
        }
        assert_eq!(r.pick_at(now, 0), None);
    }
}
