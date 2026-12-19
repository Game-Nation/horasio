//! Transparent TCP proxy for the Minecraft server port.
//!
//! WILD rung 1 (turn 15): prototype + oracle parity, NOT on any live path.
//! The proxy forwards bytes unchanged in both directions and counts them.
//! Parity is byte-for-byte equality of what the client sent and what the
//! backend echoed, plus exact counter agreement -- the test in `tests/`
//! is the gate. No performance claim is made from loopback numbers; they
//! are printed, labeled synthetic, and exist only to show the pump works.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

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
    // into client_up. Each direction owns its half-close.
    let t_up = thread::spawn(move || pump(client, backend_stream, &up_stats.up));
    let t_down = thread::spawn(move || pump(backend_down, client_up, &down_stats.down));
    let _ = t_up.join();
    let _ = t_down.join();
    stats.active.fetch_sub(1, Ordering::Relaxed);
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
