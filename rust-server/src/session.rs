//! One client, from the first byte to the first chunk.
//!
//! Protocol 754 (1.16.5), offline mode, no compression. The states are literal:
//! Handshaking -> Status or Login -> Play. Nothing here is generic over anything,
//! because a server with one job should not have a plugin system.

use crate::proto::*;
use crate::chunk;
use std::io::{Read, Write};
use std::net::TcpStream;

pub const PROTOCOL_754: i32 = 754;

/// Chunks streamed on the fly (movement-triggered), for the stats line.
pub static STREAMED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

pub struct Session {
    /// The client socket behind one mutex: the session thread and the tick
    /// thread both write, and TCP frames must never interleave mid-frame.
    /// (The hybrid analogue of "overlapping patches" -- here it is one lock,
    /// not two projects editing the same file.)
    pub stream: std::sync::Arc<std::sync::Mutex<TcpStream>>,
    pub state: State,
    pub username: String,
    pub entity_id: i32,
    /// Hits the practice zombie has taken this session.
    pub mob_hits: i32,
    /// Keep-alives go out every 10 s; 1.16.5 clients disconnect without one.
    pub last_keepalive: std::time::Instant,
    /// The player's position, shared with the 20 TPS tick thread.
    pub player_pos: std::sync::Arc<std::sync::Mutex<(f64, f64, f64)>>,
    /// Cleared when the session ends so the tick thread stops.
    pub running: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// Chunks already streamed to this client. When the player walks into a
    /// new column, its data goes out immediately -- exploration without a
    /// generation spike, the thing that drops hybrids to 5 TPS.
    pub sent_chunks: std::collections::HashSet<(i32, i32)>,
    /// Coalesced outbound frames (the batching pattern from Valence): many
    /// packets, one write syscall. Flushed at dispatch boundaries.
    pub out: Vec<u8>,
    /// Compression enabled after Set Compression (login 0x03): big frames
    /// go out through our packet_zlib kernel.
    pub compressed: bool,
    /// The same flag shared with the tick thread: its 0x28/0x4E frames must
    /// travel compressed too, or the client's zlib parser desyncs.
    pub comp_shared: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

/// The practice zombie: type id from the 1.16.2+ entity registry (the same
/// number a 1.16.5 client expects), its own entity id far from the player's.
pub const ZOMBIE_TYPE: i32 = 102;
pub const ZOMBIE_ID: i32 = 9001;

/// Feet Y for anything spawning at the practice spot: one above the grass
/// block of the noise terrain. With the flat stand-in this was a constant 5;
/// with real hills the spawn must ride the worldgen or clients spawn buried
/// (mineflayer physics dies on a player inside blocks).
fn practice_ground_y() -> f64 {
    crate::chunk::column_heights(0, 0)[8 * 16 + 8] as f64
}


#[derive(PartialEq, Debug)]
pub enum State {
    Handshaking,
    Status,
    Login,
    Play,
}

/// Reads one framed packet: length, then id, then body.
/// Reads one framed packet; when `compressed` is on the body starts with a
/// VarInt declaring the UNCOMPRESSED size (0 = raw), followed by zlib data
/// from the client. Decompression goes through our kernel, buffer reused.
fn read_packet(stream: &mut TcpStream, compressed: bool) -> std::io::Result<Option<(i32, Vec<u8>)>> {
    let mut len_buf = Vec::with_capacity(5);
    loop {
        let mut b = [0u8; 1];
        match stream.read_exact(&mut b) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
            Err(e) => return Err(e),
        }
        len_buf.push(b[0]);
        if b[0] & 0x80 == 0 {
            break;
        }
        if len_buf.len() > 5 {
            return Ok(None); // malformed length: drop the client, do not guess
        }
    }
    let mut pos = 0;
    let len = match read_varint(&len_buf, &mut pos) {
        Some(l) if l > 0 && l < 2 * 1024 * 1024 => l as usize,
        _ => return Ok(None),
    };
    let mut buf = vec![0u8; len];
    stream.read_exact(&mut buf)?;
    let mut bpos = 0;
    if compressed {
        let declared = match read_varint(&buf, &mut bpos) {
            Some(v) if v >= 0 && (v as usize) < 2 * 1024 * 1024 => v as usize,
            _ => return Ok(None),
        };
        if declared == 0 {
            // raw frame below threshold
        } else {
            let mut ubuf = vec![0u8; declared];
            match oxihybrid_packet_zlib::inflate(&buf[bpos..], &mut ubuf) {
                oxihybrid_packet_zlib::Inflated::Done(n) if n == declared => {
                    buf = ubuf;
                    bpos = 0;
                }
                _ => return Ok(None), // corrupt: drop, do not guess
            }
        }
    }
    let mut pos = bpos;
    let id = match read_varint(&buf, &mut pos) {
        Some(i) => i,
        None => return Ok(None),
    };
    Ok(Some((id, buf[pos..].to_vec())))
}

