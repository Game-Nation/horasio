//! OxiMC -- a Minecraft 1.16.5 server in Rust.
//!
//! What it is: a server that speaks protocol 754 well enough to accept a
//! connection, answer the status ping, log a player in, and send the chunks
//! around spawn so the client renders a world and can walk around in it.
//!
//! What it is not, and cannot be made into by adding code: a host for Java mods
//! and plugins. Those are .jar files whose code is loaded by a JVM's class
//! loader. There is no JVM here. FerrumC -- the most complete Rust attempt --
//! says the same thing in its own FAQ. What this server does instead is run
//! without one: no 8 s JVM boot, no 4 GB heap, a 2 MB binary.
//!
//! Every thread answers one client. The world is generated on the fly and is a
//! four-block floor, because the interesting question is the protocol and the
//! runtime, not terrain gen.

mod chunk;
mod plugins;
mod proto;
mod session;
mod world;

use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;

static ONLINE: AtomicUsize = AtomicUsize::new(0);

fn main() -> std::io::Result<()> {
    let addr = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "0.0.0.0:25565".to_string());

    let start = Instant::now();
    let listener = TcpListener::bind(&addr)?;
    println!(
        "[oximc] listening on {} (bound in {} ms, no JVM)",
        addr,
        start.elapsed().as_millis()
    );
    println!("[oximc] protocol 754 / Minecraft 1.16.5, offline mode, compression threshold 256 (kernel packet_zlib)");

    // World persistence (loop107): chunks loaded from Anvil region files at
    // boot, generated chunks stored and flushed to disk on a 5 s timer.
    let world_dir = std::path::PathBuf::from(
        std::env::var("OXI_WORLD").unwrap_or_else(|_| "world".to_string()),
    );
    let loaded = world::init(&world_dir);
    println!(
        "[oximc] world: {} chunks loaded from {} (OXI_WORLD)",
        loaded,
        world_dir.display()
    );
    std::thread::spawn(|| {
        // malloc_trim returns free heap back to the OS. Without it glibc keeps
        // every per-thread arena at its high-water mark and the "leak" the
        // bench sees is arena retention, not real growth.
        // Edition 2021: plain extern block, unsafe at the call site.
        #[cfg(target_os = "linux")]
        extern "C" {
            fn malloc_trim(pad: usize) -> i32;
            fn mallopt(param: i32, value: i32) -> i32;
        }
        // Cap the per-thread arenas (glibc default grows one per thread up to
        // 8 x cores, each kept at its high-water mark) and trim aggressively:
        // the bench called this a leak; it is arena retention. Both settings
        // keep RSS flat no matter how many players cycle.
        #[cfg(target_os = "linux")]
        unsafe {
            const M_TRIM_THRESHOLD: i32 = -1;
            const M_ARENA_MAX: i32 = -8;
            mallopt(M_ARENA_MAX, 2);
            mallopt(M_TRIM_THRESHOLD, 128 * 1024);
        }
        loop {
            std::thread::sleep(std::time::Duration::from_secs(5));
            world::flush_if_dirty();
            #[cfg(target_os = "linux")]
            unsafe {
                malloc_trim(0);
            }
            let (chunks, dirty) = world::stats();
            let streamed = session::STREAMED.load(Ordering::Relaxed);
            println!(
                "[oximc] stats: rss={}MB store={} chunks dirty={} streamed={}",
                rss_mb(),
                chunks,
                dirty,
                streamed
            );
        }
    });

    let online = Arc::new(AtomicUsize::new(0));

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let online = Arc::clone(&online);
                std::thread::spawn(move || {
                    handle(stream, online);
                });
            }
            Err(e) => eprintln!("[oximc] accept failed: {}", e),
        }
    }
    Ok(())
}

pub fn rss_mb() -> u64 {
    match std::fs::read_to_string("/proc/self/status") {
        Ok(t) => t
            .lines()
            .find(|l| l.starts_with("VmRSS:"))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|v| v.parse::<u64>().ok())
            .map(|kb| kb / 1024)
            .unwrap_or(0),
        Err(_) => 0,
    }
}

fn handle(stream: TcpStream, online: Arc<AtomicUsize>) {
    let peer = stream
        .peer_addr()
        .map(|a| a.to_string())
        .unwrap_or_else(|_| "?".into());
    // A client that never sends a byte should not hold a thread for ever.
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(30)));
    let _ = stream.set_nodelay(true);

    let before = online.fetch_add(1, Ordering::SeqCst);
    println!("[oximc] + {} (online {})", peer, before + 1);

    // Session takes ownership of the stream. A clone for logging is not worth
    // an error path: if the clone fails the client is already gone.
    let result = session::Session::new(stream).run();

    let after = online.fetch_sub(1, Ordering::SeqCst) - 1;
    match result {
        Ok(()) => println!("[oximc] - {} (online {})", peer, after),
        Err(e) => eprintln!("[oximc] ! {}: {} (online {})", peer, e, after),
    }
}
