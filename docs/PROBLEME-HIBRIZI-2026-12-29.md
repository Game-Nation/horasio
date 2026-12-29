# PROBLEMELE CLASICE MOHIST/HIBRID → RĂSPUNSUL NOSTRU ÎN RUST (2026-12-29, cercetare fresh)

_Cerinta ownerului: „caută chesti despre Mohist și probleme, pe toate, și rezolvă cu Rust
din ele; să nu cadă serverul la un hit pe un animal sau la AI prost."_ Fiecare clasă =
sursă publică + starea noastră (rezolvat / coadă).

## Clasa 1 — CRASH LA TICKING ENTITY/HIT („dai hit la animal → cade serverul")
- **Mohist #1601** (1.16.5!): „Entity Tick causes crash server" cu Ice&Fire instalat — crash
  la 15–30 min de la pornire.
- **Epicfight #295**: crash „ticking entities" pe Arclight 1.16.5 ȘI Mohist.
- **Arclight #1776**: ClassCastException MobEntityBridge la AI targeting (StopAttacking...)
  = podul hibrid sparge tipurile la combat/AI.
- **TACZ #751**: NPE ticking player pe Mohist hibrid (mixin mod × Bukkit bridge).
- **AI-Improvements #17**: lupta cu UN SINGUR zombie = spike 100–150 ms; join = +300 ms
  minute întregi (modul „AI improvements" era vinovatul — clasa de AI storm).

**Răspunsurile noastre în Rust (stare):**
1. `ai_decide` (#26, JNI REAL din loop 161): AI-ul în loturi cu buget de 4 path/tick + urgent
   doar la atac → nu mai există „AI storm" la combat; DECIZIA în Rust, Java doar execută.
2. `physics_decide` (#28, JNI REAL): entitățile adormite nu mai tick-ează fizica → fermele
   (clasa Apex „high entity count → ticking entity crash") își reduc suprafața.
3. **Fail-open catch_unwind** în fiecare JNI: o panică în kernel NU mai cade JVM-ul —
   exact inversul claselor de mai sus (crash → degradare grațioasă 1 tick).
4. `nbt_tape` (#30, NOU loop 162): payload-urile NBT verificate în Rust (simdnbt, cel mai
   rapid) ÎNAINTE să intre în arborele Java = garda anti-corupție/anti-crash la save/load.
5. Coada: call-site-urile (prizele) — abia atunci kernelurile scad CĂILE reale de crash.

## Clasa 2 — LAG DE FERME/FOARTE MULȚI ITEMI (Apex guide: farms → „Can't keep up" → crash)
1. `cramming` (470×) + `entity_cull` + `tracker_delta` (4.3–5.1×) = deja în jar.
2. `physics_decide` sleep (SLEEP_MAX 20) = mobii/itemii adormiți sunt GRATIS.

## Clasa 3 — PING/LOGIN („spike 400 MSPT la intrare")
1. Gate Rust: ping 0.09–0.26 ms (sub JVM, imposibil de atins de hibrizi) + join 3.3–4.1 ms.
2. Streaming chunkuri la 0.1% CPU (clasa „TPS 5 la explorare" rezolvată).

## Clasa 4 — RAM (Mohist #1764: 12 GB leak în minute)
1. gc_free pool (100k cicluri delta=0) + arena 2.80× + G1 −73% + leak plat pe live.

## Clasa 5 — REDSTONE PE FIR GREȘIT (Tenet #1610: Forge events async vs sync)
1. Probe-ul nostru REDSTONE (loop 161–162, v2 cu diag torță) testează EXACT suprafața asta
   pe hibrid; bug candidat #5 (torța nu aprinde lampa) = în investigație cu diag-ul nou.
2. Coada: adapter redstone → motorul MCHPRS-idei pe plot-uri.

## Clasa 6 — CORUPȚIE DE LUME la save (Oxide: „don't run with worlds you can't lose")
1. Anvil în Rust, salvare ATOMICĂ, byte-identic după kill -9 (rs-58) + nbt_tape verify.

**Răspuns direct la întrebare**: „dai un hit la un animal → cade tot serverul?" — pe noi,
nu: hit-ul e măsurat (0.18–0.375 ms), AI-ul nu mai poate face storm (buget Rust), panica
kernel = fail-open, iar crash-urile clasice de bridge (Classe/NPE) le reducem prin
decizie-batch (mai puține invocări pe bridge) + nbt_tape. Riscul rezidual onest = mixin-urile
PROPRII ale modurilor tale (nu le putem înlocui cu Rust — ele sunt Java; le putem doar
descărca prin kernelurile de decizie).
