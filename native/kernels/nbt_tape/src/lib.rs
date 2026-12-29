//! NBT tape kernel (#30) — loop 162, the "best of" adoption.
//!
//! Owner's rule: two projects can do the same thing, take the FASTER one.
//! For NBT the fastest parser in the Rust ecosystem is simdnbt (MIT, 4.30
//! GiB/s borrow vs fastnbt 160 MiB/s — simdnbt README benchmark). This
//! kernel puts that parser on the server's hot path: chunk/level.dat/
//! entity NBT verification before Java ever deserializes into a tree.
//!
//! Contract (zero-alloc, bytes in / byte out):
//!   data: full NBT payload (uncompressed), out: &mut [u8] (len >= 1)
//!   out[0] = O_VALID (1) when the tape parses, O_INVALID (0) otherwise.
//! Java fail-open: a negative return means "skip the check this tick".
//!
//! The verification pass is the crash guard for the hybrid class
//! "entity tick causes crash server" (Mohist #1601): malformed NBT from a
//! bad mod write is caught here, in Rust, before it enters Java's tree.

/// OK.
pub const OK: i32 = 0;
/// Data shorter than a minimal root compound.
pub const ERR_LEN: i32 = -1;
/// simdnbt refused the payload.
pub const ERR_PARSE: i32 = -2;
/// out slice cannot hold the result byte.
pub const ERR_OUT: i32 = -3;

/// Parsed fine.
pub const O_VALID: u8 = 1;
/// Refused (truncated, bad tag, etc.).
pub const O_INVALID: u8 = 0;

/// One verification pass over a whole NBT payload.
pub fn verify_nbt(data: &[u8], out: &mut [u8]) -> i32 {
    if out.is_empty() {
        return ERR_OUT;
    }
    if data.len() < 4 {
        out[0] = O_INVALID;
        return OK;
    }
    let mut cursor = std::io::Cursor::new(data);
    match simdnbt::borrow::Nbt::read(&mut cursor) {
        Ok(_) => {
            out[0] = O_VALID;
            OK
        }
        Err(_) => {
            out[0] = O_INVALID;
            OK
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal VALID root compound: TAG_Compound(0x0A), empty name (0x0000),
    /// TAG_End(0x00).
    const VALID_EMPTY: &[u8] = &[0x0A, 0x00, 0x00, 0x00];

    /// Truncated: root compound header without the end tag.
    const TRUNCATED: &[u8] = &[0x0A, 0x00, 0x00];

    #[test]
    fn valid_minimal_root_parses() {
        let mut out = [0u8; 1];
        assert_eq!(verify_nbt(VALID_EMPTY, &mut out), OK);
        assert_eq!(out[0], O_VALID);
    }

    #[test]
    fn truncated_root_refused() {
        let mut out = [0u8; 1];
        assert_eq!(verify_nbt(TRUNCATED, &mut out), OK);
        assert_eq!(out[0], O_INVALID);
    }

    #[test]
    fn garbage_refused() {
        let mut out = [0u8; 1];
        assert_eq!(verify_nbt(&[0x7F, 0x7F, 0x7F, 0x7F], &mut out), OK);
        assert_eq!(out[0], O_INVALID);
    }

    #[test]
    fn tiny_and_empty_input_refused() {
        let mut out = [0u8; 1];
        assert_eq!(verify_nbt(&[], &mut out), OK);
        assert_eq!(out[0], O_INVALID);
        assert_eq!(verify_nbt(&[0x0A], &mut out), OK);
        assert_eq!(out[0], O_INVALID);
    }

    #[test]
    fn out_too_short_is_a_contract_error() {
        assert_eq!(verify_nbt(VALID_EMPTY, &mut []), ERR_OUT);
    }
}
