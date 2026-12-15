# Track B: Feather gaps (experimental, not production-ready)

The integration and compatibility gaps below remain unverified. Synthetic unit
tests are identified separately and do not demonstrate a real Forge join.

| Priority | Gap | State |
|---|---|---|
| P0 | Feather start, 1.16.5 join, walk, real Anvil chunk loading | Upstream capability claim only; our earlier build succeeded, but server start and M1 are not verified. Never open live worlds. |
| P0 | Original Forge 36.2.42 client, registries, IDs, mod list and custom packets | Opt-in strict login-plugin transcript replay integrated into pinned Feather source; no capture available, no client run, no proof of join. Does not implement registry remapping. |
| P0 | Mod logic, vehicles, weapons, item use | Not implemented. Login replay does not run mods. |
| P0 | 14 Bukkit plugins | Not implemented; JVM/Bukkit compatibility bridge and actual API surface remain to be designed. |
| P1 | Performance and resource consumption | No process measurements for Track B; no comparative claim. |
| P1 | Dependencies | Original lockfile retained for initial reproducibility. Dependency/security updates and license audit still needed. |

Forge transcript path `OXI_FORGE_REPLAY` is opt-in and should point to a private
local JSON array of `{message_id, channel, request, response}`, where each byte
field is an integer array. Each response is checked exactly; unknown, timed-out,
missing or differing exchanges fail closed. Session-specific data may make
replay invalid. Do not commit transcripts, tokens, client jars or player data.
Vanilla clients do not enter this path. This is an isolated research tool, not a
Forge implementation and not a basis for relaxing authentication.

Experimental addition: `OXI_FORGE_PROBE` sends an FML2 server mod-list built
from a private local JSON configuration and parses a bounded client mod-list
reply. The optional local policy compares required mods and channel markers;
this is not the complete Forge validation policy. It intentionally disconnects
before LoginSuccess, since registry synchronization and mod execution do not
exist. Wire format, actual Forge 36.2.42 behavior and the private CUANTIC pack
have not been tested. The bounds apply after Feather has decoded the packet;
they do not establish a pre-allocation network limit.

Synthetic-only update: four Forge mod-list probe encoding/parsing tests passed
in [run 49561992224](https://github.com/iZentric/horasio/actions/runs/49561992224)
at `1fa49487`. These do not cover a real capture, live client negotiation,
registries or mod execution; the other Track B gaps above remain open.

The server mod-list encoder body now has a bounded Java-vs-Rust comparison:
375 synthetic cases matched a local Forge 36.2.39 runtime (362 byte-exact
successes and 13 matching rejection categories), not the target 36.2.42.
This exposed and corrected unqualified identifier serialization and Forge's
256-byte mod/marker limit in the experimental outbound encoder. A separate
bounded comparison matched 266 synthetic `fml:handshake` wrapper frames with
the same local Java runtime; Java consumes its buffer whereas Rust
borrows input. A separate 354-case client mod-list body comparison matched
the same local Java decoder for valid synthetic samples, correcting canonical
channel matching; malformed input handling intentionally differs. The reply
envelope, discriminator, Forge policy handling, registry sync and actual
handshake remain unverified. See `experiments/track-b/README.md`
for input hashes and details.

## Permitted implementation scope

The owner permits changing or replacing server-side mod and plugin components,
including Rust implementations, rather than requiring the original server-side
JAR implementations. The non-negotiable client target remains the unchanged
Forge 1.16.5 client modpack: its actual handshake, registries, IDs and mod
packets must work. No real-client interoperability is established yet.
Third-party license/provenance requirements and clean-room restrictions still
apply; permission from the server owner does not replace upstream licenses.
Prioritize functional throughput and low process resource use, and improve
stability incrementally. Any 24-hour claim requires an actual continuous,
properly authorized isolated measurement.
