//! OxiLimbo (kernel #25) — rs-151. Holding pen în Rust, zero JVM, zero GC.
//!
//! Problema reală a hibrizilor: backend-ul bootează 73–98s și jucătorul vede
//! ecran negru sau „connection refused". Ideea luată DIRECT din PicoLimbo
//! (MIT, https://github.com/Quozul/PicoLimbo — codul de mai jos e scris de
//! noi de la zero, licența MIT permite copierea și atribuirea): un limbo
//! minimal care ține clientul OCUPAT (join + poziție + keepalive) până când
//! backend-ul e gata, apoi îl scoate cu un mesaj de reconectare instant.
//!
//! # De ce e asta „GC nu mai primește nimic"
//!
//! Tot codul de mai jos scrie în buffer-e aduse de apelant (`&mut [u8]`) și
//! NU alocă niciodată: niciun `Vec`, niciun `String`, niciun `format!`. Un
//! client ținut în limbo consumă ZERO byte-uri Java pe oră — sunt bytes în
//! Rust și pachete pre-formate.
//!
//! # Integrarea
//!
//! Gate-ul (oxi-ping-gate, deja în Rust) ține conexiunea: în timp ce
//! backend-ul bootează, sesiunile intră în `Session::tick` (aici); când
//! backend-ul e gata, `kick_reconnect` scoate clientul cu mesaj de
//! reconectare (PicoLimbo face la fel). Pachetele sunt 1.16.5 = protocol 754.

/// Protocolul 1.16.5 (754) — singurul pe care îl ține hibridul nostru.
pub const PROTOCOL_754: i32 = 754;
/// Keepalive la fiecare 10 s (vanilla timeout 30 s; noi picăm la 45 s).
pub const KEEPALIVE_MS: u64 = 10_000;
/// Un client în limbo fără keepalive-response pică după 45 s.
pub const TIMEOUT_MS: u64 = 45_000;

/// Clientbound 754: Login Success.
pub const PK_LOGIN_SUCCESS: u8 = 0x04;
/// Clientbound 754: Join Game.
pub const PK_JOIN_GAME: u8 = 0x25;
/// Clientbound 754: Player Position And Look.
pub const PK_POSITION: u8 = 0x35;
/// Clientbound 754: Keep Alive.
pub const PK_KEEPALIVE: u8 = 0x1F;
/// Clientbound 754: Disconnect (kick).
pub const PK_KICK: u8 = 0x19;

/// Scrie un VarInt în `buf`, începând de la `*off`. Returnează bytes scrise
/// (0 dacă buffer-ul e prea mic — apelantul mărește, noi nu alocăm).
pub fn put_varint(buf: &mut [u8], off: &mut usize, v: u32) -> usize {
    let mut n = 0;
    let mut v = v;
    loop {
        if *off >= buf.len() {
            return n;
        }
        let b = (v & 0x7F) as u8;
        v >>= 7;
        if v != 0 {
            buf[*off] = b | 0x80;
        } else {
            buf[*off] = b;
            *off += 1;
            return n + 1;
        }
        *off += 1;
        n += 1;
    }
}

/// Câte bytes ocupă un VarInt (folosit pentru prefixul de lungime).
pub fn varint_len(v: u32) -> usize {
    let mut l = 1;
    let mut v = v >> 7;
    while v != 0 {
        l += 1;
        v >>= 7;
    }
    l
}

/// Scrie un string MC (prefix VarInt + bytes UTF-8), fără alocare.
fn put_string(buf: &mut [u8], off: &mut usize, s: &str) {
    let b = s.as_bytes();
    put_varint(buf, off, b.len() as u32);
    let n = (buf.len() - *off).min(b.len());
    buf[*off..*off + n].copy_from_slice(&b[..n]);
    *off += n;
}

/// Login Success: UUID (16 bytes) + username.
pub fn login_success(buf: &mut [u8], uuid: &[u8; 16], name: &str) -> usize {
    let mut off = 1; // rezervă 1 byte pentru packet id (0x04)
    buf[0] = PK_LOGIN_SUCCESS;
    if buf.len() >= off + 16 {
        buf[off..off + 16].copy_from_slice(uuid);
        off += 16;
    }
    put_string(buf, &mut off, name);
    // frame prefix: mutăm [id..off] cu prefixul necesar
    shift_with_prefix(buf, off)
}

