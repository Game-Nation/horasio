# Track B — pinned Feather plus experimental Forge login replay

`bash tools/track-b/prepare_feather.sh` fetches Feather and its pinned submodule
into a **new** ignored `build/track-b/feather` directory, then applies our
`overlay/forge_replay.rs` integration. It refuses to overwrite an existing
checkout and never opens a world. Build from that directory with
`cargo build --locked -p feather-server`. See `docs/TRACK-B-GAPS.md` before
trying any client. No live server, world or credentials should be used.

License provenance is in `docs/THIRD-PARTY.md`. The broader integration remains
unverified; scoped synthetic and local Java-oracle checks are described below.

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

## Actual Forge Java encoder comparison

An isolated local reference used the supplied CatServer Forge **36.2.39**
universal JAR SHA-256
`3bd32f09795a5d08b7ebb0c23e172b771614bed5bee5cbba6fa955ec592a3953`
and Minecraft 1.16.5 SRG runtime, not the target 36.2.42. The oracle calls
`net.minecraftforge.fml.network.FMLHandshakeMessages$S2CModList.encode`
on synthetic data via reflection; the Rust probe calls the same
`overlay/forge_wire.rs::mod_list` code integrated into Feather. We compare the
**inner message body only**: 375 matching cases (362 byte-exact successes and
13 matching rejection categories), seed 1165, corpus SHA-256
`5fd8cad3255e2ea944150c71dca9767b1b5cf59ea0f19f343c4919a28aa1ad0c`.
Namespaced/unnamespaced ASCII identifiers, invalid locations, list counts 127
and 128, and UTF-8 mod/version limits of 255/256/257 bytes are covered.

The prior Rust implementation wrote unqualified resource names literally, while
Java normalized them with `minecraft:`. It also accepted mod and marker fields
larger than Forge's 256-byte encoder limit. The experimental encoder now
normalizes/validates identifiers and applies the observed limit; duplicate
canonical channel names are deliberately rejected. Our additional string,
entry and frame bounds are stricter than Forge and this sample does not prove
full error parity. Decoding and channel-policy normalization are separate,
unverified work. The wrapper has a separate bounded comparison below; the
discriminator, reply, registry sync, live client, mod/plugin execution and any
performance gain remain **unverified**.

Reproduce with separately acquired local JARs (never commit game files):

```sh
python3 tools/rea_vanilla.py --jar /private/forge-universal.jar \
  'net.minecraftforge.fml.network.FMLHandshakeMessages$S2CModList' encode
python3 tools/rea_vanilla.py --jar /private/forge-universal.jar \
  'net.minecraftforge.fml.network.FMLHandshakeMessages$S2CModList' 'lambda$encode$1'
python3 tools/rea_vanilla.py --jar /private/server-srg.jar \
  net.minecraft.network.PacketBuffer func_211400_a
python3 tools/parity/forge_modlist.py --classpath '/private/server-srg.jar:/private/forge-universal.jar:/private/runtime/*'
```

The final classpath must include Netty and all required local runtime libraries;
no private JARs, captures or real mod names are used as test input. The parity
gate also selects this harness for Track B changes and requires Forge in
`ORACLE_RUNTIME_CLASSPATH`; missing inputs must fail, not skip.

