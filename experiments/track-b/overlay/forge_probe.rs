//! Experimental Forge 1.16.5 mod-list negotiation probe. It always stops before
//! LoginSuccess because registries, mod execution, and plugin support are absent.
use anyhow::{bail, Context};
use protocol::{packets::server::LoginPluginRequest, ClientLoginPacket, ServerLoginPacket};
use serde::Deserialize;
use std::{collections::BTreeMap, env, fs, io::Read, time::Duration};
use crate::connection_worker::Worker;

const LIMIT: usize = 1024 * 1024;
const MAX_ENTRIES: usize = 4096;
const MAX_TEXT: usize = 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    // User-supplied server advertisement, not inferred from the client pack.
    mods: Vec<String>,
    channels: BTreeMap<String, String>,
    registries: Vec<String>,
    // Explicit compatibility policy for this experiment, not Forge's rules.
    required_client_mods: Vec<String>,
    required_client_channels: BTreeMap<String, String>,
}

fn put_int(buf: &mut Vec<u8>, mut n: u32) {
    while n >= 128 { buf.push(((n & 127) as u8) | 128); n >>= 7; }
    buf.push(n as u8);
}
fn put_text(buf: &mut Vec<u8>, text: &str) -> anyhow::Result<()> {
    if text.len() > MAX_TEXT { bail!("Forge probe string too long"); }
    put_int(buf, text.len() as u32);
    buf.extend_from_slice(text.as_bytes());
    if buf.len() > LIMIT { bail!("Forge probe request too large"); }
    Ok(())
}
fn count(n: usize) -> anyhow::Result<u32> {
    if n > MAX_ENTRIES { bail!("Forge probe has too many entries"); }
    Ok(n as u32)
}
fn read_int(input: &mut &[u8]) -> anyhow::Result<u32> {
    let mut out = 0u32;
    for n in 0..5 {
        let (&byte, rest) = input.split_first().context("truncated Forge VarInt")?;
        *input = rest;
        if n == 4 && byte & 0xf0 != 0 { bail!("invalid Forge VarInt"); }
        out |= ((byte & 127) as u32) << (n * 7);
        if byte & 128 == 0 { return Ok(out); }
    }
    bail!("Forge VarInt too long")
}
fn read_count(input: &mut &[u8]) -> anyhow::Result<usize> {
    let n = read_int(input)? as usize;
    if n > MAX_ENTRIES { bail!("Forge list too large"); }
    Ok(n)
}
fn read_text(input: &mut &[u8]) -> anyhow::Result<String> {
    let n = read_int(input)? as usize;
    if n > MAX_TEXT || n > input.len() { bail!("invalid Forge string size"); }
    let (value, rest) = input.split_at(n);
    *input = rest;
    Ok(std::str::from_utf8(value).context("invalid Forge UTF-8")?.to_owned())
}
fn read_names(input: &mut &[u8]) -> anyhow::Result<Vec<String>> {
    let len = read_count(input)?;
    let mut names = Vec::with_capacity(len);
    for _ in 0..len { names.push(read_text(input)?); }
    Ok(names)
}
fn read_pairs(input: &mut &[u8]) -> anyhow::Result<BTreeMap<String, String>> {
    let len = read_count(input)?;
    let mut pairs = BTreeMap::new();
    for _ in 0..len {
        let key = read_text(input)?;
        let value = read_text(input)?;
        if pairs.insert(key, value).is_some() { bail!("duplicate Forge key"); }
    }
    Ok(pairs)
}
fn load_config() -> anyhow::Result<Config> {
    let path = env::var("OXI_FORGE_PROBE").context("Forge probe is not configured")?;
    if !fs::metadata(&path).context("Forge probe config unavailable")?.is_file() {
        bail!("Forge probe config must be a regular file");
    }
    let mut data = Vec::new();
    fs::File::open(path)?.take((LIMIT + 1) as u64).read_to_end(&mut data)?;
    if data.len() > LIMIT { bail!("Forge probe config too large"); }
    let config: Config = serde_json::from_slice(&data).context("invalid Forge probe config")?;
    count(config.mods.len())?; count(config.channels.len())?;
    count(config.registries.len())?; count(config.required_client_mods.len())?;
    count(config.required_client_channels.len())?;
    Ok(config)
}
fn mod_list(config: &Config) -> anyhow::Result<Vec<u8>> {
    // FML2: build the inner packet, then wrap it with channel and byte length.
    let mut out = Vec::new();
    put_int(&mut out, 1);
    put_int(&mut out, count(config.mods.len())?);
    for item in &config.mods { put_text(&mut out, item)?; }
    put_int(&mut out, count(config.channels.len())?);
    for (name, marker) in &config.channels { put_text(&mut out, name)?; put_text(&mut out, marker)?; }
    put_int(&mut out, count(config.registries.len())?);
    for item in &config.registries { put_text(&mut out, item)?; }
    let mut wrapper = Vec::new();
    put_text(&mut wrapper, "fml:handshake")?;
    put_int(&mut wrapper, out.len() as u32);
    wrapper.extend_from_slice(&out);
    if wrapper.len() > LIMIT { bail!("Forge wrapper too large"); }
    Ok(wrapper)
}
fn check_reply(data: &[u8], config: &Config) -> anyhow::Result<()> {
    if data.len() > LIMIT { bail!("Forge reply too large"); }
    let mut input = data;
    if read_text(&mut input)? != "fml:handshake" { bail!("unexpected Forge reply channel"); }
    let inner_len = read_int(&mut input)? as usize;
    if inner_len != input.len() { bail!("invalid Forge wrapper length"); }
    if read_int(&mut input)? != 2 { bail!("unexpected Forge reply kind"); }
    let mods = read_names(&mut input)?;
    let channels = read_pairs(&mut input)?;
    let _registries = read_pairs(&mut input)?;
    if !input.is_empty() { bail!("trailing Forge reply bytes"); }
    for required in &config.required_client_mods {
        if !mods.contains(required) { bail!("required Forge client mod missing"); }
    }
    for (name, marker) in &config.required_client_channels {
        if channels.get(name) != Some(marker) { bail!("required Forge client channel differs"); }
    }
    Ok(())
}

