//! NBT tape kernel (#30) — loop 162, the "best of" adoption, stable-Rust.
//!
//! The fastest NBT parser in the Rust ecosystem is simdnbt (MIT, 4.30 GiB/s
//! borrow vs fastnbt 160 MiB/s — simdnbt's own README benchmark), but it is
//! NIGHTLY-ONLY (E0554 `#![feature]` + unstable allocator_api — proven in
//! our CI on both 0.6 and 0.11). The honest stable adoption: this clean-room
//! tape walk — same technique family (linear scan, zero allocation, full
//! bounds checks) — verifying chunk/level/entity NBT payloads BEFORE Java
//! deserializes them into a tree. simdnbt stays a watch item for a future
//! nightly lane.
//!
//! The verification pass is the crash guard for the hybrid class
//! "entity tick causes crash server" (Mohist #1601) and the Oxide-class
//! "this build may delete your worlds": malformed NBT from a bad mod write
//! is caught here, in Rust, before it can corrupt Java's tree.

/// OK.
pub const OK: i32 = 0;
/// Data shorter than a minimal root compound.
pub const ERR_LEN: i32 = -1;
/// out slice cannot hold the result byte.
pub const ERR_OUT: i32 = -3;

/// Parsed fine.
pub const O_VALID: u8 = 1;
/// Refused (truncated, bad tag, etc.).
pub const O_INVALID: u8 = 0;

/// Maximum nesting depth (real worlds are < 40; 128 is generous).
const MAX_DEPTH: u32 = 128;

/// One verification pass over a whole NBT payload.
pub fn verify_nbt(data: &[u8], out: &mut [u8]) -> i32 {
    if out.is_empty() {
        return ERR_OUT;
    }
    if data.len() < 4 {
        out[0] = O_INVALID;
        return OK;
    }
    out[0] = if walk_root(data) { O_VALID } else { O_INVALID };
    OK
}

/// Root: TAG_Compound + root name + named tags until TAG_End.
fn walk_root(d: &[u8]) -> bool {
    if d[0] != 0x0A {
        return false;
    }
    let mut off = 3usize; // tag + u16 name length
    off += u16::from_be_bytes([d[1], d[2]]) as usize;
    if off > d.len() {
        return false;
    }
    skip_compound_body(d, &mut off, 0)
}

/// Named tags inside a compound until its TAG_End.
fn skip_compound_body(d: &[u8], off: &mut usize, depth: u32) -> bool {
    loop {
        if *off >= d.len() {
            return false; // ran off the end without TAG_End
        }
        let tag = d[*off];
        *off += 1;
        if tag == 0x00 {
            return true; // TAG_End closes this compound
        }
        if *off + 2 > d.len() {
            return false;
        }
        let name_len = u16::from_be_bytes([d[*off], d[*off + 1]]) as usize;
        *off += 2 + name_len;
        if *off > d.len() || depth >= MAX_DEPTH {
            return false;
        }
        if !skip_value(d, off, tag, depth + 1) {
            return false;
        }
    }
}

/// Skip ONE unnamed value of type `tag` starting at `*off`. Bounds-checked
/// everywhere; never builds anything. False = malformed.
fn skip_value(d: &[u8], off: &mut usize, tag: u8, depth: u32) -> bool {
    match tag {
        0x01 => fixed(d, off, 1),                       // byte
        0x02 => fixed(d, off, 2),                       // short
        0x03 | 0x05 => fixed(d, off, 4),                // int | float
        0x04 | 0x06 => fixed(d, off, 8),                // long | double
        0x07 => len_prefixed(d, off, 4, 1),             // byte array (i32 n, n bytes)
        0x08 => len_prefixed(d, off, 2, 1),             // string (u16 n, n bytes)
        0x0B => len_prefixed(d, off, 4, 4),             // int array
        0x0C => len_prefixed(d, off, 4, 8),             // long array
        0x09 => {
            // list: elem type u8 + count i32 + count unnamed values
            if !fixed(d, off, 5) {
                return false;
            }
            let elem = d[*off - 5];
            let n = i32::from_be_bytes([
                d[*off - 4],
                d[*off - 3],
                d[*off - 2],
                d[*off - 1],
            ]);
            if n <= 0 {
                return true; // empty (vanilla allows elem=0 only when empty)
            }
            if elem == 0x00 || depth >= MAX_DEPTH {
                return false;
            }
            for _ in 0..n {
                if !skip_value(d, off, elem, depth + 1) {
                    return false;
                }
            }
            true
        }
        0x0A => {
            // unnamed compound: body until TAG_End
            if depth >= MAX_DEPTH {
                return false;
            }
            skip_compound_body(d, off, depth + 1)
        }
        _ => false, // unknown tag = malformed
    }
}

/// Consume `n` bytes if available.
fn fixed(d: &[u8], off: &mut usize, n: usize) -> bool {
    if *off + n > d.len() {
        return false;
    }
    *off += n;
    true
}

