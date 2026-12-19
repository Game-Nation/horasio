//! Rung-3 oracle: compression TERMINATION, end to end on loopback.
//!
//! The backend here plays the role of a server started with
//! `network-compression-threshold=-1`: it speaks raw varint frames only.
//! The client plays a vanilla client: it must receive an injected
//! set_compression, then speak the compression layer in both directions.
//!
//! What must hold, byte for byte:
//!   1. the client's first down frame is RAW set_compression(threshold);
//!   2. the backend's login_success arrives at the client COMPRESSED
//!      (proving the proxy owns the layer the backend refused);
//!   3. a below-threshold packet travels the marker-0 form and survives;
//!   4. an above-threshold packet travels zlib form and survives;
//!   5. the backend saw exactly the raw packets the client composed --
//!      inflate-at-the-proxy equals compose-at-the-client;
//!   6. a status connection stays raw end to end (no injection).

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

use mc_proxy::compress::{decode_payload, encode_payload, peek_frame, write_varint};

/// Minimal framed reader over a TcpStream (test-side, mirrors the proxy's).
struct Frames {
    stream: TcpStream,
    buf: Vec<u8>,
}

impl Frames {
    fn new(stream: TcpStream) -> Self {
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        Frames {
            stream,
            buf: Vec::new(),
        }
    }

    fn next_payload(&mut self) -> Option<Vec<u8>> {
        let mut chunk = [0u8; 4096];
        loop {
            if let Some((start, plen, total)) = peek_frame(&self.buf) {
                let frame: Vec<u8> = self.buf.drain(..total).collect();
                return Some(frame[start..start + plen].to_vec());
            }
            match self.stream.read(&mut chunk) {
                Ok(0) => return None,
                Ok(n) => self.buf.extend_from_slice(&chunk[..n]),
                Err(_) => return None,
            }
        }
    }

    fn send_payload(&mut self, payload: &[u8]) {
        let frame = mc_proxy::compress::wrap_frame(payload);
        self.stream.write_all(&frame).expect("client write");
    }
}

fn varint_bytes(v: u32) -> Vec<u8> {
    let mut b = Vec::new();
    write_varint(&mut b, v);
    b
}

fn mc_string(s: &str) -> Vec<u8> {
    let mut out = varint_bytes(s.len() as u32);
    out.extend_from_slice(s.as_bytes());
    out
}

fn handshake(next_state: u32) -> Vec<u8> {
    let mut p = vec![0x00]; // pid: handshake
    p.extend(varint_bytes(754));
    p.extend(mc_string("localhost"));
    p.extend_from_slice(&[0x63, 0xDD]); // port 25565
    p.extend(varint_bytes(next_state));
    p
}

fn login_start(name: &str) -> Vec<u8> {
    let mut p = vec![0x00]; // pid: login start
    p.extend(mc_string(name));
    p
}

fn login_success(name: &str) -> Vec<u8> {
    let mut p = vec![0x02]; // pid: login success
    p.extend(mc_string("00000000-0000-0000-0000-000000000000"));
    p.extend(mc_string(name));
    p
}

/// Raw backend (threshold=-1): records every payload; answers login_start
/// with login_success; echoes everything else back as a raw frame.
fn spawn_raw_backend() -> (
    std::net::SocketAddr,
    std::sync::Arc<std::sync::Mutex<Vec<Vec<u8>>>>,
) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind backend");
    let addr = listener.local_addr().expect("backend addr");
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::<Vec<u8>>::new()));
    let seen2 = std::sync::Arc::clone(&seen);
    thread::spawn(move || {
        for conn in listener.incoming() {
            let mut s = match conn {
                Ok(s) => s,
                Err(_) => break,
            };
            let seen = std::sync::Arc::clone(&seen2);
            thread::spawn(move || {
                let mut buf: Vec<u8> = Vec::new();
                let mut chunk = [0u8; 4096];
                let mut frame_idx = 0usize;
                let mut is_login = false;
                loop {
                    let payload = loop {
                        if let Some((start, plen, total)) = peek_frame(&buf) {
                            let frame: Vec<u8> = buf.drain(..total).collect();
                            break frame[start..start + plen].to_vec();
                        }
                        match s.read(&mut chunk) {
                            Ok(0) => return,
                            Ok(n) => buf.extend_from_slice(&chunk[..n]),
                            Err(_) => return,
                        }
                    };
                    // frame 0 is the handshake; its nextState decides whether
                    // frame 1 is login_start (answer with login_success) or a
                    // status request (plain echo).
                    let reply = if frame_idx == 0 {
                        is_login = mc_proxy::compress::handshake_next_state(&payload) == Some(2);
                        None
                    } else if is_login && frame_idx == 1 {
                        Some(login_success("Bot"))
                    } else {
                        Some(payload.clone())
                    };
                    seen.lock().unwrap().push(payload);
                    frame_idx += 1;
                    if let Some(r) = reply {
                        let frame = mc_proxy::compress::wrap_frame(&r);
                        if s.write_all(&frame).is_err() {
                            return;
                        }
                    }
                }
            });
        }
    });
    (addr, seen)
}

