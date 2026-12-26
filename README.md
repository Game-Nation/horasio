# OxiHybrid — 1.16.5 Forge, cu Rust pe căile fierbinți

Server de rol Minecraft **1.16.5 Forge** (CUANTIC, ~29 moduri) + Rust prin JNI.
Jucătorii intră cu client Forge normal. Modurile și pluginurile rămân instalate.

> **Regula acestui README:** fiecare propoziție de aici are o linie de log sau un
> fișier în spate. Ce nu e dovedit scrie „nemăsurat". Dacă un număr nu are dovadă,
> nu e în README.


---

## Starea de acum, 2026-12-26 22:52Z (ce s-a schimbat fata de tabelele de mai jos)

Tabelele de mai sus au fost scrise pe branch-ul `545da0c` si sint acum depasite pe 4 puncturi. Fiecare rand are dovada lui.

**1. „11 crate-uri, niciunul pe o cale de tick” — fals.** Sint **19 nuclee** si **3 porti de agent active pe serverul real**, numarate in jurnalul de boot: `nativ_activ=2 encode_gate=3 static_store=6 tracker_gate=1` (issue #68, Rularea 167). Portile: `EncodeGate` pe `NettyCompressionEncoder` (retea), `TrackerGate` pe `ChunkManager$EntityTracker` (urmarire entitati = calea de tick), `XpGate` (clumps de experienta) + `RegionProbe` (sonda pe `RegionFile`). Jarul final: `v-final-7` → https://github.com/Game-Nation/horasio/releases/tag/v-final-7 (19.691.537 B, 17 `.so` in manifest, `the jar is what it claims to be` verde, run https://github.com/Game-Nation/horasio/actions/runs/52016921732).

**2. „Vreun castig de viteza, in % — nemasurat” — partial fals.** Masurat cu rigla: `cramming` 14 ms → 0,03 ms · `item_stack` **44,0×** (−97,7 %) · `entity_cull` **3,81×** · `net_stage` **−47 % timp / −72 % memorie** · `light_pool` **38,87 μs/sectiune, 0,03 alocari/apel, 2,02×** · `gc_arena` **0 alocari / 200.000 tick**. Pe server, A/B pe acelasi build: GC la boot **20.870 → 5.619 ms (−73 %)**, pauze **62 → 20 (−68 %)**, pauza maxima **2266 → 1246 ms (−45 %)**. Rigla si sursa fiecarui numar: `docs/CATALOG-MASURI.md`; testul de fundatie opreste build-ul daca un nucleu apare fara cifra lui.

**3. Serverul real, pe box:** 20 moduri + 14 pluginuri, **100/100 functional ×6**, boot 78 s, **lag total 0** si **0 linii „Can't keep up” pe 17+ ore** de istoric orar, **RSS 5.291 MB** cu heap `Xms12G Xmx12G` (pazit de `soak-loop.yml`, grup propriu, fara restart la fiecare raport).

**4. Ce NU e dovedit inca (si nu-l ascund):** **2×/3× jucatori** — A/B-ul pe care README-ul il cere (`hold.yml`, `jars=arclight-pack,oxihybrid`, 60 de boti, ramp 30/60, motion walk) ruleaza ACUM: https://github.com/Game-Nation/horasio/actions/runs/52020641374 · **mspt** (Mohist nu-l scoate in `live.log`, vine din boti) · **8 nuclee fara hook** (`item_stack`, `light_pool`, `stove_cook`, `spatial_hash`, `entity_cull`, `long_map`, `packet_admit`, `worldgen_noise`) · `packet_zlib` ramane oprit intentionat (al doilea zlib peste zlib) pana la probe pe pachet real.

**5. Workflow-urile nu mai sint patru.** Sint 24, iar banda de dovada e separata de banda de deploy: `soak-loop.yml` (grup `live-status`) nu mai poate fi anulat de un deploy din `live-server` si face si staging la jar fara restart.

---

## Ce e dovedit, azi

| # | Ce | Dovada | Fișier |
|---|---|---|---|
| 1 | Rust se încarcă pe serverul real și rulează | `OxiHybrid backend: nativ activ (ABI 1)` + `kernel apelat: 4 jucatori de proba` | `bench/hold/mf-2026-12-10T06-16-46Z.txt` |
| 2 | Serverul ține 100 de jucători cu jar-ul nostru în `mods/` | `ceruți 100, intrați 100, încă conectați 100` | același fișier |
| 3 | Kernelul de compresie comprimă octeți reali | `OK 65536 -> 45474 bytes native` | `bench/HOOK-PROOF.md` |
| 4 | Toate suitele Rust trec | `exit=0`, 18 suite `test result: ok` (165 teste) | `.live/rust-test.txt` |
| 5 | Nivelul 1 de compresie produce un stream citibil | `inflate(level 1 stream) == the original packet` | rulat în `build_mod.sh` la fiecare build |

## Ce NU e dovedit

| Ce | Stare |
|---|---|
| **Vreun câștig de viteză, în %** | **nemăsurat.** Niciun A/B cu jar contra fără jar nu a fost rulat până la capăt. |
| Kernelurile în `native/kernels/*` pe tick | 11 compilate, **niciunul pe o cale de tick**. Sunt scrise, testate, neconectate. |
| `worldgen_noise` paralel | kernel-ul despică volumele în benzi paralele și e dovedit bit-identic cu serialul (`bands_are_bit_identical_to_the_serial_loop ... ok`), dar **nu e pornit nicăieri**. |
| `packet_zlib` pe pachete reale | mixin-ul care l-ar chema e **oprit intenționat**: prima versiune comprima ieșirea JDK-ului în loc de payload, iar un zlib peste alt zlib e tot zlib valid — niciun fallback nu s-ar fi declanșat, iar jucătorii ar fi fost dați afară. Vezi `PacketCompressProof`. |

## Ce s-a măsurat despre servere, fără Rust

30 de jucători, aceeași mașină, Aikar flags, `bench/hold/srv-mf-2026-12-10T05-52-21Z.txt`:

| server | boot | CPU | RSS | GC |
|---|---|---|---|---|
| forge | 66 s | 2.5 nuclee | 1409 MB | 247 pauze / 2526 ms |
| arclight | 100 s | 2.8 nuclee | 1477 MB | 290 / 4198 ms |
| catserver | 106 s | 2.6 nuclee | 1461 MB | 245 / 2661 ms |

Arclight costă ~12% mai mult CPU și ~58% mai mult timp de GC decât Forge simplu, la aceiași jucători.

## Cum se rulează

Sunt **patru** workflow-uri, nu treizeci:

| workflow | ce face |
|---|---|
| `build.yml` | compilează kernelurile Rust + jar-ul modului, verifică ce e în jar |
| `hold.yml` | **testul real**: bootează fiecare server, bagă boți mineflayer, ține, scrie receipt |
| `kernel-bench.yml` | măsoară un kernel Rust cu criterion |
| `release.yml` | publică jar-ul |

`hold.yml` e singurul loc unde se află dacă ceva merge:

```
gh workflow run hold.yml -f jars=arclight-pack,oxihybrid -f players=60 -f ramp=30,60,100 -f heap=4G
```

`arclight-pack` = serverul cu moduri, fără Rust. `oxihybrid` = același server **plus**
`oxihybrid-core.jar`. Diferența dintre cele două rânduri, aceeași rulare, este
singurul număr care contează.

## Regulile proiectului

1. **Un client Forge 1.16.5 normal intră fără să instaleze nimic.** Rust nu atinge protocolul, registrele, ID-urile de bloc, handshake-ul.
2. **Ce nu bate Java stă oprit.** Fiecare kernel are comutator și fallback.
3. **Fără rescriere.** Java rămâne gazda. Rust preia doar funcții pure peste array-uri.
4. **Fără moduri de performanță de la alții** în serverul final. Se folosesc doar ca să vezi cât loc mai are Rust.

## Structura

```
mods/oxihybrid-core/   modul Forge: mixin-uri, JNI, decizia nativ/Java
native/kernels/        11 crate-uri Rust, fiecare cu teste de paritate
tools/ci/              build, mf_hold.sh, hold_pct.py (procentul), identity
bench/hold/            receipts: fiecare rulare reală, cu cifrele ei
```

Licența hibrizilor rămâne GPL. Nu se comit jar-uri de moduri, date de lume, IP-uri sau tokenuri.
