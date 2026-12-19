//! mc-proxy -- transparent TCP front for the Minecraft server port.
//!
//! Usage:
//!   mc-proxy [--listen HOST:PORT] [--backend HOST:PORT]
//! Env (flags win):
//!   MC_PROXY_LISTEN   default 127.0.0.1:25566
//!   MC_PROXY_BACKEND  default 127.0.0.1:25565
//!
//! Not on any live path: this binary is behind a parity gate (tests/) and
//! is not started by any deployment workflow.

use std::env;
use std::io::Write;
use std::time::Duration;

/// Print AND flush. Turn-16's rung-2 gate proved the unflushed version
/// loses every line: proxy.log was empty at harvest (PROXY_CPU_PCT still
/// landed, because /proc does not buffer), so the stats annotation never
/// emitted. stdout to a file is block-buffered; println! alone is not enough.
fn say(line: &str) {
    let mut out = std::io::stdout();
    let _ = writeln!(out, "{}", line);
    let _ = out.flush();
}

fn arg(flag: &str, envvar: &str, default: &str) -> String {
    let args: Vec<String> = env::args().collect();
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .cloned()
        .or_else(|| env::var(envvar).ok())
        .unwrap_or_else(|| default.to_string())
}

fn main() {
    let listen = arg("--listen", "MC_PROXY_LISTEN", "127.0.0.1:25566");
    let backend = arg("--backend", "MC_PROXY_BACKEND", "127.0.0.1:25565");
    match mc_proxy::serve(&listen, &backend) {
        Ok(h) => {
            say(&format!("mc-proxy listening on {} -> {}", h.local, backend));
            // Keep the process alive; counters are reported per connection
            // by the library only through Stats, so poll-print a heartbeat
            // every 30 s for humans reading a journal.
            loop {
                std::thread::sleep(Duration::from_secs(30));
                say(&format!(
                    "mc-proxy stats conns={} active={} up={} down={}",
                    h.stats.conns.load(std::sync::atomic::Ordering::Relaxed),
                    h.stats.active.load(std::sync::atomic::Ordering::Relaxed),
                    h.stats.up.load(std::sync::atomic::Ordering::Relaxed),
                    h.stats.down.load(std::sync::atomic::Ordering::Relaxed)
                ));
            }
        }
        Err(e) => {
            eprintln!("mc-proxy failed to bind {}: {}", listen, e);
            std::process::exit(1);
        }
    }
}
