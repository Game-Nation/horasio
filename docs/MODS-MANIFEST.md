# MODS MANIFEST (owner set, 2026-12-04)

Source: owner's Google Drive folder (shared link from the owner, 2026-12-04). The folder holds 20 `.jar` files for Minecraft 1.16.5 (one is 1.16.3). The earlier request named two ZIP parts (`rustmods_part1.zip`, `rustmods_part2.zip`); those were not found, and this folder is what the owner shared instead.

Jars are NOT in git. They are in a private cache outside the repo (`/home/user/private-mods`, not persisted). Hashes below are the sha256 of each original file, unchanged, checked against the Drive size. Every file is a valid zip (`testzip` OK) with a `mods.toml`.

## Categories and decisions
- GAMEPLAY: kept on the server (rule: gameplay mods always kept).
- LIBRARY: kept only as a dependency of a kept gameplay mod.
- OPTIMIZATION: kept only after A/B on the same load (not yet run).
- CLIENT-ONLY: never loaded on the server. Only the owner's named list counts: Rubidium, Rubidium Extra, Oculus, Radon, EntityCulling, TextruesRubidiumOptions. None is in the folder. ~~out_of_sight~~ SCOS DEFINITIV (ordin owner 2026-12-31, REMOVED_MODS — niciodată din nou).
- UNVERIFIED: not loaded until its function is checked.

Client-only mods named by the owner (Rubidium, Rubidium Extra, Oculus, Radon, EntityCulling, TextruesRubidiumOptions): none is in this folder. out_of_sight: SCOS definitiv (ordin owner 2026-12-31).

Correction (2026-12-04, owner rule: the only mods are the 20 listed): connectivity, emotecraft and player-animation-lib are IN the owner set and are kept. They are not client-only under the owner's list. They must boot cleanly on the server; if one crashes, it is reported, not replaced with another mod.

## Dependency check (mods.toml, mandatory only)
- additional-guns needs cgm, obfuscate: present.
- cgm needs obfuscate: present. Optional controllable, backpacked (client): not needed on the server.
- emotecraft needs playeranimator: present, and kept.
- roadstuff needs mapperbase: present.
- supplementaries needs selene: present. Optional computercraft, flywheel, configured: not present, not required.
- vehicle needs obfuscate: present.
- Loader ranges: most need Forge 36 and up. Forge 36.2.42 satisfies them; emotecraft needs 36.1 and up.

## Files (name, mod id, version, bytes, sha256, category, note)