/// Consume a length prefix (`plen` bytes) plus `count * elem` bytes.
fn len_prefixed(d: &[u8], off: &mut usize, plen: usize, elem: usize) -> bool {
    if !fixed(d, off, plen) {
        return false;
    }
    let start = *off - plen;
    let count = if plen == 4 {
        u32::from_be_bytes([d[start], d[start + 1], d[start + 2], d[start + 3]]) as usize
    } else {
        u16::from_be_bytes([d[start], d[start + 1]]) as usize
    };
    let total = count.saturating_mul(elem);
    if total > d.len() - *off {
        return false;
    }
    *off += total;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal VALID root compound: TAG_Compound(0x0A), empty name, TAG_End.
    const VALID_EMPTY: &[u8] = &[0x0A, 0x00, 0x00, 0x00];

    #[test]
    fn valid_minimal_root_parses() {
        let mut out = [0u8; 1];
        assert_eq!(verify_nbt(VALID_EMPTY, &mut out), OK);
        assert_eq!(out[0], O_VALID);
    }

    #[test]
    fn truncated_root_refused() {
        let mut out = [0u8; 1];
        assert_eq!(verify_nbt(&[0x0A, 0x00, 0x00], &mut out), OK);
        assert_eq!(out[0], O_INVALID);
    }

    #[test]
    fn garbage_first_tag_refused() {
        let mut out = [0u8; 1];
        assert_eq!(verify_nbt(&[0x7F, 0x7F, 0x7F, 0x7F], &mut out), OK);
        assert_eq!(out[0], O_INVALID);
    }

    #[test]
    fn root_with_int_named_tag_is_valid() {
        // root(0x0A,"") + tag 0x03 int, name "a" (1 byte), 4 bytes payload, End
        let data = [
            0x0A, 0x00, 0x00, // root, empty name
            0x03, 0x00, 0x01, b'a', 0x00, 0x00, 0x00, 0x07, // int a=7
            0x00, // end
        ];
        let mut out = [0u8; 1];
        assert_eq!(verify_nbt(&data, &mut out), OK);
        assert_eq!(out[0], O_VALID);
    }

    #[test]
    fn string_truncated_refused() {
        // root + string claiming 100 bytes but 3 present, then end
        let data = [
            0x0A, 0x00, 0x00,
            0x08, 0x00, 0x01, b's', 0x00, 0x64, 0x01, 0x02, 0x03,
            0x00,
        ];
        let mut out = [0u8; 1];
        assert_eq!(verify_nbt(&data, &mut out), OK);
        assert_eq!(out[0], O_INVALID);
    }

    #[test]
    fn list_of_ints_valid_and_truncated_invalid() {
        // list of 2 ints (elem 0x03): 0x09, elem, count=2, 8 bytes
        let ok_data = [
            0x0A, 0x00, 0x00,
            0x09, 0x00, 0x01, b'l', 0x03, 0x00, 0x00, 0x00, 0x02,
            0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x02,
            0x00,
        ];
        let bad_data = [
            0x0A, 0x00, 0x00,
            0x09, 0x00, 0x01, b'l', 0x03, 0x00, 0x00, 0x00, 0x02,
            0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, // 1 of 2 ints missing
            0x00,
        ];
        let mut out = [0u8; 1];
        assert_eq!(verify_nbt(&ok_data, &mut out), OK);
        assert_eq!(out[0], O_VALID);
        assert_eq!(verify_nbt(&bad_data, &mut out), OK);
        assert_eq!(out[0], O_INVALID);
    }

    #[test]
    fn nested_compound_valid() {
        // root + nested compound "c" (with int + end) + end
        let data = [
            0x0A, 0x00, 0x00,
            0x0A, 0x00, 0x01, b'c',
            0x03, 0x00, 0x01, b'i', 0x00, 0x00, 0x00, 0x01,
            0x00, // end of nested
            0x00, // end of root
        ];
        let mut out = [0u8; 1];
        assert_eq!(verify_nbt(&data, &mut out), OK);
        assert_eq!(out[0], O_VALID);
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

    /// Deterministic fuzz (no external crate): 20k pseudo-random payloads of
    /// varied length must NEVER panic (the walk is bounds-checked by
    /// construction) and must always produce an answer byte.
    #[test]
    fn fuzz_never_panics() {
        let mut seed: u64 = 0x4f58_4944; // "OXID"-ish deterministic start
        let mut buf = vec![0u8; 512];
        let mut out = [0u8; 1];
        for _ in 0..20_000 {
            let len = 4 + (seed % 32) as usize;
            for b in buf[..len].iter_mut() {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                *b = (seed >> 33) as u8;
            }
            let rc = verify_nbt(&buf[..len], &mut out);
            assert!(rc == OK);
        }
    }
}

mod jni;
