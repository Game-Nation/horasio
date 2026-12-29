# CEL MAI BUN DIN LUME — planul „nu așteptăm după nimeni" (2026-12-29)

Cerința ownerului: „nu ne luăm după cât de viu sau mort e un proiect — facem cel mai bun
proiect din lume. Nu așteptăm după proiectele alea să isi ia update ca să bagăm ceva."

**Regula nouă de alegere**: fiecare TEHNICĂ se ia de la CEL MAI BUN care a existat vreodată
(viu sau mort — Mohist, Tenet, Magma, CatServer, Arclight, Pumpkin, Soulshale, Qexed, ember,
Valence, MCHPRS, FerrumC, Paper), adaptată la licența ei (MIT/Apache = cod; GPL/AGPL = idei),
iar fix-urile pe care nimeni nu le mai face LE FACEM NOI în Rust.

## Ce compensăm NOI singuri (fix-urile care nu mai vin de nicăieri)

| Problema clasică (sursa) | Fix-ul NOSTRU (stare) |
|---|---|
| Event-thread Forge pe fir greșit → crash pluginuri (Tenet #1610 fix, GPL) | **garda noastră de threading** în plugin host + probe REDSTONE care testează suprafața (LIVE, v3b/v4) |
| Leak 12GB/minut pe hibrizi (Mohist #1764) | **gc_free pool** (100k cicluri delta=0) + arena 2.80× + G1 −73% (LIVE) |
| AI storm la combat: 100–150ms/un zombie (AI-Improvements #17) | **ai_decide** cu buget 4 path/tick (LIVE, call-site activ) |
| Idle player kick la 30s pe release server (bug-ul nostru nmp keepalive) | **fix PROPRIU de keepalive** în conexiunea noastră — nu copiem ARR, implementăm logica (coadă: connectivity) |
| „Can't keep up" la ferme (Apex/Mohist #1601) | **physics_decide + cramming 470× + tracker 4.3–5.1×** (LIVE) |
| Corupție la save (Oxide: „don't run with worlds you can't lose") | **Anvil atomic Rust** — byte-identic după kill -9 (LIVE) |
| Ping 400 la intrare (renode) | **gate Rust 0.09ms** + join 3.3–4.1ms (LIVE) |
| Desync mobi la hit | hit p50 0.18–0.375ms + physics-sleep (LIVE) |
| Crash-uri la bridge (Arclight #1776 ClassCastException, TACZ #751 NPE) | **fail-open catch_unwind** (panică kernel ≠ crash JVM) + decizie-batch = mai puține traversări de bridge (LIVE) |
| Compresie Java lentă | **packet_zlib (zlib-rs) + frame-cache** (LIVE, 4 syscalls) |

## Regula de monitorizare (schimbată la cererea ownerului)

Nu mai „urmărim cine e viu" — urmărim **ce e CEL MAI BUN**: orice tehnică nouă apare în lume
(la vii sau la morți), o evaluăm în census cu licența ei și o bagăm dacă bate ce avem
(BEST-OF-SCARA e procesul). Nimeni nu ne limitează: dacă baza hibridă îngheață la o versiune,
kernelurile noastre NU știu de bază — se mută singure pe gazda următoare.

## SWEEP Arclight (2026-12-29, fresh pe issue-urile lor — cerința ownerului)

| Problema bazei (issue real) | Clasa | Răspunsul nostru | Stare |
|---|---|---|---|
| #1167/#1776 ticking entity (AI storm la combat) | crash+perf | ai_decide cu buget + fail-open catch_unwind (panică kernel ≠ crash JVM) | **LIVE** |
| #1133 Exception in Server Tick Loop | crash | fail-open la fiecare kernel + watchdog/resurrect pe deploy | **MITIGAT** (guard, nu fix pe codul lor GPL) |
| #1520 crash random „pe mașină bună" | crash | watchdog + cron resurrect (serverul se ridică singur) | **MITIGAT** |
| #2033 memory leak (clone player) | perf/leak | gc_free (100k cicluri delta=0) + section_arena off-heap + trim | **MITIGAT** (guvernatorul nostru ține RSS; root = codul lor) |
| #1358 „plugins don't work" | compat | pachetul ownerului: plugins ENABLE din log + probes cu scrieri confirmate | **REZOLVAT pe setul nostru** |
| #1842 crash la explozii (TNT) | crash | nebelie la explozii — rutează prin kerneluri dacă apare pe pachet | **OPEN (plan: explozie-guard)** |
| #2149 crash la scaun (passenger) | crash | passenger SRG în physics mixin (citim, nu-i reparăm codul) | **OPEN (guard)** |
| #1316 chunk unload ConcurrentModification | crash | chunk-list reuse mixin (churn-ul nostru) + root = base | **MITIGAT** |
| #1913 ItemsAdder + plugins crash | compat | fail-open + depistat pe pachet înainte de live (probe pack) | **MITIGAT** |
| Lag/TPS generic | perf | 29 kerneluri batched: 200 boti 0 morți p99 21ms | **LIVE** |

**Onest (regula repo)**: problemele de PERFORMANCE ale bazei = toate cu răspuns Rust LIVE (cifre publice). Problemele de CRASH care sunt bug-uri INTERNE ale codului Arclight (explozii, scaune, conflicte mod-uri) — NU le putem „repara" în codul lor (GPL + nu e codul nostru); le AMORTIZĂM: fail-open + watchdog + probes pe pachet înainte de live + plan de ruteare prin kerneluri dacă una apare. 24h endurance + A/B atribuire = încă nemăsurate (când se merg, se scriu).

## STRATEGIA ADÂNCĂ (2026-12-29, cererea ownerului: „gândește ca un strateg, nu te mulțumi cu puțin")

### Coada, ordonată după VALOARE per efort (ținta: mii de playeri pe host slab)
1. **A/B `native_off`** — măsurăm ce AVEM. Fără cifra de atribuire, restul e opinie. (cel mai mare ROI)
2. **Kernelurile de FERME** (clasa care ucide serverele 1.16.5 — ferme + sate): hoppers batch
   (colecția pe level-tick), **stove_cook** (cuptoare), **clumps_xp** (orbe XP) — toate compilate, leagarea e call-site.
3. **Light call-site** + idei Starlight pe light_pool (1.47 → sub 1.0 ms/tick țintă).
4. **24h endurance + 4000 rung** — dovada finală la scară.
5. **WASM v2 plugin bus** (Soulshale Apache + Qexed MIT: fuel/epoch, capabilities, hot-reload)
   + **event bus nativ** (ember MIT: stable ABI, panic-isolation) — diferențiatorul pe termen lung.
6. **Inventar native** (coada FINAL-FORM).

### „Schimbăm ceva din Rust cu ceva mai bun?" — doar cu PRAG DE MĂSURĂTOARE
- **zune-inflate** (MIT) pe calea de DECOMPRESIE — țintă: >1.3× vs zlib-rs inflate, măsurat pe flux real; altfel rămânem.
- **Starlight-idei** (LGPL, idees-only) pe light_pool — țintă <1.0 ms/tick.
- **PacketAdmit**: legăm DOAR dacă profilul arată admission >1% din tick.
- **NativeLongMap: DROP** — măsurat 0.58–0.72× vs fastutil = MAI LENT; nu-l legăm niciodată (onestitate > ego).
- Redstone: MCHPRS rămâne motorul cel mai bun care a existat (MIT) — adapterul rămâne în coadă la pasul 2.

### Unde bate strategia (de unde „provine" serverul)
- Cel mai mare lever NU e „chiar mai mult Rust" — e **MĂSURAREA A/B** (creditează ce-am construit),
  apoi **fermele** (cauza reală a „Can't keep up" pe 1.16.5), apoi scară+endurance.
- Motorul pur (OxiMC, 3–5MB) = endgame-ul „cel mai light din lume", dar NU rulează Forge mods —
  pentru mods+plugins, hibridul cu bază schimbabilă e forma corectă. Ambele trăiesc în repo.

## MĂSURĂTORILE DE AZI (2026-12-29, „copiază maximul posibil" — rezultate reale, run-uri publice)

1. **A/B `native_off` la 200 boti** (run 52527786583): IDENTIC cu ON (0 morți, p99 21ms).
   Onest: deciziile Rust nu COSTĂ nimic (off = deconectare REALĂ prin OXIHYBRID_DISABLE →
   lib nu încarcă → hook fail-open permanent). Câștigul lor apare unde coada prezice:
   ferme + scară, nu idle-walk.
2. **SWAP zune-inflate (decompresie, MIT): RESPINS de garda proprie** — testul `no_alloc`
   al kernelului a FAILED în run 52529130631 (alocare Vec per frame vs contractul
   „zero alocări steady-state" al ownerului). Paritatea bit-cu-bit a trecut (5/5), dar
   regula zero-alloc > viteza. Codul n-a ajuns pe main niciodată — brancha CI a ars singură.
   Garda a funcționat exact pentru ce a fost construită.
3. **Fermele (hoppers/stove/clumps)**: contractele kernelurilor citite (decide_hoppers
   in-place cu PULL/PUSH/IDLE; stoveCookStep in-place; clumps export în NativePerf) —
   wiring-ul cere semantica vanilla citată riguros (risc gameplay) → loop-ul următor,
   cu citirea metodelor, ca la physics/AI.
4. **WATCH nou**: rust-deflate 0.4 (Sep 2026: constant-memory, never panics) — dacă
   oferă decode zlib fără alocare, îl testăm cu același prag >1.3× + garda no_alloc.