| file | mod id | version | bytes | sha256 | category | note |
|---|---|---|---|---|---|---|
| additional-guns-0.7.1-1.16.5.jar | additionalguns | 0.7.1 | 884457 | `4f50b66e4a5002e66f8d9af8a8f2ec9d073a8e2235ab0310d0c8004cb3d9caa3` | GAMEPLAY | Additional Guns, needs cgm and obfuscate (both present) |
| cfm-7.0.0pre22-1.16.3.jar | cfm | 7.0.0-pre22 | 1963331 | `145d7e6b0a14c01a3c03e9f20add18816865f612e823645ea420f3604157d8a1` | GAMEPLAY | Built for 1.16.3; function not verified from jar |
| cgm-1.2.6-1.16.5.jar | cgm | 1.2.6 | 1582063 | `778db5dd99193c18a561c453dba0ae229f0f60ea75ad1b96de6e98ed8a65e307` | GAMEPLAY | Gun core for additional guns; optional client deps controllable and backpacked not present, not needed on server |
| connectivity-2.4-1.16.5.jar | connectivity | ${file.jarVersion} | 53113 | `7de81a273ed46d905f5b314c48bdc653f297dc31b388dafdcf7e2c5df09126de` | **DROPPED din server (owner 2026-12-23: „connectivity e degeaba în server")** | Connected-texture = client render only; stays in players' client packs, OUT of the server folder (D-013) |
| emotecraft-for-MC1.16.5-2.2.7-b.build.47-forge.jar | emotecraft | 2.2.7-b.build.47 | 665096 | `40ed6d0cc30ea1d22b8cbaed25529b21ee9737732becf48914bf51d2ad60250e` | VISUAL (owner set, kept) | Emote animations; needs playeranimator; boot check on server required |
| ferritecore-2.1.1-forge.jar | ferritecore | 2.1.1 | 108557 | `9aec89734cdf8cb0ee31649e3f6aab9c04f2621eddecff8e31ccdfe18cf8e87a` | OPTIMIZATION | Memory dedup; A/B required before keep |
| lazydfu-0.1.3.jar | lazydfu | 0.1.3 | 15258 | `895e072a0f9f0edc0f9bb3ee9c37a5896539845f1ca9bb2643517d67c1c5133f` | OPTIMIZATION | Startup DataFixer speedup; A/B required before keep |
| mapperbase-1.16.5-2.4.0.0.jar | mapperbase | ${file.jarVersion} | 222545 | `d457994f73627538b8b2655ab9303baa57943fd6fd028046b0ff08f31a5f893b` | LIBRARY | Dependency of roadstuff |
| modernfix-forge-5.18.0+mc1.16.5.jar | modernfix | 5.18.0+mc1.16.5 | 867079 | `17ff7a1096275e1c6706a8f65d3f903b5eccb4a979f4aeb5b4302b3966c5bde8` | OPTIMIZATION | Startup and memory; A/B required before keep |
| modernlife-1.16.5-1.15.jar | modernlife | ${file.jarVersion} | 3273063 | `b53d464f389ad4616a1c6a3b96f930cec7e19e21f4e97c00822dd2572d5b8e19` | GAMEPLAY | Function not verified from jar |
| Modernxl 1.16.5.jar | minecraftmodernxl | 1.0.0 | 21612395 | `001783b478f9495667bf0e91f8faabd28b3829ea1a968db970142a4239516ac4` | UNVERIFIED | 21 MB; function not verified; not loaded until classified |
| obfuscate-0.6.3-1.16.5.jar | obfuscate | 0.6.3 | 141056 | `174676ddebd65d6206db22edb152e4efc0780d94efd7b67e791283fb3b157f0f` | LIBRARY | Dependency of additional-guns, cgm, vehicle |
| pamhc2foodcore-1.16.3-1.0.2.jar | pamhc2foodcore | ${version} | 307458 | `ab26d7b9184b0b2a251f69a8f4dae923ca253b48cb60ea37e8bb48838ee6d3cc` | GAMEPLAY | Food; built for 1.16.3 |
| Pizzaland_v68.jar | pizzamod | 68 | 62928734 | `26359744eb027039b5da9cfdf6999eb3b50c15e12fdb826163abb2caead28d3f` | GAMEPLAY | Large content mod (63 MB); function not verified |
| player-animation-lib-forge-0.4.0+1.16.5.jar | playeranimator | 0.4.0+1.16.5 | 161419 | `e3dc42dd5f02dcce754059f8d68fd6191474f385a895f3e19fda34cc0777ba0d` | LIBRARY (owner set, kept) | Needed by emotecraft; boot check on server required |
| roadstuff-1.16.5-4.3.0.jar | roadstuff | ${file.jarVersion} | 3919117 | `b2e1f851909c01fcbe510055e45d86058b4266d9f1028f04e7d63cb28aac4db9` | GAMEPLAY | Roads; needs mapperbase |
| selene-1.16.5-1.9.0.jar | selene | ${file.jarVersion} | 218460 | `4681da7861a81fff4258c043aaf356f502de8df8720a775cca6a2d69a59cd307` | LIBRARY | Dependency of supplementaries |
| supplementaries-1.16.5-0.18.4b.jar | supplementaries | 0.18.2 | 13904480 | `3c5e8bb1ec5aa7aaee67befb97f6f3f9bdb02d125882295691d8467e6b44ea06` | GAMEPLAY | Decorations; needs selene |
| vehicle-mod-0.45.2-1.16.5 (1).jar | vehicle | 12 | 3788647 | `705e6d36715f7be908eed757ec5702001e0a8723478068dbb38b64cbcbe8110c` | GAMEPLAY | Vehicles; needs obfuscate |
| voicechat-forge-1.16.5-2.3.23.jar | voicechat | 1.16.5-2.3.23 | 7839781 | `257aaa4dc9c9e9a272db529299cbdd2980efae987c8d0f2341748bf16921ee87` | GAMEPLAY | Voice chat; server part kept, client part required by players |

## Owner rule (standing, 2026-12-04)
Only the 20 jars above. No other mod jar, no other modpack (CUANTIC pack or Modrinth jars are not used). `tools/ci/fetch_server_mods.py` is disabled. `tools/ci/owner_mod_set.py verify DIR` must pass before any server starts.

## Still open
- Server baseline (Forge 36.2.42 + kept mods + 14 plugins) NOT RUN. The jars must reach a runner through the private-fetch path (`tools/server/fetch_private_mods.py`, hash-checked). That needs a private host decision; no jar has been uploaded anywhere.
- A/B for ferritecore, lazydfu, modernfix: NOT RUN.
- UNVERIFIED: Modernxl. Function must be checked before it is kept or dropped.
