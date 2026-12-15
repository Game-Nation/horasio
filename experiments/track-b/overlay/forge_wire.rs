//! Bounded, experimental FML2 server mod-list encoder; no Forge runtime copied.
use std::collections::{BTreeMap, BTreeSet};

pub const LIMIT: usize = 1024 * 1024;
pub const MAX_ENTRIES: usize = 4096;
pub const MAX_TEXT: usize = 1024;

fn put_int(buf: &mut Vec<u8>, mut n: u32) {
    while n >= 128 { buf.push(((n & 127) as u8) | 128); n >>= 7; }
    buf.push(n as u8);
}
fn put_text(buf: &mut Vec<u8>, text: &str) -> Result<(), &'static str> {
    if text.len() > MAX_TEXT { return Err("Forge probe string too long"); }
    put_int(buf, text.len() as u32);
    buf.extend_from_slice(text.as_bytes());
    if buf.len() > LIMIT { return Err("Forge probe request too large"); }
    Ok(())
}
fn put_mod_text(buf: &mut Vec<u8>, text: &str) -> Result<(), &'static str> {
    // Forge S2CModList passes a 256 UTF-8 byte limit for mod IDs/markers.
    if text.len() > 256 { return Err("Forge mod or marker too long"); }
    put_text(buf, text)
}
pub fn count(n: usize) -> Result<u32, &'static str> {
    if n > MAX_ENTRIES { return Err("Forge probe has too many entries"); }
    Ok(n as u32)
}

/// Match the observed SRG ResourceLocation text form for ASCII identifiers.
/// Empty namespace defaults to minecraft; empty path is accepted by that JAR.
pub fn resource(value: &str) -> Result<String, &'static str> {
    let (namespace, path) = match value.split_once(':') {
        Some(("", path)) => ("minecraft", path),
        Some((namespace, path)) => (namespace, path),
        None => ("minecraft", value),
    };
    let valid = |c: u8| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'_' | b'-' | b'.');
    if !namespace.bytes().all(valid) || !path.bytes().all(|c| valid(c) || c == b'/') {
        return Err("invalid Forge resource location");
    }
    Ok(format!("{}:{}", namespace, path))
}

/// Decode the C2S mod-list body after the discriminator. Deliberate strict
/// resource bounds/UTF-8 and duplicate rejection are not full Java parity.
pub fn read_reply_body(input: &mut &[u8]) -> Result<(Vec<String>, BTreeMap<String, String>, BTreeMap<String, String>), &'static str> {
    fn integer(input: &mut &[u8]) -> Result<u32, &'static str> {
        let mut out = 0u32;
        for n in 0..5 {
            let (&byte, rest) = input.split_first().ok_or("truncated Forge VarInt")?;
            *input = rest;
            if n == 4 && byte & 0xf0 != 0 { return Err("invalid Forge VarInt"); }
            out |= ((byte & 127) as u32) << (n * 7);
            if byte & 128 == 0 { return Ok(out); }
        }
        Err("Forge VarInt too long")
    }
    fn amount(input: &mut &[u8]) -> Result<usize, &'static str> {
        let n = integer(input)? as usize;
        if n > MAX_ENTRIES { return Err("Forge list too large"); }
        Ok(n)
    }
    fn text(input: &mut &[u8], is_mod_text: bool) -> Result<String, &'static str> {
        let n = integer(input)? as usize;
        if n > MAX_TEXT || n > input.len() { return Err("invalid Forge string size"); }
        let (bytes, rest) = input.split_at(n);
        *input = rest;
        let value = std::str::from_utf8(bytes).map_err(|_| "invalid Forge UTF-8")?;
        if is_mod_text && value.encode_utf16().count() > 256 { return Err("Forge string too long"); }
        Ok(value.to_owned())
    }
    fn pairs(input: &mut &[u8]) -> Result<BTreeMap<String, String>, &'static str> {
        let len = amount(input)?;
        let mut values = BTreeMap::new();
        for _ in 0..len {
            let key = resource(&text(input, false)?)?;
            let value = text(input, true)?;
            if values.insert(key, value).is_some() { return Err("duplicate canonical Forge key"); }
        }
        Ok(values)
    }
    let len = amount(input)?;
    let mut mods = Vec::with_capacity(len);
    for _ in 0..len { mods.push(text(input, true)?); }
    Ok((mods, pairs(input)?, pairs(input)?))
}