Hosted overlay application and four focused synthetic probe tests passed in
[49631377762](https://github.com/iZentric/horasio/actions/runs/49631377762)
at `7f021541`; this job did not execute the Java oracle or start a server.

## Actual Forge login-wrapper comparison

The local Forge 36.2.39 reference was queried with
`tools/rea_vanilla.py --jar /private/forge-universal.jar net.minecraftforge.fml.network.FMLLoginWrapper wrapPacket`.
The Java oracle invokes that **actual private method** via reflection on an
instance allocated without running the networking constructor. It neither
starts Forge nor connects a client. Synthetic raw payloads use the fixed inner
channel `fml:handshake`; this comparison does **not** prove the discriminator
or handshake state. `forge_wire.rs::wrap_handshake` is the same bounded wrapper
used by the Feather overlay. It borrows input, whereas Java advances the source
buffer's reader index; the oracle checks Java's index consumption separately,
not equality of the Rust ownership semantics.

Result: **266 byte-exact wrapper frames**, including offsets and payload lengths
around VarInt boundaries and through 262,144 bytes. Seed 116512; corpus SHA-256
`de3f706fb4a5ec11b8730dab1c1010e8bdf57e62e56b8eece4e1760590f7db16`.
Wrapper output is deliberately capped at 1 MiB, unlike the Java method. This is
bounded parity for the sampled channel/payloads, not full protocol parity; reply,
discriminator, Forge 36.2.42, actual client join, mod/plugin operation and
performance are still unverified. Same local runtime and provenance caveats as
above. Reproduce with the previously described local classpath:

```sh
python3 tools/parity/forge_wrapper.py --classpath '/private/server-srg.jar:/private/forge-universal.jar:/private/runtime/*'
```

Hosted overlay integration: [run 49635561353](https://github.com/iZentric/horasio/actions/runs/49635561353) succeeded at `23fa58d6`. Its focused step fails unless the four probe and four wire tests pass after overlay application. The log download endpoint returned EOF, so the receipt is the successful step plus its fail-closed workflow commands. This run did not execute the Java oracle or start a server.

## Client mod-list reply decoding

`tools/parity/ForgeReplyOracle.java` invokes the actual static
`C2SModListReply.decode` method from the separately supplied Forge 36.2.39 SRG
runtime; `forge_reply_probe.rs` invokes the **same** decoder used by the
experimental overlay. Without starting a game or using real modpack data, 354
synthetic input bodies produced the same mod lists, normalized channel and
registry maps, and remaining-byte counts. Seed 116513, corpus SHA-256
`050e105adad6bbbc91ba0433d0b25421a2e62df513388435c317107eae019ce3`.
This includes unqualified and empty-namespace resource names, UTF-8 and
UTF-16-length boundaries, 128-element lists, and trailing bytes. The outer
probe rejects trailing bytes even though the isolated body decoder leaves them.

This exposed a real probe policy bug: the prior reply parser compared raw
channel strings while Java constructs canonical `ResourceLocation`s, so a
configured `foo` did not match a valid `minecraft:foo` reply. The Rust decoder
now validates and canonicalizes reply keys and configured required channels;
ambiguous canonical duplicates in either are rejected. The decoder also checks
Forge's 256 UTF-16-code-unit limit for mod/marker strings. Conservative limits,
strict UTF-8 and duplicate rejection deliberately diverge from Java: in a
separate two-case local spot check Java kept the last value for `foo` plus
`minecraft:foo` and replaced malformed UTF-8 with U+FFFD, while Rust rejects
both (covered by Rust unit tests). These are **not** rejection parity claims.
The Rust frame/list/string bounds are intentionally stricter than Java.

Reproduce with the supplied runtime as above:

```sh
python3 tools/parity/forge_reply.py --classpath '/private/server-srg.jar:/private/forge-universal.jar:/private/runtime/*'
```

This comparison does not validate the outer reply wrapper, discriminator,
actual Forge channel policy, 36.2.42, live client handshake, registry sync,
mod/plugin execution or performance. The probe still deliberately disconnects
before gameplay. The full normal parity gate remains blocked by runtime and CI
provisioning; the focused locally selected gate is separately documented.

Hosted integration at `1b3b655c`: [run 49637670900](https://github.com/iZentric/horasio/actions/runs/49637670900) succeeded. Its focused step fails unless four overlay probe tests and five shared-wire tests pass after applying the overlay to pinned Feather. It does not execute the Java oracle, start a server or connect a client. The local focused gate used mocked changed-path selection with real Java/Rust subprocesses; it was not a full normal gate run.

## Experimental Anvil compressed-record boundary

The pinned Feather Anvil reader checks a 1 MiB compressed-record limit but did
not check the record length against the number of sectors recorded for that
chunk before reading. The overlay adds a guard requiring a nonzero length,
within Feather's existing 1 MiB cap, and `4 + length <= 4096 * sector_count`
(the 4 bytes are the stored length field). This prevents this particular read
from extending past its assigned sectors. It does not validate sector offsets,
file/header integrity, overlapping allocations, decompressed NBT size, other
readers, save correctness or real-world compatibility. Do not treat the guard
as a secure world loader or M1. The imported upstream code is fetched at the
pinned revision; see `docs/THIRD-PARTY.md`.

Two standalone Rust unit tests cover 11 fixed cases and every boundary from 1
through 255 sectors; they passed locally with Rust 1.92.0-nightly both without
and with `-C opt-level=3`. This is a synthetic arithmetic test, not a real Anvil
file, Java oracle, client join, or performance test. The overlay was separately
applied once to a pristine archive of the exact pinned Feather SHA, and a second
application was refused. Hosted integrated debug/release tests are separately
reported only when they actually complete.

Hosted Rust 1.70 standalone synthetic guard tests passed in debug and optimized
modes in [run 49648634140](https://github.com/iZentric/horasio/actions/runs/49648634140)
at `6e1fea8b`; the profile job was skipped. The full Feather-integrated test
[49647591244](https://github.com/iZentric/horasio/actions/runs/49647591244)
was still running when this note was written; inspect its final result before
making any claim about that run. Neither run is a real-world or client test.

Update: [run 49647591244](https://github.com/iZentric/horasio/actions/runs/49647591244)
completed successfully at `2c7bd63f`. The pinned Feather source was fetched,
the overlay applied, and the two arithmetic tests ran within `feather-base` in
both debug and release; focused synthetic Forge probe/wire tests also passed.
No file read test, Java oracle, server launch, client, or real world was run.
