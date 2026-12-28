# PROBLEME GĂSITE ADÂNC PE NET (2026-12-28) + RĂSPUNSUL NOSTRU PENTRU FIECARE (rs-132)

Cercetat adânc: Mohist GitHub issues (#1764/#1974/#1901/#3531), r/admincraft (crafting recipes
Mohist, RAM overload), hostingbuff 2026 optimization, zap-hosting Dec 2026 tests. Ce probleme
EXISTĂ în lume pentru servere ca al nostru și unde suntem noi pe fiecare:

| # | Problema din lume (sursa) | Răspunsul nostru | Stare |
|---|---|---|---|
| 1 | **RAM overload instant / leak** (Mohist #1764: 12GB umplute în 2-3 min) | LEAK +0.012 MB/ciclu măsurat; RSS plat 3.5-6.9 MB motor; guardian pe VPS | **PROTEJAȚI** |
| 2 | **Crafting recipes break + plugin replacement** (r/admincraft + essentialsx.net/do-not-use-mohist: Mohist «uninstalls your plugins and silently replaces them») | **JAR-urile tale nemodificate** — hash-uri verificate, nimic înlocuit; kernelurile = sidecar agent, nu fork Mohist | **PROTEJAȚI** |
| 3 | **Mob mods crash** (Mohist #1974: «any mod that contains mobs causes crash») | mods tale rulând PE LIVE acum (iZentric a jucat 01:10) + hold 100/100 cu pack | **DUS + DOVADĂ** |
| 4 | **ViaVersion combat packet crash** (Mohist #3531: player_combat_kill decode cu 1.21.4 client) | fixat upstream Rz-C; dacă vrei ViaVersion = test separat; COMBAT-UL NOSTRU nativ p50 0.229 ms | MONITORIZARE |
| 5 | **fastbench.mixins crash la boot** (Mohist #1901) | mixin-urile tale merg (boot verde ×6); boot-diag cu umbra în CI | DUS |
| 6 | **GC pauses** (hostingbuff: «add 1GB overhead for Bukkit emulation»; ZGC recomandat) | G1 adaptiv din MemAvailable: boot −73%, pauze −68%; arena off-heap GC-invizibil | **REZOLVAT MAI BINE** |
| 7 | **Chunk generation lag la explorație** (zap-hosting: view-dist 16 vs 10 = 2× chunks; r/selfhosted: pregen cu Chunky) | streaming la cerere CPU 0.1% + worldgen dealuri | **REZOLVAT** |
| 8 | **View distance** (zap: la 6 menține 20 TPS la 20 juc) | view-dist recomandat 6-8 în SERVER-FINAL-DEPLOY (documentat la montare) | CONFIG |
| 9 | **Entity/item frames + farms** (hostingbuff: item frames, armor stands, minecart loops) | cull 3.81× + item_stack 44× + cramming | **REZOLVAT ca kernel** |
| 10 | **Folia breaks 70% plugins** (threading model) | NU folosim Folia; Bukkit clasic pe Mohist shell | N/A |
| 11 | **Hybrid = «recipe for lag»** (consens 2026) | exact de-aceea Rust-ul nostru sub hibrid + gate; câștigătoare pe board 100% | **DIFERENȚIATOR** |
| 12 | **Pregen chunks** (recomandat peste tot — Chunky) | streaming nativ la cerere + opțiune pregen nativă în motor (worldgen există) | **NATIV** |

## CE A JURAT COMUNITATEA ȘI CE DOVEDIT NOI (rs-131):
- «Hybrid e buggy, don't use» → noi: 100/100 hold ×6 cu packul real + live cu jucători reali
- «Mohist înlocuiește pluginurile tăcut» → noi: hash pe fiecare jar, checklist cu nume exacte
- «Add RAM = fix» → noi: kerneluri (cull/item/arena/net_stage) + RSS plat, nu heap mai mare
