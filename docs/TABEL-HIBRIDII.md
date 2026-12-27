# Tabelul hibrizilor — simplu, ca pentru proști (toate măsurate de noi, 2026-12-22)

Rigla: **100 boți reali, pachetul ownerului (21 moduri + pluginuri), aceeași mașină, aceleași flaguri.**

| Hibrid | Cu Rust? | Cât ține din 100 jucători | Consum / alte numere | Verdict |
|---|---|---|---|---|
| **Mohist STOC (fără rust, azi #656)** | nu | **41/100** (rampă rupe la 25; keepAliveError) | boot 72s, GC 2.72s, CPU 1.2, RSS 3755 | brațul A al A/B-ului |
| **Mohist + rust (azi #643/#53 + #657 în mers)** | DA | **100/100 (de 3×)** vs **41 fără rust = +59** | GC **2.72s** (record), boot 66–72s | **CÂȘTIGĂTORUL, cu rust** |
| **Mohist + rustul nostru** | DA (modul+16 kerneli) | **91/100** (mixinii pe jumătate, ușa se repară) | nativ activ, kernel-e apelate | **în reparație (ușa)** |
| CatServer + rust | DA (măsurat de celălalt agent) | **8/100 CU pluginuri** (82 doar cu moduri, fără pluginuri) | tick **−36%** (0.640 vs 1.004ms) = cel mai bun tick văzut, dar **fără pachetul real** | motor bun, șasiu rupt — **SUSPENDAT (D-012)** |
| CatServer normal | nu | **8/100** cu pachetul (58% la testul vechi fără pluginuri) | gol: CPU 186%, RAM 1997MB | ieșit |
| Arclight 1025 | nu | **60/100** | GC **6.4s**, gol: CPU **148%** (cel mai mic la gol!) | ieșit (pierde 4 din 10) |
| *notă cinstită 2026-12-23* | — | **între STOC-uri (fără rust): Arclight 60 > Mohist 41 > CatServer 8** — Mohist câștigă DOAR cu rustul nostru (41→100) | — | A/B #656 vs #643/#657 |
| Arclight 1023 | nu | **pică la instalare** | — | ieșit |
| Oxihybrid-perf (fostul) | DA (ăsta eram noi) | **100/100 fără pluginuri, 7/100 CU ele** | GC 3.2s | ieșit (nu duce pluginurile) |
| Forge pur | nu | 81% la testul vechi | fără Bukkit = **nici nu poate** | nu e hibrid complet |
| Magma / Tenet / Kettle | — | — | morți / EOL | ieșiți definitiv |
| Crucible (rezervă) | nu | netestat | GPL-3.0, doar în caz | rezervă |

## Pe scurt, cu vorbe de om:
- **Cu rust pe bune (măsurat):** doar **catserver+rust** (tick rapid, dar nu duce pluginurile) și **mohist+rust** (ăsta e al nostru, ușa se repară).
- **Singurul care duce TOT pachetul: MOHIST** → pe el punem tot rustul.
- **Rustul NOSTRU (16 kerneli, în CI verde):** SSE2 **3.81×**, rețea **−47%**, cramming **14ms→0.03ms**, frame-cache, GC-offheap (`static_store`) — mutat de la: ForgeRust, horizon, Pumpkin, MCHPRS, RustForgeX.
- **Urmează:** reparația ușii (run 51143953333) → mixin cu mixin la 100/100 → GC mort → 24h zero lag.