pub fn mod_list(mods: &[String], channels: &BTreeMap<String, String>, registries: &[String]) -> Result<Vec<u8>, &'static str> {
    let mut out = Vec::new();
    put_int(&mut out, 1);
    put_int(&mut out, count(mods.len())?);
    for item in mods { put_mod_text(&mut out, item)?; }
    put_int(&mut out, count(channels.len())?);
    let mut canonical_channels = BTreeSet::new();
    for (name, marker) in channels {
        let name = resource(name)?;
        if !canonical_channels.insert(name.clone()) { return Err("duplicate canonical Forge channel"); }
        put_text(&mut out, &name)?; put_mod_text(&mut out, marker)?;
    }
    put_int(&mut out, count(registries.len())?);
    for item in registries { put_text(&mut out, &resource(item)?)?; }
    wrap_handshake(&out)
}

/// Wrap an already encoded inner packet; the caller owns the discriminator.
/// Input is borrowed and is not consumed (unlike the Java ByteBuf reader index).
pub fn wrap_handshake(payload: &[u8]) -> Result<Vec<u8>, &'static str> {
    if payload.len() > LIMIT { return Err("Forge wrapper too large"); }
    let mut wrapper = Vec::new();
    put_text(&mut wrapper, "fml:handshake")?;
    put_int(&mut wrapper, payload.len() as u32);
    wrapper.extend_from_slice(payload);
    if wrapper.len() > LIMIT { return Err("Forge wrapper too large"); }
    Ok(wrapper)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wrapper_preserves_payload_and_enforces_frame_limit() {
        let payload = [1u8, 2, 3];
        let wrapper = wrap_handshake(&payload).unwrap();
        assert_eq!(wrapper, b"\x0dfml:handshake\x03\x01\x02\x03");
        assert_eq!(payload, [1, 2, 3]);
        assert!(wrap_handshake(&vec![0; LIMIT]).is_err());
        assert!(wrap_handshake(&vec![0; LIMIT + 1]).is_err());
    }
    #[test]
    fn resource_location_defaults_and_validation() {
        assert_eq!(resource("foo").unwrap(), "minecraft:foo");
        assert_eq!(resource(":foo").unwrap(), "minecraft:foo");
        assert_eq!(resource("x:a/b").unwrap(), "x:a/b");
        assert!(resource("X:bad").is_err());
        assert!(resource("x:extra:colon").is_err());
    }
    #[test]
    fn reply_canonicalizes_and_rejects_bad_or_ambiguous_data() {
        let mut input = &b"\x01\x03mod\x01\x03foo\x011\x01\x04:reg\x012"[..];
        let (mods, channels, regs) = read_reply_body(&mut input).unwrap();
        assert_eq!(mods, vec!["mod"]);
        assert_eq!(channels.get("minecraft:foo").unwrap(), "1");
        assert_eq!(regs.get("minecraft:reg").unwrap(), "2");
        assert!(input.is_empty());
        let mut collision = &b"\x00\x02\x03foo\x011\x0dminecraft:foo\x012\x00"[..];
        assert!(read_reply_body(&mut collision).is_err());
        let mut invalid = &b"\x00\x01\x03BAD\x011\x00"[..];
        assert!(read_reply_body(&mut invalid).is_err());
        let mut malformed = &b"\x01\x01\xff\x00\x00"[..];
        assert!(read_reply_body(&mut malformed).is_err());
        let mut too_long = vec![1, 0x81, 0x02]; // 257 ASCII bytes
        too_long.extend_from_slice(&[b'x'; 257]);
        too_long.extend_from_slice(&[0, 0]);
        assert!(read_reply_body(&mut too_long.as_slice()).is_err());
    }
    #[test]
    fn canonical_alias_collision_is_rejected() {
        let channels = BTreeMap::from([("foo".to_string(), "1".to_string()),
                                      ("minecraft:foo".to_string(), "2".to_string())]);
        assert!(mod_list(&[], &channels, &[]).is_err());
    }
    #[test]
    fn forge_mod_and_marker_limits_count_utf8_bytes() {
        let mut channels = BTreeMap::new();
        channels.insert("x:y".into(), "é".repeat(128));
        assert!(mod_list(&["x".repeat(256)], &channels, &[]).is_ok());
        assert!(mod_list(&["x".repeat(257)], &channels, &[]).is_err());
        channels.insert("x:y".into(), "é".repeat(129));
        assert!(mod_list(&[], &channels, &[]).is_err());
    }
}