#[test]
fn terminating_proxy_injects_and_carries_the_layer() {
    const THRESHOLD: u32 = 256;
    let (backend_addr, backend_seen) = spawn_raw_backend();
    let handle =
        mc_proxy::serve_terminating("127.0.0.1:0", &backend_addr.to_string(), THRESHOLD)
            .expect("bind proxy");

    let mut c = TcpStream::connect(handle.local).expect("connect via proxy");
    let mut client = Frames::new(c.try_clone().expect("clone"));

    // handshake (login) + login_start, both RAW
    client.send_payload(&handshake(2));
    client.send_payload(&login_start("Bot"));

    // 1. injected set_compression, raw
    let first = client.next_payload().expect("set_compression");
    assert_eq!(first[0], 0x03, "first down frame must be set_compression");
    let (t, _) = mc_proxy::compress::read_varint(&first[1..]).expect("threshold varint");
    assert_eq!(t, THRESHOLD);

    // 2. the backend's login_success, now compressed by the proxy
    let second = client.next_payload().expect("login_success frame");
    let success = decode_payload(&second).expect("inflate login_success");
    assert_eq!(success, login_success("Bot"), "byte-for-byte login_success");

    // 3. below-threshold packet: marker-0 form on the wire, raw at the backend
    let small: Vec<u8> = vec![0x15, 0x01, 0x02, 0x03];
    client.send_payload(&encode_payload(&small, THRESHOLD));
    let echo_small = client.next_payload().expect("small echo");
    assert_eq!(
        mc_proxy::compress::read_varint(&echo_small).unwrap().0,
        0,
        "below-threshold echo must be the marker-0 form"
    );
    assert_eq!(decode_payload(&echo_small).unwrap(), small);

    // 4. above-threshold packet: zlib form
    let big: Vec<u8> = (0..4096u32).map(|i| (i % 251) as u8).collect();
    client.send_payload(&encode_payload(&big, THRESHOLD));
    let echo_big = client.next_payload().expect("big echo");
    assert!(
        mc_proxy::compress::read_varint(&echo_big).unwrap().0 > 0,
        "above-threshold echo must carry an uncompressed length"
    );
    assert_eq!(decode_payload(&echo_big).unwrap(), big);

    // 5. the backend saw the RAW packets the client composed
    drop(client);
    drop(c);
    for _ in 0..100 {
        if handle.stats.active.load(Ordering::Relaxed) == 0 {
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    let seen = backend_seen.lock().unwrap().clone();
    assert_eq!(seen[0], handshake(2), "backend saw raw handshake");
    assert_eq!(seen[1], login_start("Bot"), "backend saw raw login_start");
    assert!(seen.contains(&small), "backend saw the small packet raw");
    assert!(seen.contains(&big), "backend saw the big packet raw");
    assert!(handle.stats.up.load(Ordering::Relaxed) > 0);
    assert!(handle.stats.down.load(Ordering::Relaxed) > 0);
}

#[test]
fn status_connection_stays_raw_no_injection() {
    const THRESHOLD: u32 = 256;
    let (backend_addr, backend_seen) = spawn_raw_backend();
    let handle =
        mc_proxy::serve_terminating("127.0.0.1:0", &backend_addr.to_string(), THRESHOLD)
            .expect("bind proxy");

    let c = TcpStream::connect(handle.local).expect("connect via proxy");
    let mut client = Frames::new(c.try_clone().expect("clone"));

    // status handshake + status request (pid 0x00, no fields)
    client.send_payload(&handshake(1));
    client.send_payload(&[0x00]);

    // The backend (like a real server) never echoes the handshake; the only
    // reply is the status request echo, and it must come back RAW -- no
    // set_compression may be injected on a status connection.
    let echo_req = client.next_payload().expect("status echo");
    assert_eq!(echo_req, vec![0x00], "status echo is the raw request");
    let seen = backend_seen.lock().unwrap().clone();
    assert_eq!(seen[0], handshake(1));
    assert_eq!(seen[1], vec![0x00]);
    assert_eq!(seen.len(), 2, "backend saw exactly the two status frames");
}
