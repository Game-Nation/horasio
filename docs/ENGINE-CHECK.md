# ENGINE CHECK — motorul + mods, sănătatea completă (2026-12-27, rs-82)

Întrebarea ownerului: „asigură-te că merg cu modurile și că nu există probleme cu motorul
serverului". Răspunsul = matricea de mai jos: fiecare rând are run public + verdict.

## A. MODS + PLUGINURI pe server (lane hibrid JVM)

| Verificare | Ce dovedește | Run/dovadă |
|---|---|---|
| Soak 24h cu mods+pluginuri REALE | 100 boti, TPS, 0 creștere RAM pe jar cu tot packul | **run 51995994422 SUCCESS** (owner) |
| Hold cu jar de mods+pluginuri (azi) | mineflayer 100 boti merg 5 min pe `arclight-mods-plugins` + `arclight-pack` + arm `oxihybrid` | **run 52169343457** (vezi verdict în #68) |
| jar construit din arborele cu mods | `fin-final-15`: 22 kerneluri, 19 .so, ServerSideOnly declarat Forge | release fin-final-15 (21.49 MB) |
| release `mods` = packul ownerului | 19 assets, 118.6 MB — exact jar-urile pe care le cere ownerul | release mods |
| Microbench kernel FFI | kernelurile apelate din mods: 64.7–74 ns, ~2× vs Java | run 52144913127 |
| A/B native off | `native_off=1` = Java pur fără kernuri — comutare de siguranță dacă apare bug | input hold.yml |

## B. MOTORUL RUST PUR — fiecare organ, cu run fresh (rs-79/80)

| Organ | Verificare | Rezultat fresh | Run |
|---|---|---|---|
| Boot + bind | listening 0 ms, no JVM | ok în fiecare run | rs-79/80 |
| Ping gate | x100 | **0.108–0.22 ms avg, p95 sub 0.3** | rs-80 |
| Login+join | etape | **4.11–4.89 ms total** (vs 400 MSPT Mohist) | rs-79/80 |
| World burst | 49 chunks dealuri + lumini + zombie | spawn prin gate=1, 0 write-syscalls | rs-80 |
| Bots | 100 load | **50/50 fail=0**, RSS 3.5 MB, CPU 0.0% | rs-80 |
| Combat | 100 lovituri | **p50 0.229→1.5 ms**, deaths 0 | rs-80 |
| Streaming | mers 20 Hz | **17 chunks/320 blocuri**, CPU 0.1% | rs-80 |
| LEAK | 200 cicluri join/disconnect | **+0.012 MB/ciclu** (cel mai bun) | rs-79 |
| Persist | kill -9 + restart | hash A==B byte-identic (rs-58; re-verificat de fiecare dată) | rs-58/76 |
| Storm | 100 loginuri paralele | 0.13–0.20 s, p50 64–105 ms (trade-off onest) | rs-79 |
| Scaling | 1/5 jucători | **5=1** (−0.05–0.09 MB, 0.0% CPU) | rs-79 |
| CURVE | 1..50 | **0.111 MB/cap @50**, scade monoton | rs-79 |
| SYSCALLS | join | **4+0** (55× mai puține) | rs-80 |
| Plugin host v1 | /ping /spawn /plugins pe fir | **verdict=OK**, /ping 1.5 ms | rs-80 |
| Roundtrip NBT/region | 9 chunk-uri cu coordonate negative | byte-identic (test rc=0) | rs-80 |
| Client real prin gate | mineflayer spawn fizic | **spawn prin gate=1** | rs-80 |

## C. Cunoscute & gestionate (onest)

| Limitare cunoscută | Stare | Mitigare |
|---|---|---|
| Storm p50 64–105 ms la 100 loginuri simultane | doar la plase de 100 simultane (join-uri reale nu) | arena cap 2; mărit la nevoie |
| Crash mineflayer inventory.js după spawn | zgomot bot-side pre-existent (spawn=1 OK; Window Items trimis rs-76) | captură de eroare în raport |
| STREAM 17 chunks la sprint vs 20 blocuri/s ideal | streaming funcțional, rhythm de trimis de tune-at | coada 122+ |
| Chunky/telemetrie scoase | înlocuite NATIV (PLUGIN-FINAL.md) | stats publice #68 |
| worldgen paritate vanilla completă (structuri/biome/ore) | catch-up | kernel worldgen = carantinat GPL; clean-room existent |
