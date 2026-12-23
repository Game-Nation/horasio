# RUST-STATUS — ce promite, ce e legat, ce lipsește (audit 2026-12-22)

Regula acestui fișier: **fiecare rând are o ușă LIVE sau e marcat IDEL** — un crate
verde care nu rulează în joc nu e performanță, e depozit.

## A. Crate-urile NOASTRE (native/kernels —17) și ușa lor în joc

| crate | ce a promis (măsurat) | ușa în joc | stare |
|---|---|---|---|
| spatial_hash | 3x→5.36x la batch 64→4096 | VoxelShapeSweepMixin | **MOARTĂ pe Mohist (#647 = 43/100)** → poartă ASM proprie |
| packet_zlib | −47% rețea | PacketDeflateMixin | moartă (mixin) → poartă ASM proprie |
| cramming | **14ms→0.03ms** (10.8M oracle) | niciuna | **CEL MAI MARE CÂȘTIG NELEGAT** |
| static_store | extractor GC D-011 (pattern ForgeRust) | 0 call sites | IDEL — consumatorul următor |
| entity_cull | clean-room horizon-simd | CullHook | parțial |
| afk_idle | decizii AFK | doar self-test (jucători falși) | IDEL-demo |
| packet_admit | admit packets | 0 callers | IDEL |
| tracker_delta, clumps_xp, stove_cook, tick_budget, tick_loop, long_map, worldgen_noise, light, host | bench/parțial | majoritar bench | IDEL-parțial |

**Probele de porți (toate curate):** mixins OFF = **91/100 și 100/100 (#643)** ·
NetworkCompress = 50/100 · VoxelShapeSweep (APPLIED) = 43/100 → **orice mixin pe
Mohist costă zeci de jucători** (clasele patch-uite de Mohist + re-scrierea mixin).
Reparația: **poarta noastră ASM via -javaagent (proprie, fără serviciul mixin 0.8.4)**
acolo unde nu există eveniment Forge; Forge-event prima alegere unde ajunge.

## B. Ce promite ForgeRust (v1.0.0 decompiled) și lipsește ÎN JOC

| ForgeRust | oglinda noastră | în joc azi? |
|---|---|---|
| StructureStore | **static_store** (clean-room MIT) | NU (0 call sites) |
| RecipeInvertedIndex | **LIPSEȘTE** (crate nou, clean-room) | — |
| LangStore / CookedStore | lipsește / stove_cough parțial | parțial |
| ChunkCompact + Section store | **LIPSEȘTE** (secțiuni off-heap) | — |
| cull mask | entity_cull ✓ | parțial |
| light / worldgen pipeline | light + worldgen_noise ✓ | bench |
| MemoryStats / Trim | **gc_watch** (felie D-011) LIPSEȘTE | — |

## C. Ordinea de legare (ușă măsurată → număr → următorul)

1. **Poarta ASM proprie #1** pe seam non-mixin (cea mai mare fereastră: spatial_hash
   sau cramming) → run cu țintă ≥91/100 (referința mixins-off).
2. static_store pe primul blob real (structure NBT) + `used bytes` în RAPORT.
3. recipe_index clean-room, gc_watch — doar după ce2 are consumator viu.
4. Hibrizii: **eliminați** (farm = doar Mohist; parallel/pair = doar buton manual, D-012).

Fiecare pas = un run cu număr; nimic nu se leagă fără măsurătoare.

## E. CE BĂGĂM CEL MAI BUN — decizia după re-pasarea server-next.md (owner:2026-12-23, D-014/D-015)

Secțiunile5-8 ale Horizon-ului sunt manualul „cum fac marii" — selectăm câștigătorii per zonă:

| # | piesă (sursă) | problema noastră pe care o rezolvă | ținta cu număr |
|---|---|---|---|
| 1 | **Chunk frame cache** (horizon5.3 — „re-sends = most of the bandwidth") | re-trimiterea chunk-urilor re-encodează la fiecare jucător | re-sends → memcpy; bandwidth/jucător scade |
| 2 | **Entity tracker = deltas** (horizon5.4, `mob_meta` ~3%; kernelul `tracker_delta` există) | rebuild per-tick per-entitate ×vieweri | CPU/jucător scade; kernelul se leagă |
| 3 | **Prepared login frames** (horizon5.2 — ei: join74-93ms p50) | **login med4.85s, p9520s = frâna de la rampă100** | join p95 <2s → rampa ține100 curat |
| 4 | **Saving+light pe workers** (horizon5.5 — light18.7%→0.3%) | light pe tick + autosave spike | light kernel rebuild + snapshot off-tick |
| 5 | **Sections off-heap** (ForgeRust) | RSS3765MB | țintă Soulshale-style (ei:304MB@100) |
| 6 | **I/O pool** (horizon5.1) | Netty deja off-tick — echivalent parțial | măsurat, nu prioritate |

Ordinea porților:1+2 prin poarta ASM (același mecanism),3 în Java+cache,4+5 = construcții următoare. Fiecare = un run.

## F. Candidat la înlocuire Rust (nu acum — când kernelul există)
- **item_stack** (candidat): un kernel care îmbină dropurile apropiate = zItemStacker mai târziu scos.
  Motivul tehnic: culling-ul (entity_cull SSE2) reduce procesarea per-vizibilitate, NU numărul de
  entități — stacking-ul taie numărul (tick + RAM + pachete). Până atunci zItemStacker rămâne.

## G. HOST-urile reale ale ownerului (2026-12-23) — schimbă țintele
| host | CPU | RAM | consecință directă |
|---|---|---|---|
| mic | **1 vCPU** | **4 GB** | idle-ul de **244%** măsurat azi = **2.44× capacitatea lui** → PE1 CPU rulează în pierdere; **țintă idle <100%, ideal <50%**; heap3G devine periculos (OS+native+3G > 4G) → **heap adaptiv: ~2–2.5G pe hostul mic** |
| mare | **2 vCPU** | **12 GB** | confort RAM; CPU = regula MSPT p50 ≤16ms pe2 nuclee |

- **`item_stack` nativ (întrebarea ownerului)**: DA — e în §F, iar pe hostul mic fiecare entitate
  în plus costă dintr-un singur nucleu; ajută **mai ales în burst-uri** (lupte, mine, farms = mii de
  dropuri), modest în liniște. Se construiește când ajungem la ușile §E (nu e blocaj pentru hostul mare).
- **Ce devine CRITIC pe1 CPU**: (1) idle244% → coborât (JIT churn + liquid-tick + nightconfig = țintele
  §F v4), (2) login p95 → pe1 nucleu login-ul se luptă cu tick-ul, (3) heap adaptiv ca să încapă în4GB.
