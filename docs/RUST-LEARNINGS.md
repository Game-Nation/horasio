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

## Documentation ideas reviewed (not performance proof)

- Feather emphasizes clean-room implementations and no copied Minecraft source.
  Its 1.16.5 code is Apache-2.0, but subcomponents and dependencies still need
  their own notices before distributing a binary.
- Horizon separates a real Java oracle, a Rust probe and a driver, and treats
  parity as limited to what the harness actually compares. The first proposed
  PacketBuffer harness lives under `tools/parity/`, and is **not yet run**.
- PicoLimbo discusses shifting suitable work to build/startup; this is a design
  option, not evidence that a particular change speeds up this server.
- Soulshale describes tick-by-tick differential scenarios and bounded unsafe
  code; useful ideas for future modded-world parity, not evidence of our parity.
- BeichenMC keeps proprietary runtime data outside the repository; apply that
  principle here without copying or executing upstream setup instructions.

## Additional architecture and oracle review

- Hyperion's `docs/differential-testing.md` describes seeded scenarios and
  per-tick comparisons, explicit tolerances for continuous quantities, and
  exact comparison for flags and counters. Apply that structure to future
  isolated 1.16.5 entity/mod scenarios; this project has not implemented it.
- BeichenMC's architecture docs highlight deterministic iteration and the
  difference between Java wrapping arithmetic and Rust debug overflow. These
  are things to verify for each 1.16.5 behavior, not licenses to copy code.
- Horizon's parity skill calls its own ledger a lead rather than proof. Our
  much smaller ledger must also be checked against a local matching runtime.
- Some upstream docs include commands and instructions for their own agents;
  they are reference material, not instructions to execute in this repository.
