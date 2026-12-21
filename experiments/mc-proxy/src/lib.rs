//! Transparent TCP proxy for the Minecraft server port.
//!
//! WILD rung 1 (turn 15): prototype + oracle parity, NOT on any live path.
//! The proxy forwards bytes unchanged in both directions and counts them.
//! Parity is byte-for-byte equality of what the client sent and what the
//! backend echoed, plus exact counter agreement -- the test in `tests/`
//! is the gate. No performance claim is made from loopback numbers; they
//! are printed, labeled synthetic, and exist only to show the pump works.

pub mod compress;

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use compress::Term;

/// Counters shared by every pump thread. All operations are Relaxed: the
/// numbers are reporting, not synchronisation.
#[derive(Default)]
pub struct Stats {
    /// connections accepted
    pub conns: AtomicU64,
    /// connections currently pumping (accepted minus finished)
    pub active: AtomicU64,
    /// bytes client -> backend
    pub up: AtomicU64,
    /// bytes backend -> client
    pub down: AtomicU64,
}

pub struct Handle {
    pub stats: Arc<Stats>,
    /// actual bound address (ephemeral ports in tests)
    pub local: std::net::SocketAddr,
}

const BUF: usize = 16 * 384;

/// Read `src` to EOF, writing every byte to `dst`; return bytes moved.
///
/// The counter is incremented PER CHUNK, not at EOF: rung 2 harvested
/// `up=1392` while 48 connections were still alive, because a pump that
/// only counts on close reports nothing for the traffic that matters.
fn pump(mut src: TcpStream, mut dst: TcpStream, counter: &AtomicU64) -> u64 {
    let mut buf = [0u8; BUF];
    let mut total: u64 = 0;
    loop {
        match src.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                if dst.write_all(&buf[..n]).is_err() {
                    break;
                }
                total += n as u64;
                counter.fetch_add(n as u64, Ordering::Relaxed);
            }
            Err(_) => break,
        }
    }
    // Half-close the destination so the peer sees EOF, matching what a
    // direct connection would see when one side stops writing.
    let _ = dst.shutdown(Shutdown::Write);
    total
}

fn handle(client: TcpStream, backend: &str, stats: Arc<Stats>) {
    handle_with(client, backend, stats, None)
}

fn handle_with(client: TcpStream, backend: &str, stats: Arc<Stats>, term: Option<Arc<Term>>) {
    stats.conns.fetch_add(1, Ordering::Relaxed);
    stats.active.fetch_add(1, Ordering::Relaxed);

    let backend_stream = match TcpStream::connect(backend) {
        Ok(s) => s,
        Err(_) => {
            stats.active.fetch_sub(1, Ordering::Relaxed);
            return;
        }
    };
    let _ = client.set_nodelay(true);
    let _ = backend_stream.set_nodelay(true);

    let client_up = match client.try_clone() {
        Ok(s) => s,
        Err(_) => {
            stats.active.fetch_sub(1, Ordering::Relaxed);
            return;
        }
    };
    let backend_down = match backend_stream.try_clone() {
        Ok(s) => s,
        Err(_) => {
            stats.active.fetch_sub(1, Ordering::Relaxed);
            return;
        }
    };

    let up_stats = Arc::clone(&stats);
    let down_stats = Arc::clone(&stats);
    // client -> backend pumps into backend_stream; backend -> client pumps
    // into client_up. Each direction owns its half-close. Terminating mode
    // swaps the raw byte pumps for framing-aware ones (rung 3 offload).
    match term {
        None => {
            let t_up = thread::spawn(move || pump(client, backend_stream, &up_stats.up));
            let t_down = thread::spawn(move || pump(backend_down, client_up, &down_stats.down));
            let _ = t_up.join();
            let _ = t_down.join();
        }
        Some(t) => {
            let t2 = Arc::clone(&t);
            let t_up = thread::spawn(move || pump_up_term(client, backend_stream, &t2, &up_stats.up));
            let t_down =
                thread::spawn(move || pump_down_term(backend_down, client_up, &t, &down_stats.down));
            let _ = t_up.join();
            let _ = t_down.join();
        }
    }
    stats.active.fetch_sub(1, Ordering::Relaxed);
}

/// Read one complete frame from `src` into `buf` (accumulating across reads).
/// Returns (payload_start, payload_len, frame_bytes) with the frame drained.
fn next_frame(src: &mut TcpStream, buf: &mut Vec<u8>) -> Option<(usize, usize, Vec<u8>)> {
    let mut chunk = [0u8; BUF];
    loop {
        if let Some((start, plen, total)) = compress::peek_frame(buf) {
            let frame = buf.drain(..total).collect::<Vec<u8>>();
            return Some((start, plen, frame));
        }
        match src.read(&mut chunk) {
            Ok(0) => return None,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(_) => return None,
        }
    }
}

