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
