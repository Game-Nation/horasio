//! End-to-end parity gate for mc-proxy.
//!
//! Oracle: an echo backend + a pattern client, all on loopback. The bytes
//! that come back through the proxy must equal the bytes sent, the echo
//! backend must have received exactly what the client sent, and the proxy
//! counters must agree with both. Loopback timings are printed as SYNTHETIC
//! (local, no host noise model) and make no claim about the live path.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant};

/// Echo server: read to EOF, write every byte back, count what it saw.
fn spawn_echo() -> (std::net::SocketAddr, std::sync::Arc<std::sync::atomic::AtomicU64>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind echo");
    let addr = listener.local_addr().expect("echo addr");
    let seen = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    let seen2 = std::sync::Arc::clone(&seen);
    thread::spawn(move || {
        for conn in listener.incoming() {
            let mut s = match conn {
                Ok(s) => s,
                Err(_) => break,
            };
            let seen = std::sync::Arc::clone(&seen2);
            thread::spawn(move || {
                let mut buf = [0u8; 4096];
                let mut total = 0u64;
                loop {
                    match s.read(&mut buf) {
                        Ok(0) => break,
                        Ok(n) => {
                            total += n as u64;
                            if s.write_all(&buf[..n]).is_err() {
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
                seen.fetch_add(total, Ordering::Relaxed);
                let _ = s.shutdown(std::net::Shutdown::Write);
            });
        }
    });
    (addr, seen)
}

fn pattern(n: usize) -> Vec<u8> {
    (0..n).map(|i| (i % 251) as u8).collect()
}

#[test]
fn proxy_roundtrip_byte_for_byte_and_counters() {
    let (backend_addr, backend_seen) = spawn_echo();
    let handle = mc_proxy::serve("127.0.0.1:0", &backend_addr.to_string())
        .expect("bind proxy");
    let proxy_addr = handle.local;

    // --- connection 1: 64 KiB in three writes, read back in full ---
    let payload = pattern(64 * 1024);
    let t0 = Instant::now();
    let mut c = TcpStream::connect(proxy_addr).expect("connect via proxy");
    c.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    c.write_all(&payload[..1000]).unwrap();
    c.write_all(&payload[1000..40_000]).unwrap();
    c.write_all(&payload[40_000..]).unwrap();
    // Rung-2 regression: with EOF-only counting, `up` stayed 0 while this
    // connection was alive (harvest showed up=1392 for 48 active bots).
    // Poll instead of sleeping once: the bytes must become visible BEFORE
    // the client closes, or the test fails the way the harvest did.
    let mut live_up = 0u64;
    for _ in 0..100 {
        live_up = handle.stats.up.load(Ordering::Relaxed);
        if live_up >= 1000 {
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    assert!(
        live_up >= 1000,
        "live connection bytes must be counted before EOF, got {}",
        live_up
    );
    c.shutdown(std::net::Shutdown::Write).unwrap();
    let mut back = Vec::new();
    c.read_to_end(&mut back).unwrap();
    let direct = t0.elapsed();
    assert_eq!(back, payload, "bytes through proxy must equal bytes sent");

    // --- connection 2: small, proves per-connection isolation ---
    let small = pattern(17);
    let mut c2 = TcpStream::connect(proxy_addr).expect("connect 2");
    c2.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    c2.write_all(&small).unwrap();
    c2.shutdown(std::net::Shutdown::Write).unwrap();
    let mut back2 = Vec::new();
    c2.read_to_end(&mut back2).unwrap();
    assert_eq!(back2, small);

    assert!(
        mc_proxy::wait_idle(&handle.stats, Duration::from_secs(5)),
        "pumps must finish after clients close"
    );

    // --- counters: proxy and backend must agree with the client ---
    let conns = handle.stats.conns.load(Ordering::Relaxed);
    let up = handle.stats.up.load(Ordering::Relaxed);
    let down = handle.stats.down.load(Ordering::Relaxed);
    let seen = backend_seen.load(Ordering::Relaxed);
    assert_eq!(conns, 2, "two connections through the proxy");
    assert_eq!(up, payload.len() as u64 + small.len() as u64, "up bytes");
    assert_eq!(down, up, "echo means down bytes == up bytes");
    assert_eq!(seen, up, "backend saw exactly what the client sent");
    assert_eq!(handle.stats.active.load(Ordering::Relaxed), 0, "idle");

    // SYNTHETIC loopback timing: one round trip of the full payload
    // through the pump. Not a live-path claim -- a sanity number only.
    let per_byte = direct.as_nanos() as f64 / (payload.len() * 2) as f64;
    println!(
        "SYNTHETIC loopback: {} KiB roundtrip through proxy in {:?} ({:.1} ns/byte)",
        payload.len() / 1024,
        direct,
        per_byte
    );
}

#[test]
fn proxy_backend_down_client_sees_eof_not_hang() {
    // Backend that refuses: bind a listener and drop it so the port is closed.
    let dead = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap()
    };
    let handle = mc_proxy::serve("127.0.0.1:0", &dead.to_string()).unwrap();
    let mut c = TcpStream::connect(handle.local).expect("connect");
    c.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let mut buf = [0u8; 16];
    // The proxy closes the client when the backend connect fails; the read
    // must return 0 (EOF) quickly instead of blocking until the timeout.
    let n = c.read(&mut buf).expect("read after backend refusal");
    assert_eq!(n, 0, "client must see EOF when backend is down");
    assert_eq!(handle.stats.active.load(Ordering::Relaxed), 0);
}
