# Track B — pinned Feather plus experimental Forge login replay

`bash tools/track-b/prepare_feather.sh` fetches Feather and its pinned submodule
into a **new** ignored `build/track-b/feather` directory, then applies our
`overlay/forge_replay.rs` integration. It refuses to overwrite an existing
checkout and never opens a world. Build from that directory with
`cargo build --locked -p feather-server`. See `docs/TRACK-B-GAPS.md` before
trying any client. No live server, world or credentials should be used.

License provenance is in `docs/THIRD-PARTY.md`. All integrations are untested.
