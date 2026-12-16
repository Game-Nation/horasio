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

## Expanded requested-project and CI inventory

`PROJECT-REQUEST-COVERAGE.md` lists **all 77 distinct names transcribed** from
the supplied timeline and wiki list (22 timeline entries, 63 wiki entries,
eight name overlaps); it records unresolved identities and review
status rather than treating names as evidence. The wiki is attributed at
[oldid 3926057](https://minecraft.wiki/w/Minecraft_Wiki:Projects/wiki.vg_merge/Server_List?oldid=3926057), CC BY-SA 3.0. The attachment contains dates later than the session's reporting date; do not use them to establish chronology. The wiki links Bamboo to GitLab while our earlier inventory used a GitHub repository; their relationship is not established. Feather's old and new GitHub locations likewise require provenance verification.

The GitHub root-tree Markdown inventories cover 21 of 22 timeline repositories
and 48 of 51 additional wiki-linked GitHub repositories: **1,447 Markdown
files total**, hash-verified mechanically. Workflow inventories cover the same
69 accessible repository trees and **133 workflow files**. These counts include
zero-file results. Oxide is on a non-GitHub host; four other wiki entries link
non-GitHub sites, and the GitHub API returned 404 for DockyardMC, Nostalgia and
Anchor. No claim is made that a 404 means deletion rather than private access or
renaming. Submodules, separate GitHub wikis, non-Markdown documentation, source
code, dynamic Actions/reusable workflows and execution history are **not**
covered. These are inventories, not reading every file, semantic reviews,
security audits, or proof of any feature. Workflow event/reference hints are
regex matches, not parsed YAML. `tests/test_project_catalog.py` tests integrity
and symlink behavior offline; the parity workflow now executes that test. No
upstream CI or instructions are run, and no external code was copied.

### Targeted 1.16.5 and 1.16 candidates

- **Bullet:** [default HEAD `3d287d57b148`](https://github.com/BulletMC/Bullet/tree/3d287d57b148d59cc91f025a983e9a84a8080ff6) points readers to [legacy 1.16.5 `5b550d502407`](https://github.com/BulletMC/Bullet/tree/5b550d50240731575a2d2ad76d33d2458af755d6). The legacy README says it is not production-ready; it does not establish Forge client/mod compatibility. Metadata and README identify MPL-2.0; file-level terms require review before reuse. The legacy tree listed one Markdown file and one workflow (not a recursive audit of submodules). Both and the license were Git-blob verified: README SHA-256 `069d2abfef35fac2e229b178a8fc210e4b8bec31afc052631ccfd780db1ff88f`, workflow `1379dd4913dd4176c5872f4e91fba598cd48a705518406dfb7547ddda6dd8c3c`, LICENSE `1f256ecad192880510e84ad60474eab7589218784b9a50bc7ceee34c2b91f1d5`. The legacy workflow describes Gradle build and detekt on push/PR to `main`; its existence does not prove it ran on the legacy branch. No run, benchmark or code reuse.
- **Starfield:** [README at `419eb16243ef`](https://github.com/StarfieldMC/Starfield/tree/419eb16243ef48f0655415f27a3070a00aefb402) lists near-vanilla behavior and plugin API as unfinished. GitHub marks the repository archived and reports MIT metadata. Version listing alone does not imply Forge mod hosting.
- **PyMine:** [README at `07ac0c230dd0`](https://github.com/py-mine/PyMine-Server/tree/07ac0c230dd05b0ad5535c259426e839416d017b) describes joinability but marks gameplay and several features unfinished. GitHub reports GPL-3.0; no code copied. Forge mod/plugin compatibility and performance not established.
- **Lantern:** [README at `ed947a3c5857`](https://github.com/LanternPowered/Lantern/tree/ed947a3c58574f513e940800b0094652766a092b) identifies SpongeAPI rather than Bukkit/Forge hosting. GitHub default branch is `1.12`; the wiki's separate 1.16 claim has not been independently verified. MIT metadata alone is not a file-level legal review.

**Applied:** the reproducible per-project coverage and hash-verified workflow
inventory and its offline integrity tests are new local tooling, not copied
upstream workflows. Together with the existing oracle/ledger practice informed
by the Rust project research, these are process improvements. They do not make
the Minecraft server more compatible or faster by themselves. Taking code from
every project would be unjustified and sometimes incompatible with licensing;
each potential adaptation needs a relevant target, source provenance, rights,
and actual tests. Continue the highest-value private hybrid/client path in
`CURRENT-STATUS.md` independently of this research queue.