pub async fn run(worker: &mut Worker) -> anyhow::Result<()> {
    let config = load_config()?;
    let data = mod_list(&config)?;
    worker.write(ServerLoginPacket::LoginPluginRequest(LoginPluginRequest {
        message_id: 0, channel: "fml:loginwrapper".to_string(), data,
    })).await?;
    let response = tokio::time::timeout(Duration::from_secs(30), worker.read::<ClientLoginPacket>())
        .await.context("Forge probe reply timeout")??;
    match response {
        ClientLoginPacket::LoginPluginResponse(p) if p.message_id == 0 && p.successful => check_reply(&p.data, &config)?,
        _ => bail!("Forge probe received unexpected login response"),
    }
    log::info!("Forge mod-list probe reply accepted; stopping before login because registry sync and mod execution are missing");
    bail!("Forge probe complete; gameplay login deliberately disabled")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_config() -> Config {
        Config {
            mods: vec!["mod".into()],
            channels: BTreeMap::from([("foo".into(), "1".into())]),
            registries: vec!["reg".into()],
            required_client_mods: vec!["mod".into()],
            required_client_channels: BTreeMap::from([("foo".into(), "1".into())]),
        }
    }

    #[test]
    fn mod_list_matches_fixed_synthetic_wire_bytes() {
        let expected: &[u8] = b"\x0dfml:handshake\x12\x01\x01\x03mod\x01\x03foo\x011\x01\x03reg";
        assert_eq!(mod_list(&sample_config()).unwrap().as_slice(), expected);
    }

    #[test]
    fn accepts_matching_reply_and_rejects_policy_mismatch() {
        let reply = b"\x0dfml:handshake\x14\x02\x01\x03mod\x01\x03foo\x011\x01\x03reg\x011";
        assert!(check_reply(reply, &sample_config()).is_ok());
        let mut config = sample_config();
        config.required_client_mods.push("missing".into());
        assert!(check_reply(reply, &config).is_err());
        let mut config = sample_config();
        config.required_client_channels.insert("foo".into(), "2".into());
        assert!(check_reply(reply, &config).is_err());
    }

    #[test]
    fn rejects_truncated_trailing_and_bad_varints() {
        let reply = b"\x0dfml:handshake\x14\x02\x01\x03mod\x01\x03foo\x011\x01\x03reg\x011";
        assert!(check_reply(&reply[..reply.len() - 1], &sample_config()).is_err());
        let mut trailing = reply.to_vec();
        trailing.push(0);
        assert!(check_reply(&trailing, &sample_config()).is_err());
        assert!(read_int(&mut &[0x80, 0x80, 0x80, 0x80, 0x10][..]).is_err());
    }

    #[test]
    fn rejects_duplicate_reply_channel() {
        // Two identical channel names; zero mods and registries.
        let reply = b"\x0dfml:handshake\x10\x02\x00\x02\x03foo\x011\x03foo\x011\x00";
        let unique = b"\x0dfml:handshake\x10\x02\x00\x02\x03foo\x011\x03bar\x011\x00";
        let mut config = sample_config();
        config.required_client_mods.clear();
        config.required_client_channels.clear();
        assert!(check_reply(unique, &config).is_ok());
        assert!(check_reply(reply, &config).is_err());
    }
}
