//! Experimental opt-in Forge login-plugin transcript replay for isolated worlds.
//! No Forge mod execution, dynamic registry adaptation, or gameplay is provided.
use anyhow::{bail, Context};
use protocol::{packets::server::LoginPluginRequest, ClientLoginPacket, ServerLoginPacket};
use serde::Deserialize;
use std::{env, fs};
use std::time::Duration;
use crate::connection_worker::Worker;

#[derive(Deserialize)]
struct Exchange {
    message_id: i32,
    channel: String,
    request: Vec<u8>,
    response: Vec<u8>,
}

/// Fail closed unless a private, user-supplied recorded transcript matches.
/// Strict replay is deliberately not a Forge compatibility claim: responses
/// may be session-dependent and later play packets may still be unsupported.
pub async fn run(worker: &mut Worker) -> anyhow::Result<()> {
    let path = env::var("OXI_FORGE_REPLAY").context("Forge replay is not configured")?;
    let metadata = fs::metadata(&path).context("Forge replay file is unavailable")?;
    if metadata.len() > 8 * 1024 * 1024 { bail!("Forge replay exceeds size limit"); }
    let bytes = fs::read(path).context("cannot read Forge replay")?;
    if bytes.len() > 8 * 1024 * 1024 { bail!("Forge replay exceeds size limit"); }
    let exchanges: Vec<Exchange> = serde_json::from_slice(&bytes).context("invalid Forge replay JSON")?;
    if exchanges.is_empty() || exchanges.len() > 4096 { bail!("invalid Forge replay count"); }
    for e in exchanges {
        if e.channel.is_empty() || e.channel.len() > 128 || e.request.len() > 1024 * 1024 || e.response.len() > 1024 * 1024 {
            bail!("invalid Forge replay packet size");
        }
        worker.write(ServerLoginPacket::LoginPluginRequest(LoginPluginRequest {
            message_id: e.message_id, channel: e.channel, data: e.request,
        })).await?;
        let packet = tokio::time::timeout(Duration::from_secs(30), worker.read::<ClientLoginPacket>())
            .await.context("Forge login response timeout")??;
        match packet {
            ClientLoginPacket::LoginPluginResponse(p)
                if p.message_id == e.message_id && p.successful && p.data == e.response => {}
            _ => bail!("Forge login response differs from recorded transcript"),
        }
    }
    Ok(())
}