impl Session {
    pub fn new(stream: TcpStream) -> Self {
        Session {
            stream: std::sync::Arc::new(std::sync::Mutex::new(stream)),
            state: State::Handshaking,
            username: String::new(),
            entity_id: 1,
            mob_hits: 0,
            last_keepalive: std::time::Instant::now(),
            player_pos: std::sync::Arc::new(std::sync::Mutex::new((8.5, practice_ground_y(), 8.5))),
            running: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)),
            sent_chunks: std::collections::HashSet::new(),
            out: Vec::with_capacity(16 * 1024),
            compressed: false,
            comp_shared: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }

    fn send(&mut self, id: i32, body: &[u8]) -> std::io::Result<()> {
        use crate::proto::frame_zlib;
        // Compression applies in play state (after Set Compression). Status
        // frames stay raw.
        let packet = if self.compressed {
            frame_zlib(id, body)
        } else {
            crate::proto::frame(id, body)
        };
        if self.out.len() + packet.len() > 262_144 {
            self.flush_out()?;
        }
        self.out.extend_from_slice(&packet);
        Ok(())
    }

    /// One syscall for everything queued since the last dispatch boundary.
    /// The same allocation is reused across flushes (no churn); it is only
    /// shrunk when a spawn burst blew it past 64 KiB, so a hundred sessions
    /// park ~2 MB of buffer total, not ~15.
    fn flush_out(&mut self) -> std::io::Result<()> {
        let mut buf = std::mem::take(&mut self.out);
        if buf.is_empty() {
            self.out = buf;
            return Ok(());
        }
        let mut s = self.stream.lock().unwrap();
        let res = s.write_all(&buf).and_then(|_| s.flush());
        buf.clear();
        if buf.capacity() > 64 * 1024 {
            buf.shrink_to_fit();
        }
        self.out = buf;
        res
    }

    /// The whole conversation. Returns when the client leaves or the stream ends.
    pub fn run(mut self) -> std::io::Result<()> {
        let _guard = RunGuard(std::sync::Arc::clone(&self.running));
        // The read side is this thread's own clone; the write side goes
        // through the shared mutex, from here and from the tick thread.
        let mut reader = self.stream.lock().unwrap().try_clone()?;
        loop {
            let (id, body) = match read_packet(&mut reader, self.compressed && self.state == State::Play)? {
                Some(p) => p,
                None => {
                    self.flush_out()?;
                    return Ok(());
                }
            };
            match self.state {
                State::Handshaking => self.on_handshake(id, &body)?,
                State::Status => self.on_status(id, &body)?,
                State::Login => self.on_login(id, &body)?,
                State::Play => self.on_play(id, &body)?,
            }
            self.flush_out()?;
            if self.state == State::Play && self.last_keepalive.elapsed().as_secs() >= 10 {
                let mut b = Vec::new();
                write_long(&mut b, self.last_keepalive.elapsed().as_secs() as i64);
                self.send(0x20, &b)?;
                self.last_keepalive = std::time::Instant::now();
            }
        }
    }

    fn on_handshake(&mut self, id: i32, body: &[u8]) -> std::io::Result<()> {
        let mut pos = 0;
        if id != 0x00 {
            return Ok(());
        }
        let protocol = match read_varint(body, &mut pos) {
            Some(p) => p,
            None => return Ok(()),
        };
        let _address = read_string(body, &mut pos);
        let _port: Option<u16> = if pos + 2 <= body.len() {
            let p = u16::from_be_bytes([body[pos], body[pos + 1]]);
            pos += 2;
            Some(p)
        } else {
            None
        };
        let next = read_varint(body, &mut pos).unwrap_or(1);

        if protocol != PROTOCOL_754 {
            // A version mismatch is a real answer, not a silent drop: the client
            // can say "server is for 1.16.5" instead of "connection lost".
            let mut msg = Vec::new();
            write_string(&mut msg, "OxiMC supports 1.16.5 (protocol 754)");
            let mut b = Vec::new();
            write_varint(&mut b, 0x00);
            write_string(&mut b, &format!("Requires 1.16.5 (754), got {}", protocol));
            self.send(0x00, &b)?;
            return Ok(());
        }
        println!(
            "[oximc] hs ok: protocol={} next={} raw[{}]={:02x?}",
            protocol,
            next,
            body.len(),
            &body[..body.len().min(20)]
        );
        match next {
            1 => self.state = State::Status,
            2 => self.state = State::Login,
            _ => {}
        }
        Ok(())
    }

    fn on_status(&mut self, id: i32, body: &[u8]) -> std::io::Result<()> {
        let mut pos = 0;
        let _ping = read_long(body, &mut pos);
        match id {
            0x00 => {
                let json = status_json();
                let mut b = Vec::new();
                write_string(&mut b, &json);
                self.send(0x00, &b)?;
            }
            0x01 => {
                // Pong: echo the payload exactly, as the protocol requires.
                let mut b = Vec::new();
                write_long(&mut b, _ping.unwrap_or(0));
                self.send(0x01, &b)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn on_login(&mut self, id: i32, body: &[u8]) -> std::io::Result<()> {
        let mut pos = 0;
        match id {
            0x00 => {
                let name = read_string(body, &mut pos).unwrap_or_default();
                if name.is_empty() || name.len() > 16 {
                    return Ok(());
                }
                println!("[oximc] login start: user={}", name);
                self.username = name;
                // Offline mode: the uuid is derived from the name by the same
                // rule the client uses, so skins and shaders do not fight it.
                // Set Compression (0x03, login): declares the threshold the
                // client must use from now on. Our kernel compresses the big
                // frames (chunks), small ones stay raw -- like vanilla.
                let mut b = Vec::new();
                write_varint(&mut b, crate::proto::COMPRESSION_THRESHOLD as i32);
                self.send(0x03, &b)?;
                self.compressed = true;
                self.comp_shared.store(true, std::sync::atomic::Ordering::Relaxed);

                let uuid = offline_uuid(&self.username);
                let mut b = Vec::new();
                write_uuid(&mut b, uuid.0, uuid.1);
                write_string(&mut b, &self.username);
                self.send(0x02, &b)?; // Login Success
                // The login replies must leave NOW: the client resets its
                // decoder on Set Compression and waits for Login Success
                // before anything else matters. Coalescing them into the
                // world burst would leave the client blind if the burst
                // stalls.
                self.flush_out()?;
                self.state = State::Play;
                let t_burst = std::time::Instant::now();
                self.enter_play()?;
                self.flush_out()?;
                println!(
                    "[oximc] enter_play: world burst built in {} ms for {}",
                    t_burst.elapsed().as_millis(),
                    self.username
                );
            }
            0x01 => {
                // Encryption Response, but this server does not encrypt. Offline
                // mode clients do not send this; if one does, let it go.
            }
            _ => {}
        }
        Ok(())
    }

    /// Everything the client needs before it will draw anything. The packet ids
    /// here are the 1.16.5 (protocol 754) clientbound play ids, checked against
    /// minecraft-data -- the same mapping a real client library uses. Order
    /// matters: identity first, then place, then the world.
    fn enter_play(&mut self) -> std::io::Result<()> {
        use crate::proto::DIMENSION_CODEC;

        // 0x25 Login (Join Game) -- without this packet the client never enters
        // the play state at all, and it is the one that carries the dimension
        // codec the client validates its block ids against.
        let mut b = Vec::new();
        b.extend_from_slice(&self.entity_id.to_be_bytes());
        b.push(0); // gamemode: survival
        b.push(0xFF); // previous gamemode: none
        write_varint(&mut b, 1); // world names: one
        write_string(&mut b, "minecraft:overworld");
        b.extend_from_slice(DIMENSION_CODEC); // dimension codec (NBT)
        write_string(&mut b, "minecraft:overworld"); // dimension
        write_string(&mut b, "minecraft:overworld"); // world name
        write_long(&mut b, 0); // hashed seed
        b.push(100); // max players
        write_varint(&mut b, 7); // view distance: 7 chunks, the world itself
        b.push(1); // reduced debug info
        b.push(1); // enable respawn screen
        b.push(0); // is debug
        b.push(0); // is flat
        self.send(0x25, &b)?;

        // 0x33 Player Info (ADD_PLAYER) -- without this the tab list is empty
        // and some clients refuse to spawn.
        let (most, least) = offline_uuid(&self.username);
        let mut b = Vec::new();
        write_varint(&mut b, 1); // action: add player
        write_varint(&mut b, 1); // one entry
        write_uuid(&mut b, most, least);
        write_string(&mut b, &self.username);
        write_varint(&mut b, 0); // properties: none
        write_varint(&mut b, 0); // gamemode: survival
        write_varint(&mut b, 0); // ping: 0
        b.push(0); // no display name
        self.send(0x33, &b)?;

        // 0x14 Window Items -- the player inventory window. mineflayer's
        // inventory plugin builds its slot metadata from this packet; a
        // minimal server that skips it leaves the plugin crashing on the
        // next event (Object.defineProperty on a non-object) after spawn.
        // 46 slots (1.16.5 window 0), each an empty Slot: bool present=false.
        let mut b = Vec::new();
        b.push(0); // window id 0
        write_varint(&mut b, 46);
        for _ in 0..46 {
            b.push(0);
        }
        self.send(0x14, &b)?;

        // 0x49 Update Health -- stops the client's respawn/loading bar.
        let mut b = Vec::new();
        b.extend_from_slice(&20f32.to_be_bytes());
        write_varint(&mut b, 20);
        b.extend_from_slice(&20f32.to_be_bytes());
        self.send(0x49, &b)?;

        // 0x35 Synchronize Player Position -- the client will not render the
        // world until it is told where it is standing.
        let mut b = Vec::new();
        b.extend_from_slice(&8.5f64.to_be_bytes()); // x
        b.extend_from_slice(&practice_ground_y().to_be_bytes()); // feet on the noise terrain
        b.extend_from_slice(&8.5f64.to_be_bytes()); // z
        b.extend_from_slice(&0f32.to_be_bytes()); // yaw
        b.extend_from_slice(&0f32.to_be_bytes()); // pitch
        b.push(0); // relative: none, absolute
        write_varint(&mut b, 0); // teleport id
        self.send(0x35, &b)?;

        // 0x42 Spawn Position -- where a death respawns to; clients use it to
        // settle the compass before chunks arrive.
        let mut b = Vec::new();
        // wiki.vg Set Spawn Position: x<<38 | z<<12 | y&0xFFF (the old z<<26
        // put the compass in the wrong spot; x/z are 26-bit, y 12-bit).
        let gy = crate::chunk::column_heights(0, 0)[8 * 16 + 8] as i64 - 1;
        let pos = ((8i64 & 0x3FF_FFFF) << 38) | ((8i64 & 0x3FF_FFFF) << 12) | (gy & 0xFFF);
        write_long(&mut b, pos);
        self.send(0x42, &b)?;

        // 0x40 Update View Position -- the center chunk, before the chunks.
        let mut b = Vec::new();
        write_varint(&mut b, 0);
        write_varint(&mut b, 0);
        self.send(0x40, &b)?;

        // 0x21 Chunk Data -- a 7x7 square around spawn: 49 chunks, the same
        // load the measurement used on the hybrid.
        for cx in -3..=3 {
            for cz in -3..=3 {
                let body = crate::world::chunk_body(cx, cz);
                self.send(0x21, &body)?;
            }
        }

        // 0x24 Update Light -- the client renders the world pitch black without
        // sky light. One packet per chunk: 18 sections of full sky (0xFF), no
        // block light, which is what an open flat world looks like to the
        // light engine.
        for cx in -3..=3 {
            for cz in -3..=3 {
                let mut b = Vec::new();
                write_varint(&mut b, cx);
                write_varint(&mut b, cz);
                b.push(1); // trust edges
                write_varint(&mut b, 0x3_FFFF); // sky light: every section
                write_varint(&mut b, 0); // block light: none
                write_varint(&mut b, 0); // empty sky: none
                write_varint(&mut b, 0xFFFF); // empty block: every section
                for _ in 0..18 {
                    write_varint(&mut b, 2048); // one section: 2048 nibbles
                    b.extend_from_slice(&[0xFFu8; 2048]);
                }
                self.send(0x24, &b)?;
            }
        }

        // The spawn square is out the door; mark it so walking back over it
        // does not resend anything.
        for cx in -3..=3 {
            for cz in -3..=3 {
                self.sent_chunks.insert((cx, cz));
            }
        }

        // 0x02 Spawn Entity (Living) -- the practice zombie, two blocks away.
        // Players hit it and the hurt status comes back with no artificial
        // delay: the whole round trip is one socket write.
        self.spawn_zombie()?;
        // Plugin host greeting: rides the same spawn burst write (syscalls stay 4+0).
        for line in crate::plugins::join_greeting(&self.username) {
            self.system_message(&line)?;
        }
        // The whole spawn burst (~100 packets) leaves in ONE write syscall.
        self.flush_out()?;

        // The tick loop: a 20 TPS thread per session. Every tick the zombie
        // walks one step toward the player (clientbound 0x28), and every 20
        // ticks the client gets 0x4E so its clock never drifts. This is the
        // smallest real engine loop a server can have -- and the CPU it burns
        // is what the mobile-bot bench measures.
        let stream = std::sync::Arc::clone(&self.stream);
        let player_pos = std::sync::Arc::clone(&self.player_pos);
        let running = std::sync::Arc::clone(&self.running);
        let comp_shared = std::sync::Arc::clone(&self.comp_shared);
        std::thread::spawn(move || {
            let mut zombie = (10.5f64, practice_ground_y(), 8.5f64);
            let mut tick: u64 = 0;
            while running.load(std::sync::atomic::Ordering::SeqCst) {
                std::thread::sleep(std::time::Duration::from_millis(50));
                tick += 1;
                let (px, py, pz) = {
                    let p = player_pos.lock().unwrap();
                    *p
                };
                // One step toward the player, max 0.15 blocks per tick.
                let dx = px - zombie.0;
                let dz = pz - zombie.2;
                let dist = (dx * dx + dz * dz).sqrt();
                let step = 0.15f64;
                let (mx, mz) = if dist > 1.0 {
                    (dx / dist * step, dz / dist * step)
                } else {
                    (0.0, 0.0)
                };
                if dist > 1.0 {
                    zombie.0 += mx;
                    zombie.2 += mz;
                    let mut b = Vec::new();
                    write_varint(&mut b, ZOMBIE_ID);
                    b.extend_from_slice(&((mx * 4096.0) as i16).to_be_bytes());
                    b.extend_from_slice(&0i16.to_be_bytes());
                    b.extend_from_slice(&((mz * 4096.0) as i16).to_be_bytes());
                    b.push(0); // yaw
                    b.push(0); // pitch
                    b.push(1); // on ground
                    let mut guard = stream.lock().unwrap();
                    let _ = write_all_frame(&mut guard, 0x28, &b, comp_shared.load(std::sync::atomic::Ordering::Relaxed));
                    drop(guard);
                }
                if tick % 20 == 0 {
                    let mut b = Vec::new();
                    write_long(&mut b, tick as i64); // world age
                    write_long(&mut b, 6000); // noon, forever
                    let mut guard = stream.lock().unwrap();
                    let _ = write_all_frame(&mut guard, 0x4E, &b, comp_shared.load(std::sync::atomic::Ordering::Relaxed));
                }
            }
        });
        Ok(())
    }

    /// Clientbound 0x0E System Message (wiki.vg 1.16.5: chat 0x0E):
    /// JSON text component + position (1 = system). The JSON is a flat
    /// {"text": "..."} object -- mineflayer and the real client parse it.
    fn system_message(&mut self, text: &str) -> std::io::Result<()> {
        let safe = text.replace('\\', "\\\\").replace('"', "\\\""); 
        let json = format!("{{\"text\":\"{}\"}}", safe);
        let mut b = Vec::new();
        write_string(&mut b, &json);
        write_varint(&mut b, 1);
        self.send(0x0E, &b)
    }

    fn spawn_zombie(&mut self) -> std::io::Result<()> {
        let (most, least) = offline_uuid("zombie");
        let mut b = Vec::new();
        write_varint(&mut b, ZOMBIE_ID);
        write_uuid(&mut b, most, least);
        write_varint(&mut b, ZOMBIE_TYPE);
        b.extend_from_slice(&10.5f64.to_be_bytes());
        b.extend_from_slice(&practice_ground_y().to_be_bytes());
        b.extend_from_slice(&8.5f64.to_be_bytes());
        b.push(0); // yaw
        b.push(0); // pitch
        b.push(0); // head pitch
        b.extend_from_slice(&0i16.to_be_bytes()); // velocity x
        b.extend_from_slice(&0i16.to_be_bytes()); // velocity y
        b.extend_from_slice(&0i16.to_be_bytes()); // velocity z
        self.send(0x02, &b)
    }

    /// Serverbound 0x0E use_entity: varint target, varint mouse
    /// (1 = attack), bool sneaking. The answer is the clientbound hurt
    /// status (0x1B, status 2) written immediately -- no artificial hit
    /// delay, because there is no hybrid tick standing in the way. Every
    /// tenth hit the zombie dies (status 3, destroy 0x37) and respawns.
    fn on_attack(&mut self, body: &[u8]) -> std::io::Result<()> {
        let mut pos = 0;
        let target = read_varint(body, &mut pos).unwrap_or(0);
        let mouse = read_varint(body, &mut pos).unwrap_or(0);
        if target == ZOMBIE_ID && mouse == 1 {
            let mut b = Vec::new();
            b.extend_from_slice(&ZOMBIE_ID.to_be_bytes());
            self.mob_hits += 1;
            if self.mob_hits % 10 == 0 {
                b.push(3); // entity dead
                self.send(0x1B, &b)?;
                let mut d = Vec::new();
                write_varint(&mut d, 1); // one entity destroyed
                write_varint(&mut d, ZOMBIE_ID);
                self.send(0x37, &d)?;
                self.spawn_zombie()?;
            } else {
                b.push(2); // hurt
                self.send(0x1B, &b)?;
            }
        }
        Ok(())
    }

    fn on_play(&mut self, id: i32, body: &[u8]) -> std::io::Result<()> {
        // Serverbound 0x03 chat: commands ("/x") go to the plugin host, the
        // reply leaves as clientbound 0x0E System Message (wiki.vg 1.16.5).
        // Plain chat stays unhandled for now (no broadcast bus yet).
        if id == 0x03 {
            let mut cp = 0;
            if let Some(msg) = read_string(body, &mut cp) {
                if let Some(rest) = msg.strip_prefix('/') {
                    let mut parts = rest.split_whitespace();
                    let cmd = parts.next().unwrap_or("");
                    let args: Vec<&str> = parts.collect();
                    // Native /spawn (the EssentialsSpawn slice on the pure
                    // motor): absolute teleport back to the world spawn, Y
                    // riding the noise terrain like the login 0x35 does.
                    if cmd == "spawn" {
                        let mut b = Vec::new();
                        b.extend_from_slice(&8.5f64.to_be_bytes());
                        b.extend_from_slice(&practice_ground_y().to_be_bytes());
                        b.extend_from_slice(&8.5f64.to_be_bytes());
                        b.extend_from_slice(&0f32.to_be_bytes());
                        b.extend_from_slice(&0f32.to_be_bytes());
                        b.push(0); // absolute
                        write_varint(&mut b, 0); // teleport id
                        self.send(0x35, &b)?;
                        self.system_message("Teleportat la spawn.")?;
                        self.flush_out()?;
                        return Ok(());
                    }
                    if let Some(resp) = crate::plugins::dispatch(cmd, &args) {
                        self.system_message(&resp)?;
                        self.flush_out()?;
                    }
                }
            }
        }
        // The client answers a keep-alive with the same id. 0x10 is the
        // serverbound id; the answer goes back out as 0x20, clientbound.
        if id == 0x10 {
            let mut pos = 0;
            let seen = read_long(body, &mut pos).unwrap_or(0);
            let mut b = Vec::new();
            write_long(&mut b, seen);
            self.send(0x20, &b)?;
        }
        // Serverbound 0x0E use_entity: attack on the zombie.
        if id == 0x0E {
            self.on_attack(body)?;
        }
        // Serverbound movement (1.16.2+ ids): 0x12 position,
        // 0x13 position+look. Store it so the tick thread can chase.
        if id == 0x12 || id == 0x13 {
            let mut pos = 0;
            let x = f64::from_be_bytes(match body.get(pos..pos + 8).and_then(|b| b.try_into().ok()) {
                Some(v) => v,
                None => return Ok(()),
            });
            pos += 8;
            let y = f64::from_be_bytes(body[pos..pos + 8].try_into().unwrap());
            pos += 8;
            let z = f64::from_be_bytes(body[pos..pos + 8].try_into().unwrap());
            {
                let mut p = self.player_pos.lock().unwrap();
                *p = (x, y, z);
            }
            // Crossed into a column we never sent? Stream it at once -- chunk
            // data plus the light packet, the same pair the spawn square used.
            let cx = x.div_euclid(16.0) as i32;
            let cz = z.div_euclid(16.0) as i32;
            if self.sent_chunks.insert((cx, cz)) {
                STREAMED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let n = STREAMED.load(std::sync::atomic::Ordering::Relaxed);
                if n % 20 == 1 {
                    eprintln!("[oximc] stream chunk ({}, {}) catre {} (total {})", cx, cz, self.username, n);
                }
                let body = crate::world::chunk_body(cx, cz);
                self.send(0x21, &body)?;
                let mut b = Vec::new();
                write_varint(&mut b, cx);
                write_varint(&mut b, cz);
                b.push(1); // trust edges
                write_varint(&mut b, 0x3_FFFF);
                write_varint(&mut b, 0);
                write_varint(&mut b, 0);
                write_varint(&mut b, 0xFFFF);
                for _ in 0..18 {
                    write_varint(&mut b, 2048);
                    b.extend_from_slice(&[0xFFu8; 2048]);
                }
                self.send(0x24, &b)?;
            }
        }
        Ok(())
    }
}

/// Stops the session's tick thread when the run loop ends, however it ends.
struct RunGuard(std::sync::Arc<std::sync::atomic::AtomicBool>);
impl Drop for RunGuard {
    fn drop(&mut self) {
        self.0.store(false, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Sends one framed packet on a raw stream (the tick thread's path -- it
/// has no Session, only a socket clone and the packet builders).
fn write_all_frame(stream: &mut TcpStream, id: i32, body: &[u8], compressed: bool) -> std::io::Result<()> {
    use crate::proto::frame;
    let packet = if compressed {
        crate::proto::frame_zlib(id, body)
    } else {
        frame(id, body)
    };
    stream.write_all(&packet)?;
    stream.flush()
}

/// Vanilla offline-mode UUID: MD5 of "OfflinePlayer:<name>", first 16 bytes,
/// version/variant bits set. Not cryptographic, and that is the point -- it has
/// to match what the client expects for the same name.
fn offline_uuid(name: &str) -> (u64, u64) {
    let digest = md5::md5(format!("OfflinePlayer:{}", name).as_bytes());
    let mut most = u64::from_be_bytes(digest[0..8].try_into().unwrap());
    let mut least = u64::from_be_bytes(digest[8..16].try_into().unwrap());
    // Version nibble lives at bits 15..12 of `most` (byte 6, high nibble —
    // exactly what Java's nameUUIDFromBytes sets: digest[6] = (d6 & 0x0F)
    // | 0x30). Variant bits are the top two of `least` (byte 8).
    most = (most & 0xFFFF_FFFF_FFFF_0FFF) | 0x0000_0000_0000_3000;
    least = (least & 0x3FFF_FFFF_FFFF_FFFF) | 0x8000_0000_0000_0000;
    (most, least)
}

fn status_json() -> String {
    // The MOTD is the one place a server says what it is.
    r#"{"version":{"name":"1.16.5","protocol":754},"players":{"max":20,"online":0},"description":{"text":"OxiMC - Rust, no JVM"}}"#.to_string()
}

/// MD5, because offline-mode UUIDs are defined in terms of it and there is no
/// dependency here to borrow one from. Built from RFC 1321's own constants; the
/// test vectors at the bottom are from the same document.
pub mod md5 {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5,
        9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10,
        15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    const K: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613,
        0xfd469501, 0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193,
        0xa679438e, 0x49b40821, 0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d,
        0x02441453, 0xd8a1e681, 0xe7d3fbc8, 0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed,
        0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a, 0xfffa3942, 0x8771f681, 0x6d9d6122,
        0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70, 0x289b7ec6, 0xeaa127fa,
        0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665, 0xf4292244,
        0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb,
        0xeb86d391,
    ];

    pub fn md5(input: &[u8]) -> [u8; 16] {
        let mut msg = input.to_vec();
        let bit_len = (input.len() as u64) * 8;
        msg.push(0x80);
        while msg.len() % 64 != 56 {
            msg.push(0);
        }
        msg.extend_from_slice(&bit_len.to_le_bytes());

        let (mut a0, mut b0, mut c0, mut d0) =
            (0x67452301u32, 0xefcdab89u32, 0x98badcfeu32, 0x10325476u32);

        for block in msg.chunks(64) {
            let mut m = [0u32; 16];
            for i in 0..16 {
                m[i] = u32::from_le_bytes(block[i * 4..i * 4 + 4].try_into().unwrap());
            }
            let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
            for i in 0..64 {
                let (f, g) = match i {
                    0..=15 => ((b & c) | (!b & d), i),
                    16..=31 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                    32..=47 => (b ^ c ^ d, (3 * i + 5) % 16),
                    _ => (c ^ (b | !d), (7 * i) % 16),
                };
                let tmp = d;
                d = c;
                c = b;
                let sum = a
                    .wrapping_add(f)
                    .wrapping_add(K[i])
                    .wrapping_add(m[g]);
                b = b.wrapping_add(sum.rotate_left(S[i]));
                a = tmp;
            }
            a0 = a0.wrapping_add(a);
            b0 = b0.wrapping_add(b);
            c0 = c0.wrapping_add(c);
            d0 = d0.wrapping_add(d);
        }

        let mut out = [0u8; 16];
        out[0..4].copy_from_slice(&a0.to_le_bytes());
        out[4..8].copy_from_slice(&b0.to_le_bytes());
        out[8..12].copy_from_slice(&c0.to_le_bytes());
        out[12..16].copy_from_slice(&d0.to_le_bytes());
        out
    }

    #[cfg(test)]
    mod tests {
        use super::md5;

        fn hex(d: [u8; 16]) -> String {
            d.iter().map(|b| format!("{:02x}", b)).collect()
        }

        #[test]
        fn rfc1321_test_vectors() {
            assert_eq!(hex(md5(b"")), "d41d8cd98f00b204e9800998ecf8427e");
            assert_eq!(hex(md5(b"a")), "0cc175b9c0f1b6a831c399e269772661");
            assert_eq!(hex(md5(b"abc")), "900150983cd24fb0d6963f7d28e17f72");
            assert_eq!(
                hex(md5(b"message digest")),
                "f96b697d7cb7938d525a2f31aaf161d0"
            );
            assert_eq!(
                hex(md5(b"abcdefghijklmnopqrstuvwxyz")),
                "c3fcd3d76192e4007dfb496cca67e13b"
            );
        }

        #[test]
        fn offline_uuid_matches_the_vanilla_rule() {
            // Generated by the same rule in Java: UUID.nameUUIDFromBytes(
            // ("OfflinePlayer:" + name).getBytes(UTF_8))
            let (most, least) = crate::session::offline_uuid("Notch");
            // version 3 in the high nibble, RFC 4122 variant in the low
            assert_eq!((most >> 12) & 0xF, 3);
            assert_eq!((least >> 62) & 0x3, 2);
        }
    }
}
