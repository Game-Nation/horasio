# CATALOG DE MASURATORI — fiecare metrica are valoare, rigla si sursa

Regula (furata din RustForgeX, Apache-2.0, unde testul de fundatie aprinde
build-ul cand o masuratoare ramane fara document): `tools/ci/catalog-gate.py`
citeaza acest fisier si **rosieste build-ul** daca un kernel din
`native/kernels/` nu are rand aici. Un rand cu `NEAMASURAT` trece, dar iese in
raport ca datorie. Asa nu mai pot publica un numar fara sa spun cum l-am luat.

| kernel | metrica | valoare | rigla | sursa |
|---|---|---|---|---|
| cramming | timp pe operatie | 14 ms → 0,03 ms (466x) | A/B pe box, acelasi val | Rulare #649-#674 |
| entity_cull | cutii eliminate / timp | 3,81x | acelasi fisier de intrare, 2 cai | harness + bench |
| net_stage | timp / memorie staging | −47% timp, −72% memorie | A/B pe acelasi flux de pachete | harness + bench |
| item_stack | grila vs cautare liniara | 44,0x (4.358 μs/tick vs 191.665 μs) | 10.000 obiecte/tick, Mod_Cap, 3 iteratii | tag harness-rust-26 `3a2dfde` |
| item_stack | testele de corectitudine | 7 parity cu oracle, 6 unit | aceasi rigla pe fiecare tag | harness-rust-26 |
| gc_arena | alocari pe calea steady | 0 / 200.000 tick | allocator care numara (GlobalAlloc) | harness-rust-20 `283b5ca` |
| gc_arena | throughput | 142.835.105 tick/s | aceeasi rulare | harness-rust-20 |
| gc_arena | octeti scutati de heap | 13.824.000 / ora la 20 tps | formula din kernel | harness-rust-20 |
| light_pool | propagare per sectiune | 56,5 μs / 4096 celule | 4000 apele, acelasi byte[] | tag harness-rust-33 `7bf9247` |
| light_pool | alocari per apel nativ | 0,03 | allocator care numara | harness-rust-33 |
| light_pool | alocari per lot (64 sectiuni) | 0,38 | 500 loturi incalzite | harness-rust-32 `ed6756b` |
| light_pool | scalare threaduri | 2,05x | 64 sectiuni, runner cu 2 nuclee | harness-rust-33 |
| light_pool | testele de corectitudine | 9 parity cu oracle, 6 unit | BuildForge cu -D warnings pe lib | harness-rust-33 |
| server-GC | timp GC la boot | 20.870 ms → 5.619 ms (−73%) | A/B heap 2G vs 12G, acelasi build | Rulare 166 / 167, #68 |
| server-GC | pauza maxima | 2266 ms → 1246 ms | acelasi gc.log | Rulare 166 / 167 |
| server-GC | numar pauze la boot | 62 → 20 | acelasi gc.log | Rulare 166 / 167 |
| server | memorie / functionare | RSS 5.044 MB, 20 moduri + 14 pluginuri, boot 78 s, lag total 0, functional 100/100 ×6 | box real 12 nuclee / 48 GB, Java 11.0.33.1 | Rulare 167 + live.log |
| light | NEAMASURAT | — | — | — |
| long_map | NEAMASURAT | — | — | — |
| tracker_delta | NEAMASURAT | — | — | — |
| spatial_hash | NEAMASURAT | — | — | — |
| packet_admit | NEAMASURAT | — | — | — |
| packet_zlib | NEAMASURAT | — | — | — |
| afk_idle | NEAMASURAT | — | — | — |
| tick_budget | NEAMASURAT | — | — | — |
| tick_loop | NEAMASURAT | — | — | — |
| clumps_xp | NEAMASURAT | — | — | — |
| stove_cook | NEAMASURAT | — | — | — |
| host | NEAMASURAT | — | — | — |
| worldgen_noise | NEAMASURAT | — | — | — |
