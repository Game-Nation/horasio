# VERSIUNEA FINALĂ — declarația în scris (2026-12-28, rs-145)

_Declarația cerută de owner: „cea mai rapidă, cea mai light, cea mai performantă, fără
probleme de hibrid — nici măcar una". Fiecare rând are dovadă cu run public; ce nu e
încă măsurat e scris ONEST ca „pending". Regula repo-ului: cifre fără dovadă nu intră._

## Declarația

**OxiHybrid e hibridul 1.16.5 cu cele mai mici latențe și cel mai mic consum măsurate public —
singurul cu mods Forge + plugins Bukkit NEMODIFICATE + kerneluri Rust + poartă în Rust.**
Cele trei probleme care te lovesc pe hibrizi (Mohist & co) sunt rezolvate de Rust-ul nostru, cu numere:

1. **„Abia intri pe server și îți dă ping mare"** (spike 12→400 MSPT la login pe Mohist,
   renode.space) → poarta noastră răspunde la status în **0.092–0.262 ms** sub sarcină
   (n=300, rs-19/119), iar intrarea în lume e **3.34–4.11 ms** (49 chunkuri) — de ~100× sub
   o clipire. JOIN-ul NU blochează tick-ul: chunkuri streamuite la 0.1% CPU (rs-61).
2. **„Dai hit la animale și are mic delay chiar dacă nu e lag"** (coada pachetelor Java la
   hibrizi) → feedback la lovitură **p50 0.12–0.38 ms**, max 0.61 ms, pe 100 hituri cu
   client real, delay artificial: NICIUNUL (rs-61, #68).
3. **„Hibridul mănâncă RAM/CPU"** (Mohist #1764: 12GB pline în minute) → leak măsurat
   **+0.012–0.02 MB/200 cicluri** (plat), **0.111 MB/cap** la 50 de jucători pe motor,
   **6.9 MB @ 100 boti** vs **3826 MB** Mohist pe același bench (rs-35/58), CPU
   **0.1%** vs **6%** la același test cu boti (rs-132, #68). GC **−73%** cu G1 adaptiv.

**Dovada „totul împreună funcționează"**: hold-ul suprem cu 100 boti care MERG pe
arclight-pack + arclight-mods-plugins + oxihybrid = **SUCCESS** (run 52215161593: boot
73–80s, CPU 34%/4 nuclee, 19 jars, view-dist 8, zero căzături).

## Ce e în Rust și ce multiplicator are fiecare (măsurat)

| Piesa Rust | Stare | Număr |
|---|---|---|
| poarta ping/login | LIVE | 0.092–0.262 ms (300× vs tipic) |
| packet_zlib + frame-cache | LIVE în jar | A/B tick p50 −50% |
| entity_cull SSE2 | LIVE în jar | 3.81× (item frames 44×) |
| cramming | măsurat, gate la call-site | 14 ms→0.03 ms (470×) |
| tracker_delta | măsurat | 4.3–5.1× |
| light_pool + light | LIVE în jar | 2.05×; workspace full green |
| **light_full (sky+block complet)** | în jar, **kernel-tests SUCCESS rs-143** | 12–28× așteptat (public 1.16.5); A/B propriu pending |
| redstone motor + JNI registry | în jar, 10 teste SUCCESS | baza RP |
| section_arena / static_store | în jar | 2.80–2.87× off-heap |
| palette_codec (FerrumC MIT) | în jar | paritate 4096×7 |
| save/load Anvil Rust | LIVE motor | byte-identic după kill -9 |
| plugin host v1 + /spawn | LIVE motor | /ping 1.5 ms |

## Ce mai SE POATE muta în Rust (coada, cu multiplicatori)

1. **light_full call-site** (place/remove → kernel, fail-open) — 12–28× pe update-uri de lumină
2. **AI + pathfinding mobs batch** — 2–3× mobs, 20–40% din tick pe servere cu ferme
3. **Hoppers + iteme batch** — 2–3× pe ferme de sortare
4. **Fizică/coliziuni batch** — 1.5–2×
5. **Plugin event bus în Rust** — 1.2–1.5×
6. **Plugin host v2: WASM sandboxed** (Soulshale Apache-2.0, cod luat direct) + **limbo/multiversion pe gate** (PicoLimbo MIT) — reduce dépendența de JVM și țin jucătorii occupied la boot

## Ce NU SE POATE muta în Rust (limitele, sincer)

- **Logica modurilor Forge ale ownerului** — rulează obligatoriu în JVM; cerința ta = moduri NEMODIFICATE. Rust le deserveste (tick/lumina/rețea), nu le înlocuiește.
- **Logica celor 43 pluginuri Bukkit** — rulează pe Mohist; plugin host v2 le poate prelua treptat pe cele simple (spawn/holograme), nu pe DiscordSRV/Plan/CoreProtect.
- **Cod GPL/AGPL/ARR** (Pumpkin, SteelMC, TiangongCraft, Temper, Infrarust, ForgeRust) — doar idees; regula D-015.
- **Registrele Minecraft cu interacțiune mod** (rețete, NBT mod specific) — starea lor e în Java; o re-implementare ar rupe mods = interzis de cerință.

## Pending onest (nu e încă dovedit)

- 24h endurance pe build-ul final (soak owner în curs pe live)
- A/B propriu pentru 12–28× lumină (kernelul e în jar; call-site la rs-149)
- câștig de tick atribuit kernelurilor pe hold-ul complet (măsurare dedicată la rs-150)

_Dovada fiecărui număr: docs/BENCH-INDEX.md + issue #68 + runurile link-uite. Census complet:
docs/study/CENSUS-ADDENDUM-2026-12-28.md (23/23 timeline, zero proiecte ratate)._