/// Join Game 754: entityId, gamemode, dimension, difficulty, maxPlayers,
/// levelType, viewDistance, reducedDebug. Limbo = survival(0)? Nu: gamemode 3
/// (spectator) e cel mai safe — clientul nu poate interacționa.
pub fn join_game_754(buf: &mut [u8], entity_id: i32) -> usize {
    buf[0] = PK_JOIN_GAME;
    let mut off = 1;
    let push = |buf: &mut [u8], off: &mut usize, src: &[u8]| {
        let n = (buf.len() - *off).min(src.len());
        buf[*off..*off + n].copy_from_slice(&src[..n]);
        *off += n;
    };
    push(buf, &mut off, &entity_id.to_be_bytes());
    push(buf, &mut off, &[3]); // gamemode spectator
    push(buf, &mut off, &0i32.to_be_bytes()); // dimension overworld
    push(buf, &mut off, &[1]); // difficulty normal
    push(buf, &mut off, &[100]); // max players
    put_string(buf, &mut off, "flat");
    push(buf, &mut off, &[8]); // view distance
    push(buf, &mut off, &[0]); // reduced debug off
    shift_with_prefix(buf, off)
}

/// Player Position And Look (0x35): x,y,z, yaw, pitch, flags, teleportId.
pub fn position_754(buf: &mut [u8], x: f64, y: f64, z: f64, yaw: f32, pitch: f32, tp_id: u32) -> usize {
    buf[0] = PK_POSITION;
    let mut off = 1;
    for v in [x.to_be_bytes(), y.to_be_bytes(), z.to_be_bytes()].iter() {
        buf[off..off + 8].copy_from_slice(v);
        off += 8;
    }
    buf[off..off + 4].copy_from_slice(&yaw.to_be_bytes());
    off += 4;
    buf[off..off + 4].copy_from_slice(&pitch.to_be_bytes());
    off += 4;
    buf[off] = 0; // flags: absolute
    off += 1;
    off += put_varint(buf, &mut off, tp_id);
    shift_with_prefix(buf, off)
}

/// Keep Alive (0x1F): token u64. Îl refolosim round-robin (clientul răspunde
/// cu același token; noi doar verificăm că răspunde, nu ce token).
pub fn keepalive_754(buf: &mut [u8], token: u64) -> usize {
    buf[0] = PK_KEEPALIVE;
    buf[1..9].copy_from_slice(&token.to_be_bytes());
    shift_with_prefix(buf, 9)
}

/// Disconnect (0x19) cu mesaj JSON text component.
pub fn kick_754(buf: &mut [u8], json: &str) -> usize {
    buf[0] = PK_KICK;
    let mut off = 1;
    put_string(buf, &mut off, json);
    shift_with_prefix(buf, off)
}

/// Mesajul standard de reconectare (identic politicile PicoLimbo):
/// clientul reapasă join și backend-ul e gata.
pub const RECONNECT_JSON: &str = "{\"text\":\"\\u00a7aServerul e gata! \\u00a7fReconnecteaza-te acum \\u00a77(gata in cateva secunde)\"}";

fn shift_with_prefix(buf: &mut [u8], payload_end: usize) -> usize {
    // payload-ul (id+body) e la [1..payload_end]; îl mutăm în față cu
    // prefixul de lungime și scriem prefixul — totul in-place, zero alocare.
    let inner = payload_end - 1;
    let prefix = varint_len(inner as u32);
    // copiem payload-ul cu `prefix` bytes înainte (overlap-safe: copy din
    // spate în față nu e necesar aici pentru că prefix < 1 + ... hmm)
    buf.copy_within(1..payload_end, prefix);
    let mut off = 0;
    put_varint(buf, &mut off, inner as u32);
    prefix + inner
}

/// Starea unui client ținut în limbo. `tick` e apelat de gate la fiecare
/// secundă și scrie în `out` pachetul care trebuie trimis (keepalive sau
/// kick); returnează bytes scrise (0 = nimic de trimis).
#[derive(Clone, Copy, Debug)]
pub struct Session {
    pub joined: bool,
    pub last_sent_ms: u64,
    pub last_pong_ms: u64,
    pub token: u64,
}

impl Session {
    pub fn new(now_ms: u64) -> Self {
        Self {
            joined: false,
            last_sent_ms: now_ms,
            last_pong_ms: now_ms,
            token: now_ms,
        }
    }

