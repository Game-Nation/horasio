# Pumpkin — bounded preliminary study (not server progress)

Pinned [6e03066e62c44b1e64639b3a2c2342bc43f3b967](https://github.com/Pumpkin-MC/Pumpkin/tree/6e03066e62c44b1e64639b3a2c2342bc43f3b967); the pinned root `LICENSE` is GPL-3.0-family (blob `f288702d2fa16d3cdf0035b15a9fcbc552cd88e7`). File, dependency and GPL distribution obligations require review before copying. No Pumpkin code is copied here. This is not a full deep study or evidence of speed.

- **Headless bot:** `tools/pumpkin-headless-client-bot/src/main.rs` (blob `d82a5517915c3de04203ff920d403e58ed887ecb`) starts an in-process Pumpkin server with a temporary world and loopback listener. Its Cargo dependencies use the modern Pumpkin protocol/data; **SKIP as a 1.16.5 Forge client**. The isolated harness concept is a possible independent **REIMPLEMENT**, not a drop-in compatibility test. No bot was launched here.
- **Chunk IO:** `crates/pumpkin-world/src/chunk/format/anvil.rs` (blob `7966febed1953c269257ff54a892aa0166cd1410`) has gzip/zlib/LZ4 handling and uses a current-version world-data constant. **SKIP current-version data/layout** for 1.16.5; review shared IO algorithms and GPL obligations independently before reuse.
- **Build risk:** `crates/pumpkin-data/build.rs` may download and extract a Minecraft 26.4 server datapack when missing. Hosted build is disposable, has no private inputs or uploaded source/binaries, and must not accept the EULA or start a server. No derived game assets are committed.
- **Network/NBT, entity storage, lighting and tick loop:** not yet fully reviewed; no claims or new extracted component/parity test.

Hosted release-build, selected NBT tests and upstream NBT benchmark attempt: [study job](https://github.com/iZentric/horasio/actions/runs/49652740308/job/152929699048). Inspect final job status; no idle RSS (no server launched). No Minecraft 1.16.5 or Forge claim is implied.
