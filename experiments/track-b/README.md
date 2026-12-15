# Track B — pinned Feather plus experimental Forge login replay

`bash tools/track-b/prepare_feather.sh` fetches Feather and its pinned submodule
into a **new** ignored `build/track-b/feather` directory, then applies our
`overlay/forge_replay.rs` integration. It refuses to overwrite an existing
checkout and never opens a world. Build from that directory with
`cargo build --locked -p feather-server`. See `docs/TRACK-B-GAPS.md` before
trying any client. No live server, world or credentials should be used.

License provenance is in `docs/THIRD-PARTY.md`. All integrations are untested.

## Forge mod-list negotiation probe (experimental)

Set `OXI_FORGE_PROBE` to a private, local JSON file to enable an initial FML2
mod-list exchange instead of transcript replay. Its schema is:

```json
{"mods":[],"channels":{},"registries":[],"required_client_mods":[],"required_client_channels":{}}
```

Fill the server advertisement and expected client entries from the actual
isolated Forge 36.2.42 server, not assumptions or public pack uploads. Required
entries are an explicit probe policy, **not** Forge's complete version rules.
Client reply is bounded and parsed; names and payloads are not logged. The
probe **always disconnects before LoginSuccess**, even if the reply parses:
registry snapshots, channel-specific mod traffic, JVM mod execution and plugin
compatibility are missing. It has not been tested with a real Forge client.
With no probe configured, the previous opt-in strict replay behavior remains.
Never run on a live world or public server.

The empty example at `experiments/track-b/forge-probe.example.json` is only a
schema illustration, not a real Forge or CUANTIC configuration. Keep actual
advertisements and captures outside the repository.

If you already have a private transcript in the replay format, use
`python3 tools/track-b/make_probe_config.py --transcript /private/capture.json --output /private/probe.json`
to extract its server mod-list advertisement into a new private file outside
this repository. The tool refuses to overwrite existing files. Client-side
requirements remain empty until reviewed; it does not capture traffic or infer
that the mods work. Do not publish transcripts or extracted configuration.