    /// Ce face limbo-ul la momentul `now_ms`. Out minim 64 bytes.
    /// 0 = taci; >0 = trimite; kick = clientul a expirat (45s fără pong).
    pub fn tick(&mut self, now_ms: u64, buf: &mut [u8]) -> usize {
        if now_ms.saturating_sub(self.last_pong_ms) > TIMEOUT_MS {
            return kick_754(buf, RECONNECT_JSON);
        }
        if !self.joined {
            self.joined = true;
            self.last_sent_ms = now_ms;
            return join_game_754(buf, 0x4F_58_49); // "OXI"
        }
        if now_ms.saturating_sub(self.last_sent_ms) >= KEEPALIVE_MS {
            self.last_sent_ms = now_ms;
            self.token = self.token.wrapping_add(1);
            return keepalive_754(buf, self.token);
        }
        0
    }

    /// Clientul a răspuns la keepalive.
    pub fn pong(&mut self, now_ms: u64) {
        self.last_pong_ms = now_ms;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varint_edges() {
        let mut b = [0u8; 5];
        for (v, want_len) in [(0u32, 1), (1, 1), (127, 1), (128, 2), (16383, 2), (16384, 3), (u32::MAX, 5)] {
            let mut off = 0;
            let n = put_varint(&mut b, &mut off, v);
            assert_eq!(n, want_len, "varint {v}");
            assert_eq!(varint_len(v), want_len);
        }
    }

    #[test]
    fn keepalive_frame_exact_shape() {
        let mut b = [0u8; 64];
        let n = keepalive_754(&mut b, 0x1234_5678_9ABC_DEF0);
        // inner = 1 (id) + 8 (token) = 9 -> prefix 1
        assert_eq!(n, 10);
        assert_eq!(b[0], 9, "prefix de lungime");
        assert_eq!(b[1], PK_KEEPALIVE);
        assert_eq!(b[2..10], 0x1234_5678_9ABC_DEF0u64.to_be_bytes());
    }

    #[test]
    fn join_game_shape_754() {
        let mut b = [0u8; 128];
        let n = join_game_754(&mut b, 7919);
        assert!(n > 20, "join game are {n} bytes");
        // găsește id-ul: după prefix
        let inner = (b[0] & 0x7F) as usize;
        let start = varint_len(inner as u32);
        assert_eq!(b[start], PK_JOIN_GAME);
        // entityId imediat după id
        let eid = i32::from_be_bytes([b[start + 1], b[start + 2], b[start + 3], b[start + 4]]);
        assert_eq!(eid, 7919);
        assert_eq!(b[start + 5], 3, "spectator: clientul nu interactioneaza");
    }

    #[test]
    fn session_lifecycle_no_jvm() {
        let mut b = [0u8; 128];
        let mut s = Session::new(0);
        // tick 1: join game
        let n = s.tick(0, &mut b);
        assert!(n > 0, "prima tura = join game");
        // în fereastra de 10s: taci
        assert_eq!(s.tick(5_000, &mut b), 0);
        assert_eq!(s.tick(9_999, &mut b), 0);
        // la 10s: keepalive
        let n = s.tick(10_000, &mut b);
        assert!(n > 0);
        let inner = b[0] as usize;
        assert_eq!(b[varint_len(inner as u32)], PK_KEEPALIVE);
        s.pong(10_500);
        // pong târziu dar în timeout: taci apoi keepalive la 20s
        assert_eq!(s.tick(15_000, &mut b), 0);
        assert!(s.tick(20_000, &mut b) > 0);
        // fără pong 45s: kick cu mesaj de reconectare
        let n = s.tick(70_000, &mut b);
        assert!(n > 0);
        let inner = b[0] as usize;
        assert_eq!(b[varint_len(inner as u32)], PK_KICK);
        let text = core::str::from_utf8(&b[varint_len(inner as u32)..n]).expect("kick e utf8");
        assert!(text.contains("Reconnecteaza"), "mesajul de reconectare e în pachet");
    }

    #[test]
    fn login_success_shape() {
        let mut b = [0u8; 128];
        let uuid = [7u8; 16];
        let n = login_success(&mut b, &uuid, "Player123");
        let inner = (b[0] & 0x7F) as usize;
        let start = varint_len(inner as u32);
        assert_eq!(b[start], PK_LOGIN_SUCCESS);
        assert_eq!(&b[start + 1..start + 17], &uuid);
        // string prefix după UUID
        let slen = b[start + 17] as usize;
        assert_eq!(slen, "Player123".len());
    }
}
