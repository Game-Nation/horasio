# Daily log

## Track B integration

- Added pinned Feather preparation and an experimental strict Forge login-plugin
  transcript replay overlay. The replay is not the Forge handshake in full,
  does not execute mods, and has not been tested.
- Existing load tests were cancelled when the owner requested no more tests.
  Previously completed 100-connection synthetic protocol-only diagnostic:
  https://github.com/iZentric/horasio/actions/runs/49524628577 — 100 connected
  at the end of 240s, p95 tick-method 60.190 ms. Simplified motion, not real
  Forge clients, no 24h proof; CPU affinity was not actually isolated.

## Documentation inventory and oracle infrastructure

- Build-only Feather integration compiled: https://github.com/iZentric/horasio/actions/runs/49527595084.
  This is not a server start, Forge join or performance result.
- Inventoried 1,217 Markdown blobs across the 21 GitHub catalog projects.
  Byte-level scan is not a full semantic review; Oxide recursive list remains open.
- Added partial port ledger and a proposed real PacketBuffer Java oracle / Rust
  probe, issue https://github.com/iZentric/horasio/issues/11. Not run yet under
  the owner's no-tests-until-the-end instruction.
