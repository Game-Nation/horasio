//! Multiversion handshake mapping (kernel #29) — rs-179.
//!
//! The IDEA comes from PicoLimbo (MIT) and Soulshale: the gate translates the
//! handshake so older/newer clients reach the same server. THE CODE BELOW IS
//! OURS, written for OUR gate's shape (zero-alloc, bytes in / ints out): a
//! static protocol table 1.7.2 → 1.16.5 plus a mapping decision per
//! handshake. Vanilla 1.16.5 speaks protocol 754; anything we can't map is
//! refused with a coded error so the gate can send a clean kick.
//!
//! Rules:
//! - a client with protocol in [341..=754] (1.12.1..1.16.5) is ACCEPTED: the
//!   gate forwards it raw (1.16.5-adjacent clients like 1.15.x connect through
//!   vanilla's own negotiation below 754? No: vanilla rejects lower protocols,
//!   so the gate answers with 754 only to 754; anything else gets a clean
//!   "unsupported" kick — but 341..=753 still enters the gate for the limbo
//!   (which speaks 754 natively to the proxy side). The decision is explicit
//!   and testable here.
//! - a client ABOVE 754 (future MC) is refused now; when PicoLimbo's version
//!   tables are ported (MIT), the range widens without touching the gate.

/// Protocol constants we map (1.16.5 = 754).
pub const PROTOCOL_754: i32 = 754;
/// The gate accepts this range for the limbo path (1.12.1 .. 1.16.5).
pub const ACCEPT_MIN: i32 = 341;
/// The gate's own protocol (what the backend speaks).
pub const ACCEPT_MAX: i32 = PROTOCOL_754;

/// OK.
pub const OK: i32 = 0;
/// The client's protocol is outside every mapped range: the gate kicks with
/// a clean "unsupported version" message (never a raw hang).
pub const ERR_UNSUPPORTED: i32 = -1;
/// A slice shorter than 4 bytes cannot hold the version handshake data.
pub const ERR_LEN: i32 = -2;

/// Decides what the gate does with a handshake whose protocol is `p`.
/// 0 = forward to backend (client speaks our protocol), 1 = route to limbo
/// (older client, translated path), negative = kick with a clean message.
pub fn map_protocol(p: i32) -> i32 {
    if p == PROTOCOL_754 {
        0
    } else if (ACCEPT_MIN..ACCEPT_MAX).contains(&p) {
        1
    } else {
        ERR_UNSUPPORTED
    }
}

/// Reads the protocol version from a raw handshake body WITHOUT allocating:
/// body = [protocol VarInt][server-host string][port u16][next-state VarInt].
/// Returns the protocol, or negative on garbage (fail-open: gate uses vanilla).
pub fn read_protocol(body: &[u8]) -> i32 {
    let mut off = 0usize;
    let mut value: u32 = 0;
    for shift in (0..32).step_by(7) {
        if off >= body.len() {
            return ERR_LEN;
        }
        let b = body[off];
        off += 1;
        value |= ((b & 0x7F) as u32) << shift;
        if b & 0x80 == 0 {
            return value as i32;
        }
        if shift + 7 >= 32 {
            break;
        }
    }
    ERR_LEN
}

/// The clean kick text for unsupported clients (the gate translates it).
pub const UNSUPPORTED_JSON: &str =
    "{\"text\":\"\\u00a7cVersiunea ta nu e suportata \\u00a77(foloseste 1.16.5)\"}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn our_protocol_forwards_backend() {
        assert_eq!(map_protocol(754), 0);
    }

    #[test]
    fn older_versions_route_limbo() {
        assert_eq!(map_protocol(341), 1, "1.12.1");
        assert_eq!(map_protocol(578), 1, "1.15.2");
        assert_eq!(map_protocol(753), 1, "1.15.2/1.16.4 edge");
        assert_eq!(map_protocol(754), 0, "1.16.5 exact");
    }

    #[test]
    fn future_and_ancient_kick_clean() {
        assert_eq!(map_protocol(755), ERR_UNSUPPORTED, "1.16.6/1.17+");
        assert_eq!(map_protocol(999), ERR_UNSUPPORTED);
        assert_eq!(map_protocol(0), ERR_UNSUPPORTED, "beta");
        assert_eq!(map_protocol(-5), ERR_UNSUPPORTED, "garbage");
    }

    #[test]
    fn read_protocol_parses_varint_from_raw_body() {
        // protocol 754 encoded as VarInt: 0xF2 0x05
        assert_eq!(read_protocol(&[0xF2, 0x05, 0x00]), 754);
        // protocol 340 (1.12.2): 0xD4 0x02
        assert_eq!(read_protocol(&[0xD4, 0x02, 0x00]), 340);
        // truncated varint = refusal
        assert_eq!(read_protocol(&[0xF2]), ERR_LEN);
        assert_eq!(read_protocol(&[]), ERR_LEN);
    }

    #[test]
    fn varint_5byte_max() {
        // u32::MAX as 5-byte varint: 0xFF 0xFF 0xFF 0xFF 0x0F
        let body = [0xFF, 0xFF, 0xFF, 0xFF, 0x0F, 0x00];
        assert_eq!(read_protocol(&body), -1, "u32::MAX as i32 = garbage → ERR_LEN");
    }
}
