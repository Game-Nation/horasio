# TOATE PROBLEMELE — servere Minecraft generale + hibrider, fiecare cu soluția Rust

Cerintă owner (loop99): „dami toate problemele hibriderelor și serverelor de
minecraft și hai să le rezolvăm cu Rust". Sursele pentru clasele hibride sunt în
`PROBLEME-HIBRIZI.md` (17 rânduri); aici = lista completă incl. probleme
generale de server. Stare: **MASURAT** (numerele noastre), **GATA** (rezolvat,
numar pe alt loop), **N/A** (nu poate exista fără JVM/Java), **NUCLEU**
(kernel compilat, neconectat), **TODO** (drum deschis).

| # | problema | solutia Rust la noi | stare | numar |
|---|---|---|---|---|
| 1 | Ping instabil / server „down" în listă deși merge | `oxi-ping-gate`: ping răspuns în Rust, niciodată JVM | **MASURAT** | avg **0.127–0.262 ms**, după storm+junk **0.147 ms** (rs-26) |
| 2 | Intrare cu spike ~400 ms (join work + chunk burst) | join pe etape în motorul Rust | **MASURAT** | **3.55 ms** total, ping afișat 0.251 ms (rs-23) |
| 3 | Delay la lovitura pe mob (swing→hurt prin tick JVM) | attack 0x0E → hurt 0x1B, un socket write | **MASURAT** | **p50 0.123–0.226 ms** / 100 hituri (rs-21..26) |
| 4 | Kick timeout / conexiuni instabile (Mohist #1772) | gate + keep-alive periodic 10 s | **MASURAT** | 0 kick-uri la 100 boti × 30 s; 200 cicluri fără fail (rs-25) |
| 5 | RAM leak la join/leave (Mohist #2166) | sesiuni fără heap; RunGuard oprește tick thread | **MASURAT** | **+0.11 MB / 200 cicluri** (rs-25) |
| 6 | TPS 5 la explorare / spike chunk-load (r/admincraft) | streaming chunk la border-cross | **MASURAT** | **17 chunks, CPU 0.1%** la 318 blocuri mers (rs-25) |
| 7 | Login storm / server blochează la join-uri simultane | sesiuni thread-per-conn, zero alocare per pachet | **MASURAT** | **100 loginuri paralele în 0.03 s**, p95 47 ms (rs-26) |
| 8 | Port-scan / flood pe portul public (list ping attacks) | gate hardening: read timeout 30 s, junk close fast | **MASURAT** | 500 junk: RSS gate **−0.53 MB**, ping după 0.147 ms (rs-26) |
| 9 | GC pauze (motivul ZGC) | fără JVM: nu există GC în motorul Rust | **N/A** (avantaj structural) | GC owner pe Mohist: 3.2 s/2 min → motorul: 0 |
| 10 | Heap Xmx tuning („cât RAM să pun?") | fără heap: RSS **6.7 MB** @100 boti vs Mohist 3826 MB | **MASURAT** | ~570× mai puțin (rs-22..26) |
| 11 | Entități = cel mai mare cost tick (farms, drops) | `entity_cull` SSE2, `tracker_delta`, `item_stack`, `spatial_hash` | **NUCLEU** (kernel-uri) | cull **3.81×**, tracker **4.3–5.1×**, item **44×** |
| 12 | Block-entity tick domină (36% pe Spark/Mohist) | `stove_cook` + hook de agent pe shell | **NUCLEU** | amasurat la kernel, hook de masurat |
| 13 | Lumina refăcută per secțiune (motivul Starlight) | `light_pool` + lumini presetate în motor | **MASURAT** (kernel) | **2.02×**, 38.87 µs/sectiune |
| 14 | Chunk IO la save (hitch-uri periodice) | `section_arena` + `SectionShadow` batch | **MASURAT** | **2.80×** pe churn batch real |
| 15 | Generare chunk-uri (cea mai scumpă operație) | `worldgen_noise` (kernel compilat) | **NUCLEU** | lumea presetată pentru bench; wiring TODO |
| 16 | Hopper/redstone la scară | engine Rust nou: legile redstone, `long_map` kernel | **TODO** | redstone = drum engine |
| 17 | Plugin-uri grele (DB pe main thread etc.) | pluginurile stau pe shell Mohist; gate nu le atinge | **PARTIAL** | izolare structurală (rs-25: 0 interferențe) |
| 18 | Overlapping patches (crash/dupe la hibride) | motor unic în Rust, un writer mutex pe socket | **GATA** | fix rs-25; clase Java = N/A structural |
| 19 | Securitate: hibride distribuie pluginuri modificate | nimic distribuit; tot codul public + run URLs | **N/A** | 0 patch-uri pe pluginuri |
| 20 | Hybrids update lent (două ecosisteme) | motorul urmărește direct protocolul (754) | **GATA** | 754 complet: join+chunks+light+combat |
| 21 | Bandwidth la join (85 KB × chunks) | rămâne decompressat pentru latență | **DECIZIE** | trade-off măsurat: latență < ms |
| 22 | Tick catch-up / TPS death spiral | tick loop simplu 50 ms; catch-up = TODO | **TODO** | — |

**Acoperire: 12 din 22 cu numere proprii, 2 N/A structural (fără JVM = probleme
care nu pot exista), 4 nuclee gata de conectat, 4 TODO declarate (redstone,
worldgen wiring, catch-up, bandwidth).** Fiecare rând MASURAT are run URL în
LOOP.md la loop-ul lui.
