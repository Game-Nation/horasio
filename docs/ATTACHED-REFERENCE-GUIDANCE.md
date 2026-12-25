# Owner-supplied cross-project reference guidance

The supplied files describe separate Minecraft projects; they are not a single
replacement policy or product specification for Horasio. The reference set covers:

- **Pumpkin:** README, agent/contributor guidance, security policy, GameTest guide,
  block/item/mob skills, and mob tracker format.
- **Hyperion:** README, contributor guide, code of conduct, governance, and
  `CLAUDE.md` conventions.
- **Bamboo:** README and version-upgrade notes.
- **Oxide, pkmc, KittyMC, Spinel, MCHPRS, SteelMC, Feather, and Calcite:**
  project READMEs and/or contributor guidance.
- **Infrarust:** README, contributor guide, and acknowledgements.
- **PicoLimbo:** README, agent/contributor guidance, version-addition skill, and
  changelog.
- **CactusMC:** project TODO list.
- **Horizon:** README, roadmap, governance, contributor/agent guidance, parity and
  SIMD skills, and third-party notices.
- **Soulshale:** README, changelog, security, contributor, and conduct guidance.
- **BeichenMC:** README, architecture contract, agent rules, security policy, and
  third-party notices.
- **Coral:** README, custom license, and third-party notices.
- **gritmc:** archived-project README and its stated MIT terms.

## Practices applicable to Horasio

- For gameplay parity, inspect the exact target-version source and trace the full
  call path, including base methods, overrides, registration, callers, side-effect
  order, events, and client-predicted state. A plausible top-level method or a
  successful compile is not proof of parity.
- Follow the surrounding Horasio architecture and data sources. Verify APIs and
  values rather than importing assumptions, constants, or layouts from another
  server or Minecraft version.
- For ambiguity affecting behavior, version, architecture, generated data,
  type/error handling, or safety, inspect the relevant code, source, data, and tests
  first. The owner currently asks for no follow-up questions: do not guess or add a
  speculative workaround; stop only the blocked subtask, record the exact missing
  evidence, and continue independent safe work.
- Keep tests regression-sensitive: compare against independent expected behavior
  or an oracle where available. Use isolated integration and real-client checks
  for player-visible behavior; report precisely whether a result was build-only,
  startup, status, login, gameplay, or performance evidence.
- For version-aware changes, verify each version claimed as supported and list the
  versions actually tested. Scaffolding or compiling a version does not prove
  protocol, gameplay, or cross-version compatibility.
- Compare performance only under a matched workload and environment. Record the
  actual inputs, versions, metrics, and unverified areas; do not infer a whole-server
  improvement from a narrow microbenchmark.
- Keep game runs in fresh scratch locations and keep Mojang game files, assets,
  decompiled sources, worlds, and private packs out of Git and public artifacts.
  If a future Horasio feature extracts vanilla data, treat it as a separate legal
  and product decision; a third party's EULA gate, local-cache path, or extraction
  implementation is not authorization to adopt it here.
- Review generated or AI-assisted changes line by line, understand the resulting
  code, and run the relevant repository format, lint, and test checks. Keep
  changes focused and review the diff for lost side effects and affected callers.
- Verify exact file-level license and provenance before reusing source. A useful
  provenance record names the upstream repository, path, exact revision, license,
  and local changes, and can be mechanically checked against in-file notices.
  An acknowledgements list, dependency-license table, or README badge is not a
  grant of permission. The supplied documents do not authorize copying code,
  websites, assets, or policy text wholesale.
- Treat untrusted network and data parsers as explicit trust boundaries; retain
  input-size limits and use relevant fuzz/property tests where Horasio has a
  matching parser. Do not import another project's exact fuzz targets or security
  configuration without checking Horasio's code and threat model.

## Project-specific material that does not transfer automatically

Pumpkin's crate paths, APIs, mob-island rules, GameTest commands, and issue-tracker
format apply to Pumpkin. Hyperion's ECS conventions, contacts, governance, and
community policies apply to Hyperion. Bamboo's upgrade recipe applies to Bamboo.
Steel's Rust architecture, generated-data paths, extractor workflow, and commands
apply to Steel. PicoLimbo's versioning commands, single-binary goals, and
version-addition steps apply to PicoLimbo. Feather's clean-room rule applies to
work in Feather. CactusMC's TODO is a CactusMC backlog, not a Horasio task.

Horizon is pinned in its documents to Minecraft 26.3 and has its own engine,
platform, launcher, parity ledger, SIMD crate, issue flow, council, and licenses;
none of those paths or policies are Horasio's. Soulshale's platform layer,
provenance tooling, Apache licensing and architecture are project-specific.
BeichenMC's README badge, root MIT grant, dependency-license table, and
third-party notice file have different scopes; they do not establish permission
for every individual file, dependency, or interoperability claim. Its Java 26.4
runtime-data extractor, EULA gate, Rust crate boundaries, plugin/WASM ABI, proxy
configuration, and vulnerability-reporting details are BeichenMC-specific, not
Horasio architecture or policy. The supplied Coral license is custom and
non-OSI: do not copy or publicly redistribute Coral code in Horasio without a
separate rights review. gritmc's README says MIT, but check the actual license file
at the exact revision before reusing anything. Calcite and other READMEs describe
their own projects; their version and capability claims require source verification.

The attached projects have different AI-use, contribution, disclosure, security,
and governance policies. Apply a policy only when working in that project; do not
universalize conflicting PR or disclosure rules. These references do not override
platform instructions, the active branch requirement, privacy and safety
constraints, or applicable licenses. No new Horasio product goal is inferred from
a third-party README, roadmap, changelog, or TODO list.
