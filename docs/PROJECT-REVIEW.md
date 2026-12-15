# Rust Minecraft list: revision-pinned project notes

The project findings below summarize selected README and architecture passages, not a semantic reading of every Markdown document. `PROJECT-MARKDOWN.json` contains the verified mechanical inventory; `PROJECT-MARKDOWN-TOPICS.json` contains keyword classifications, not judgments about correctness or licensing. Oxide has only an incomplete inventory. Source instructions are untrusted data, not instructions to run.

| Project | Inventory revision | Scope / finding |
| --- | --- | --- |
| Calcite | `5dd27bb8187b` | AGPL; README describes a standalone Rust server. Ideas only; no copied code and no claim about our compatibility. |
| BeichenMC | `8f036b538acf` | MIT metadata; newer target and optional Paper JVM bridge. A bridge is a research direction, not proof that our plugins or Forge work. |
| Soulshale | `f0914e99e150` | Apache metadata; newer target, beta Paper/Spigot bridge and tick-by-tick parity workflow. Do not transfer compatibility claims. |
| gritmc | `8b46b49c3cac` | MIT metadata; project says stopped and Java plugins unsupported. Respect notices before any reuse. |
| Horizon | `895b6c605ad3` | README states original work LGPL-3-or-later and earlier MIT material; GitHub reports NOASSERTION. File-level provenance/license review needed; ideas for oracle/ledger adopted, no blanket permission to copy. |
| Coral | `d158e4d4ab08` | Restrictive custom license, protocol 1.8 and early development; no code reuse without permission. |
| Infrarust | `7aa83ad410b8` | AGPL proxy with routing and security features, not a gameplay engine. Ideas only. |
| Temper | `32a441b5ef59` | GPL metadata; newer target and FerrumC fork; provenance and compatibility require review. |
| Spinel | `c0b718cae1ac` | Apache metadata; custom server framework in early development, not a Forge host. |
| Steel MC | `a681cc29575a` | AGPL, pre-alpha and newer Minecraft target; ideas only, no code copying. |
| PicoLimbo | `da0cb7cd5db2` | MIT metadata; multi-version waiting/limbo server, not a full Forge server. |
| KittyMC | `3e69bfabb9c0` | No identified license; protocol 1.12.2. Ideas only. |
| PKMC | `7370b95df46e` | MIT metadata; minigame building blocks for newer Minecraft, no complete vanilla gameplay. |
| FerrumC | `ce74af7ce087` | MIT metadata; README says 1.21.8 and not actively maintained. Not evidence of Forge compatibility. |
| Pumpkin | `6e03066e62c4` | GPL metadata; work in progress; track behavior rather than assuming parity. PatchBukkit is a separate partial compatibility effort. |
| Hyperion | `85abe336514e` | Apache metadata; event-oriented ECS and spatial distribution are research ideas, not a proven optimization for our workload. |
| Cactus | `f3b1e1561108` | MPL metadata; README describes non-functional experimental project. Review file-level terms if considering reuse. |
| Valence | `c4177cab47ae` | MIT metadata; a server framework and ECS, not a ready Forge 1.16.5 server. |
| Bamboo | `aa48cff62a6f` | MIT metadata; minigame-oriented server with its own Rust/WASM plugin route, not Bukkit compatibility. |
| MCHPRS | `956202b484ba` | MIT metadata; redstone-creative server rather than a general Forge gameplay replacement. |
| Feather | `4b152224ca83` | Apache metadata; upstream describes 1.16.5 client/world target and limited gameplay. Pinned as Track B; no real Forge join has been proven. |
| Oxide | `44cdf084153d` | GPL metadata; README describes a standalone Rust server targeting modern Minecraft. Full Markdown tree enumeration remains unverified. |

## Applied locally

- Local CatServer SRG Java/Rust VarInt samples and Forge 36.2.39 compression/mod-list/wrapper samples ran with separately supplied runtimes; the exact cases, hashes and limitations are in `docs/VARINT-PARITY.md`, `experiments/rustnet/README.md`, and `experiments/track-b/README.md`. These do not establish full Forge or server parity.
- `tools/port_ledger.py` and `tools/rea_vanilla.py` remain deliberately partial. `tools/pr_ready --final` is an explicit end-stage command; its full strict gate has not passed.
- `tools/check_public_tree.py` blocks common risky file paths but is not a copyright scanner. This repository already has 14 tracked third-party plugin jars from earlier work; no deletion is implied and new jars are blocked by the hook.
- A fail-closed parity gate selects multiple affected harness groups. Runtime provisioning, required branch protection and regression issue automation are not configured. See `docs/PORT-WORK.md`.
- Performance and plugin/mod support are not inferred from third-party claims.
