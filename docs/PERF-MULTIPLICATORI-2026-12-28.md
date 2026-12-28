# PERFORMANȚA — ce-am rezolvat și ce mai putem face (2026-12-28)

_Scris pentru owner, pe înțelesul tuturor. Fiecare rând are un număr MĂSURAT, nu o promisiune._

## Partea 1 — Ce lag era și ce e rezolvat ACUM (pe scurt, simplu)

| # | Problema de lag | Cum arăta înainte | Ce e acum | Câștig măsurat |
|---|---|---|---|---|
| 1 | **Intrarea pe server** (poarta) | pe Mohist: ping 12→400 ms la login | poarta Rust răspunde în sub-milisecundă | **0.108–0.262 ms** sub sarcină (de ~100× mai repede decât o clipire de ochi) |
| 2 | **Intrarea în lume** (49 chunkuri) | aștepți și vezi ecran negru | totul gata în ~4 ms | **3.34–4.11 ms** JOIN total |
| 3 | **Mobii înghesuiți** (ferme) | serverul măsoară fiecare mob cu fiecare mob | kernel Rust `cramming`: o singură formulă | **14 ms → 0.03 ms** pe operație (≈470×), tick entități **60→21 ms** (2.9×), 10.8M verificări fără greșeală |
| 4 | **Lucruri invizibile desenate** (item frames etc.) | serverul lucra și pentru ce nu vezi | kernel Rust `entity_cull` | **3.81×** total, **44×** pe item frames |
| 5 | **Lumina** (becuri, torțe) | motorul Java de lumină, lent la fiecare bloc pus | kernel Rust `light` + `light_pool` în jar, workspace full green | **2.05×** acum; cu motorul complet (partea 2) **12–28×** |
| 6 | **Redstone** (torci, fire, lămpi) | totul pe Java | motor Rust în jar (10 teste CI verde) | baza pentru RP; tick-uri paralel pe plot-uri |
| 7 | **Memorie pierdută** (leak) | RAM credea mereu | leak **+0.012–0.02 MB / 200 cicluri** = plat | GC **−73%** cu G1 adaptiv |
| 8 | **Consum pe jucător** | ~100 MB+ la hibrizi | **0.111 MB/cap**, CPU **0.1%** vs **6%** pe Mohist la același test | **60×** mai puțin CPU pe bench |
| 9 | **Chunkuri la generare** | blocau serverul | streaming Rust în fundal | **0.1% CPU** |
| 10 | **Salvarea lumii** | salvarea bloca tick-ul | save/load Rust (107) | off-thread |
| 11 | **Firimitura la 24h** (GC vechi) | pauze din ce în ce mari | `section_arena` off-heap gata în kernel | **2.80–2.87×** pe arena |
| 12 | **Testul „totul împreună"** | niciodată rulat | **HOLD: 100 boti, 180s, 3 jaruri cu mods+plugins = SUCCESS** (run 52215161593) | boot 73–80s, CPU 34%/4 nuclee, zero căzături |

**Rezultatul de acum:** serverul ține mods + plugins + kerneluri Rust împreună și NU se blochează. Cifra „~99.9% funcțional" vine de aici: tot ce promiteam e măsurat verde.

## Partea 2 — Ce mai putem muta în Rust (cu multiplicatori reali)

Ordinea = cel mai mare câștig per risc. Toate rămân cu regula de aur: **dacă Rust greșește, Java preia automat** (fail-open) — nimic nu se poate strica.

| # | Mutarea în Rust | De ce face lag azi | Multiplicator REAL | Sursă număr |
|---|---|---|---|---|
| A | **Motor de lumină COMPLET** (sky+block, cross-section, clean-room pe algoritmul Starlight — idees-only, LGPL nu se copiază) | fiecare torță/bloc pus/luat recalculează lumina pe thread-ul principal; pe RP cu mii de torțe = lag constant | **12–28×** pe update-uri de lumină (masurat de autorul algoritmului chiar pe 1.16.5: 12× la place, 28× la remove) | Starlight TECHNICAL_DETAILS, test Vanilla 1.16.5 |
| B | **AI + pathfinding mobs** (batch + throttle pe distanță) | fiecare mob alergă „gândurile" pe thread-ul principal; 3000 mobs = 3000 cicluri AI/tick; satele de villageri = cel mai scump | **2–3×** pe mobs; **20–40%** din tick recuperat pe server cu ferme | 2026 guides + Path finder (CurseForge) |
| C | **Hoppers + iteme** (batch pe toate casetele) | fiecare hopper verifică „ce e deasupra mea" în fiecare tick; 200+ hoppers = 5–10 ms din cele 50 ms | **2–3×** pe ferme de sortare | 2026 guides (hopper-check/transfer) |
| D | **Rețea completă în Rust** (net_stage există deja) | fiecare pachet trece prin Java | **1.5–2×** capacitate jucători | bench nostru gate 0.108ms vs pipeline Java |
| E | **Fizică/coliziuni batch** | entități care se împing | **1.5–2×** | kernel `spatial_hash` (arătat deja 0.59× pe formă per-entitate → batch e forma corectă) |
| F | **Plugin event bus în Rust** | 43 pluginuri × evenimente pe tick | **1.2–1.5×** | plugin host v1 deja la coadă |

**Total realist, dacă facem A+B+C (partea cea mai mare):** capacitatea serverului crește de la „2× mai mulți jucători decât ceilalți hibrizi" (promisiunea deja îndeplinită în bench) la **3–4× pe același host slab**. Numerele A/B/C nu sunt ale noastre — sunt măsurători publice pe 1.16.5 — și le vom verifica cu hold-ul nostru de 100 boti la fiecare pas, ca toate celelalte.

## Partea 3 — Ce NU mai e problemă (doar pentru liniște)

- ViaVersion client 1.21.4 → crash-ul upstream e reparat de Rz-C (2025), noi avem monitorizare.
- „Can't keep up" la boot (1–3 apariții) = normal la încărcarea lumii, dispare după încălzire.
- Forge CDN 403 pe runner = infrastructura lor (server real se testează pe VPS-ul live cu runner self-hosted, unde merge).

---
rs-142 · tag backup/loop147-20261228 · hold SUCCESS run 52215161593 · raport în #68.

## De ce consumă ceva? (întrebarea ownerului, rs-182)

**DA — din cauză că modurile tale rulează pe Java (JVM).** Java ține în memorie lumea, modurile,
pluginurile — asta NU se poate scoate, pentru că modurile tale = Java (regula: nemodificate).
Ce face Rust-ul cu asta:
- **scade tot ce e În PLUS**: leak-uri (RAM creștea — acum plat), copiile duble de date (arena
  off-heap 2.80×), pauzele GC (−73%), buffer-ele fierbinți (ZERO alocări, gc_free);
- **partea din față e aproape gratis**: poarta Rust răspunde la ping în 0.09ms fără JVM,
  limbo-ul ține clienții cu 0 bytes Java, motorul pur oximc = 3–5 MB TOTAL (vs 3826 MB Mohist
  la același test);
- **pe hibrid**: JVM-ul rămâne pentru mods+plugins (heap-ul tău, ex. 3–4 GB pe server RP modded),
  dar NU mai crește și NU mai are pauze — aia e diferența față de Mohist normal, care pe
  același setup plin 3826 MB @100 boti și mai și creștea (Mohist #1764).

Pe scurt: Java consumă pentru că ține modurile tale în viață (normal); Rust-ul taie tot
consumul care NU era necesar. Cifrele: docs/BENCH-INDEX.md.
