#!/usr/bin/env python3
"""Apply the small Track B integration to the pinned Apache-2.0 Feather source."""
from pathlib import Path
import shutil
import sys

root = Path(sys.argv[1]).resolve()
source = root / 'feather/server/src/initial_handler.rs'
text = source.read_text()

def replace(before, after):
    global text
    n = text.count(before)
    if n != 1:
        raise SystemExit(f'pinned Feather source did not match overlay ({n} matches): {before!r}')
    text = text.replace(before, after, 1)

replace('mod proxy;\n', 'mod proxy;\nmod forge_replay;\nmod forge_probe;\n')
replace('            handle_login(worker, proxy_data).await', '''            let forge = handshake.server_address.split('\\0').any(|part| part == "FML2" || part == "FML3");
            handle_login(worker, proxy_data, forge).await''')
replace('''    mut proxy_data: Option<ProxyData>,
) -> anyhow::Result<InitialHandling> {''', '''    mut proxy_data: Option<ProxyData>,
    forge: bool,
) -> anyhow::Result<InitialHandling> {''')
replace('enable_encryption(worker, login_start.name).await', 'enable_encryption(worker, login_start.name, forge).await')
replace('finish_login(worker, profile).await', 'finish_login(worker, profile, forge).await')
replace('''    username: String,
) -> anyhow::Result<InitialHandling> {
    log::debug!("Authenticating {}", username);''', '''    username: String,
    forge: bool,
) -> anyhow::Result<InitialHandling> {
    log::debug!("Authenticating {}", username);''')
replace('finish_login(worker, response).await', 'finish_login(worker, response, forge).await')
replace('''    response: AuthResponse,
) -> anyhow::Result<InitialHandling> {
    enable_compression(worker).await?;''', '''    response: AuthResponse,
    forge: bool,
) -> anyhow::Result<InitialHandling> {
    enable_compression(worker).await?;
    if forge {
        if std::env::var_os("OXI_FORGE_PROBE").is_some() { forge_probe::run(worker).await?; }
        else { forge_replay::run(worker).await?; }
    }''')
overlay = Path(__file__).resolve().parents[2] / 'experiments/track-b/overlay/forge_replay.rs'
probe = overlay.parent / 'forge_probe.rs'
wire = overlay.parent / 'forge_wire.rs'
target = source.parent / 'initial_handler/forge_replay.rs'
probe_target = source.parent / 'initial_handler/forge_probe.rs'
wire_target = source.parent / 'initial_handler/forge_wire.rs'
region_source = root / 'feather/base/src/anvil/region.rs'
region_text = region_source.read_text()
region_anchor = '''        // Read `len` bytes into memory.
        let mut buf = vec![0u8; len as usize];'''
region_replacement = '''        // Experimental OxiHybrid guard: reject reads across the allocated chunk sectors.
        if !region_length::record_fits(len, self.header.location_for_chunk(pos).0.count) {
            return Err(Error::Header("Chunk length exceeds its allocated sectors"));
        }

        // Read `len` bytes into memory.
        let mut buf = vec![0u8; len as usize];'''
if region_text.count(region_anchor) != 1 or region_text.count('use crate::{') != 1:
    raise SystemExit('pinned Feather region source did not match overlay')
region_text = region_text.replace('use crate::{', 'mod region_length;\n\nuse crate::{', 1).replace(region_anchor, region_replacement, 1)
region_target = region_source.parent / 'region/region_length.rs'
if any(p.exists() for p in (target, probe_target, wire_target, region_target)):
    raise SystemExit('overlay target already exists; refusing to overwrite')
# All content checks happen before any write. Upstream has no region/ directory.
region_target.parent.mkdir(exist_ok=True)
source.write_text(text)
region_source.write_text(region_text)
shutil.copyfile(overlay, target)
shutil.copyfile(probe, probe_target)
shutil.copyfile(wire, wire_target)
shutil.copyfile(overlay.parent / 'region_length.rs', region_target)
print('Applied Track B experimental Forge and Anvil guards; not tested.')
