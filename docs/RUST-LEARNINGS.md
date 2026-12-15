# Rust and JNI notes (work in progress)

- Batch data across JNI, because per-object crossings and copies may cost more
  than the Rust computation. The existing RustChunk experiment uses one bounded
  array operation and falls back to Java. It has not shown a gameplay win.
- Track B's `forge_replay.rs` uses bounded input sizes and fail-closed exact
  matching. It is an experimental port, not a security or compatibility proof.
- Feather's 1.16.5 protocol and Anvil source are obtained at a fixed revision;
  consult `docs/THIRD-PARTY.md` for license provenance and `docs/TRACK-B-GAPS.md`
  for unimplemented features. External posts and other implementations remain
  to be studied; this file does not claim an exhaustive research review.