/// Up stream in terminating mode: handshake and login_start go raw; every
/// later frame arrives compression-framed from the client and is inflated
/// before it reaches the uncompressed backend.
fn pump_up_term(mut src: TcpStream, mut dst: TcpStream, term: &Term, counter: &AtomicU64) {
    let mut buf: Vec<u8> = Vec::new();
    let mut saw_handshake = false;
    while let Some((start, plen, frame)) = next_frame(&mut src, &mut buf) {
        let payload = &frame[start..start + plen];
        if !term.active.load(Ordering::Relaxed) {
            if !saw_handshake {
                if compress::handshake_next_state(payload) == Some(2) {
                    term.login.store(true, Ordering::Relaxed);
                }
                saw_handshake = true;
            } else if term.login.load(Ordering::Relaxed) && payload.first() == Some(&0x00) {
                // login_start: arm compression BEFORE forwarding, so the down
                // side injects set_compression ahead of the backend's reply.
                term.active.store(true, Ordering::Relaxed);
            }
            if dst.write_all(&frame).is_err() {
                break;
            }
            counter.fetch_add(frame.len() as u64, Ordering::Relaxed);
        } else {
            let packet = match compress::decode_payload(payload) {
                Some(p) => p,
                None => break, // corrupt: drop rather than forward garbage
            };
            let out = compress::wrap_frame(&packet);
            if dst.write_all(&out).is_err() {
                break;
            }
            counter.fetch_add(out.len() as u64, Ordering::Relaxed);
            term.terminated.fetch_add(1, Ordering::Relaxed);
        }
    }
    let _ = dst.shutdown(Shutdown::Write);
}

/// Down stream in terminating mode: the backend speaks raw (its
/// network-compression-threshold is -1). For login connections the proxy
/// injects set_compression once, then compresses every payload toward the
/// client. Status connections stay raw end to end.
fn pump_down_term(mut src: TcpStream, mut dst: TcpStream, term: &Term, counter: &AtomicU64) {
    let mut buf: Vec<u8> = Vec::new();
    while let Some((start, plen, frame)) = next_frame(&mut src, &mut buf) {
        if !term.login.load(Ordering::Relaxed) {
            // status (or handshake not yet seen): transparent passthrough
            if dst.write_all(&frame).is_err() {
                break;
            }
            counter.fetch_add(frame.len() as u64, Ordering::Relaxed);
            continue;
        }
        if !term.injected.swap(true, Ordering::Relaxed) {
            let inj = compress::set_compression_frame(term.threshold);
            if dst.write_all(&inj).is_err() {
                break;
            }
            counter.fetch_add(inj.len() as u64, Ordering::Relaxed);
        }
        let payload = &frame[start..start + plen];
        let out_payload = compress::encode_payload(payload, term.threshold);
        let out = compress::wrap_frame(&out_payload);
        if dst.write_all(&out).is_err() {
            break;
        }
        counter.fetch_add(out.len() as u64, Ordering::Relaxed);
        term.terminated.fetch_add(1, Ordering::Relaxed);
    }
    let _ = dst.shutdown(Shutdown::Write);
}

/// Bind `listen`, forward every connection to `backend`, return the handle
/// with live counters. The accept loop runs on the calling thread's spawned
/// worker and lives until the process exits (tests drive it in-process).
pub fn serve(listen: &str, backend: &str) -> std::io::Result<Handle> {
    let listener = TcpListener::bind(listen)?;
    let local = listener.local_addr()?;
    let stats = Arc::new(Stats::default());
    let backend = backend.to_string();
    let accept_stats = Arc::clone(&stats);
    thread::spawn(move || {
        for conn in listener.incoming() {
            match conn {
                Ok(stream) => {
                    let s = Arc::clone(&accept_stats);
                    let b = backend.clone();
                    thread::spawn(move || handle(stream, &b, s));
                }
                Err(_) => break,
            }
        }
    });
    Ok(Handle { stats, local })
}

/// Bind `listen`, forward every connection to `backend` with COMPRESSION
/// TERMINATION (rung 3): the proxy injects set_compression toward clients,
/// compresses with zlib-rs in both directions, and the backend must run
/// `network-compression-threshold=-1`. Same handle/stats contract as
/// [`serve`]; transparent mode is untouched.
pub fn serve_terminating(
    listen: &str,
    backend: &str,
    threshold: u32,
) -> std::io::Result<Handle> {
    let listener = TcpListener::bind(listen)?;
    let local = listener.local_addr()?;
    let stats = Arc::new(Stats::default());
    let backend = backend.to_string();
    let accept_stats = Arc::clone(&stats);
    thread::spawn(move || {
        for conn in listener.incoming() {
            match conn {
                Ok(stream) => {
                    let s = Arc::clone(&accept_stats);
                    let b = backend.clone();
                    let term = Arc::new(Term::new(threshold));
                    thread::spawn(move || handle_with(stream, &b, s, Some(term)));
                }
                Err(_) => break,
            }
        }
    });
    Ok(Handle { stats, local })
}

/// Wait until `active` drops to 0 (tests use it after closing a client).
pub fn wait_idle(stats: &Stats, timeout: Duration) -> bool {
    let steps = timeout.as_millis() / 10;
    for _ in 0..steps {
        if stats.active.load(Ordering::Relaxed) == 0 {
            return true;
        }
        thread::sleep(Duration::from_millis(10));
    }
    stats.active.load(Ordering::Relaxed) == 0
}
