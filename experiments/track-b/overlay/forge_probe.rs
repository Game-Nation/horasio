//! Experimental Forge 1.16.5 mod-list negotiation probe. It always stops before
//! LoginSuccess because registries, mod execution, and plugin support are absent.
use anyhow::{bail, Context};
use protocol::{packets::server::LoginPluginRequest, ClientLoginPacket, ServerLoginPacket};
use serde::Deserialize;
use std::{collections::BTreeMap, env, fs, io::Read, time::Duration};
use crate::connection_worker::Worker;

#[path = "forge_wire.rs"]
mod forge_wire;
use forge_wire::{LIMIT, MAX_TEXT};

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

fn count(n: usize) -> anyhow::Result<u32> {
    forge_wire::count(n).map_err(anyhow::Error::msg)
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
fn read_text(input: &mut &[u8]) -> anyhow::Result<String> {
    let n = read_int(input)? as usize;
    if n > MAX_TEXT || n > input.len() { bail!("invalid Forge string size"); }
    let (value, rest) = input.split_at(n);
    *input = rest;
    Ok(std::str::from_utf8(value).context("invalid Forge UTF-8")?.to_owned())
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
    forge_wire::mod_list(&config.mods, &config.channels, &config.registries)
        .map_err(anyhow::Error::msg)
}
fn check_reply(data: &[u8], config: &Config) -> anyhow::Result<()> {
    if data.len() > LIMIT { bail!("Forge reply too large"); }
    let mut input = data;
    if read_text(&mut input)? != "fml:handshake" { bail!("unexpected Forge reply channel"); }
    let inner_len = read_int(&mut input)? as usize;
    if inner_len != input.len() { bail!("invalid Forge wrapper length"); }
    if read_int(&mut input)? != 2 { bail!("unexpected Forge reply kind"); }
    let (mods, channels, _registries) = forge_wire::read_reply_body(&mut input).map_err(anyhow::Error::msg)?;
    if !input.is_empty() { bail!("trailing Forge reply bytes"); }
    for required in &config.required_client_mods {
        if !mods.contains(required) { bail!("required Forge client mod missing"); }
    }
    let mut required = BTreeMap::new();
    for (name, marker) in &config.required_client_channels {
        let name = forge_wire::resource(name).map_err(anyhow::Error::msg)?;
        if required.insert(name, marker).is_some() { bail!("duplicate canonical required Forge channel"); }
    }
    for (name, marker) in required {
        if channels.get(&name) != Some(marker) { bail!("required Forge client channel differs"); }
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
        let expected: &[u8] = b"\x0dfml:handshake\x26\x01\x01\x03mod\x01\x0dminecraft:foo\x011\x01\x0dminecraft:reg";
        assert_eq!(mod_list(&sample_config()).unwrap().as_slice(), expected);
    }

    #[test]
    fn accepts_matching_reply_and_rejects_policy_mismatch() {
        let reply = b"\x0dfml:handshake\x14\x02\x01\x03mod\x01\x03foo\x011\x01\x03reg\x011";
        assert!(check_reply(reply, &sample_config()).is_ok());
        let canonical = b"\x0dfml:handshake\x1e\x02\x01\x03mod\x01\x0dminecraft:foo\x011\x01\x03reg\x011";
        assert!(check_reply(canonical, &sample_config()).is_ok());
        let mut aliases = sample_config();
        aliases.required_client_channels.insert("minecraft:foo".into(), "1".into());
        assert!(check_reply(canonical, &aliases).is_err());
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
        // foo and minecraft:foo are the same ResourceLocation in Forge.
        let alias = b"\x0dfml:handshake\x1a\x02\x00\x02\x03foo\x011\x0dminecraft:foo\x012\x00";
        assert!(check_reply(alias, &config).is_err());
    }
}
