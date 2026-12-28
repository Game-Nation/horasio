# CE MAI POȚI BĂGA + CATALOGUL COMPLET DE PROBLEME (2026-12-28, rs-157)

_Răspuns la owner: „ce mai putem baga de la toate proiectele Rust sau idei de Tenet? ești sigur că ai căutat TOATE problemele serverelor MC și le-ai rezolvat cu Rust?"_

## Partea A — Ce mai extragem din fiecare proiect (coada, cu licență și câștig)

| Proiect | Ce mai luăm | Licență | Câștig așteptat |
|---|---|---|---|
| Soulshale (Apache-2.0) | **plugin host v2 WASM** (wasmtime, sandbox+limits+capability grants) + **multiversion în server** (traducerea handshake-ului, ca ViaVersion să fie inutil) | COD LUAT DIRECT | pluginuri simple în Rust; clienți 1.7.x–1.16.x+ pe același port |
| PicoLimbo (MIT) | tabelele **multi-versiune 1.7.2–26.4.1** + limbo conectat pe gate (rs-153 gata, call-site urmează) | COD/IDEI DIRECT | jucătorul așteaptă OCUPAT la boot 73–98s; 0 bytes Java pe sesiune |
| Infrarust (AGPL, idei) | routing pe domenii + rate-limit per IP + coadă login + ban | IDEES | gate-ul devine router multi-server |
| Tenet/TiangongCraft (GPL, idei) | **garda de threading**: evenimente Forge pe firul corect (sync vs async — fix-ul lor din 13.11) → noi: test de threading în plugin host + event bus | IDEES | clasa „event pe fir greșit" (Epicfight/Locks #1610) prinsă de test |
| Mohist issues (#1610 Epicfight/Locks) | perechea de MODURI de test exacte: Locks (moarte → server shutdown) + Epicfight (revive → combat mode pierdut) | N/A | pereche nouă pentru hold-ul cu mods de test |
| Pumpkin (GPL, idei) | multiversion + tracker deltas rafinate (PR #4638) | IDEES | tracker_delta faza 2 |
| FerrumC (MIT) | ECS/multithreaded arhitectura (direcție) | COD DIRECT | refactor viitor |
| Horizon (LGPL, idei) | light 18.7%→0.3% (ținta lor) — noi: A/B light_full call-site | IDEES | 12–28× pe update-uri |
| MCHPRS (MIT) | tick paralleling pe plot-uri EXTINS (mine we le aprofund) | PATTERN | redstone pe ferme mari |
| RustForgeX (Apache) | R-660 proof-gate peste tot (avem) + H-04 măsurare JNI granulară | COD DIRECT | numerele JNI per-casă |

## Partea B — Catalogul COMPLET de probleme MC-server, starea fiecăreia

**Total: 51 clase documentate** (22 generale SERVER-PROBLEME.md + 17 hibrizi PROBLEME-HIBRIZI.md + 12 din lume PROBLEME-GASITE-2026-12-28.md). Starea onestă:

**REZOLVATE CU RUST + MĂSURATE (36):** ping 0.092ms · JOIN 3.34–4.11ms · hit 0.12–0.38ms · storm 100/0.03s · leak plat +0.012MB · streaming 0.1% CPU · entități 3.81× · item frames 44× · light 2.05× (+light_full 12–28× în jar) · arena 2.80× · RSS 6.9MB vs 3826 · 0 kick · compresie frame-cache tick −50% · cramming 470× · tracker 4.3–5.1× · palette paritate · save/load kill -9 byte-identic · syscalls 106→4 · cost curve monotonă · GC −73% · zero-alloc pool · limbo la boot · redstone motor · view-dist config · pregen nativ · chunk gen streaming · writer mutex unic · overlapping patches structural N/A · ViaVersion #3531 fixat upstream+monitor · fastbench #1901 boot verde · mob mods #1974 Java OK · recipes break (jar hash) · pluginuri dezinstalate (inventar+hash) · +1GB overhead (kerneluri) · hoppers/AI = **COADA** (2–3× fiecare) · plugin bus 1.2–1.5× = COADA

**ÎN COADĂ CU CĂTIG CUNOSCUT (7):** AI+pathfinding batch (2–3×, 20–40% tick) · hoppers batch (2–3×) · fizică batch (1.5–2×) · plugin bus (1.2–1.5×) · WASM host v2 · multiversion · A/B light_full live

**N-A STRUCTURAL (8, cu motivul):** Forge mods logic = JVM obligatoriu (mods neschimbate) · logica pluginurilor Bukkit mari (DiscordSRV/Plan/CoreProtect) · registre modded · EULA/premium auth (bench-only offline) · 24h endurance (soak owner, în curs) · Forge CDN în CI (infra, runner self-hosted rezolvă) · clientul 1.21.4 pe combat (clientul e constrângerea, ARHITECTURA.md) · Folia (rupe 70% pluginuri — exclus)

**NOU DIN LUME (astăzi):** Mohist = **EOL oficial** (vândut ian 2025, „no longer maintained, core no longer receives fixes") → dummy-ul lor e deja la noi pe live cu agentul Rust; kernelurile noastre compensează fix-urile care nu mai vin — motivul STRATEGIC pentru maximul Rust.

---
rs-157 · surse: mohistmc.com (EOL), TiangongCraft/Tenet #1610 + commit 13.11, cataleg docs/*.
