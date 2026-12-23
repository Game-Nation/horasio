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
