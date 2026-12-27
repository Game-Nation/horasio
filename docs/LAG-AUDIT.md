# LAG-AUDIT — de ce niciun plugin rămas NU face lag (rs-89, 2026-12-27)

Ownerul are dreptate: multe pluginuri SUNT de performanță/moderare (AutoPickup = itemele de
pe jos consumă entități + furtul). Regula finală: **fiecare clasă de lag are două apărări —
pluginul potrivit + protecția motorului Rust**. Audit pe clasă:

| Clasă de lag | Pluginul care o ține | Protecția motorului (dovadă) |
|---|---|---|
| Iteme pe jos (entități + furt) | **AutoPickup** (ȚINE — plugin de perf/moderare legitim) | entity_cull kernel **3.81×**; culese direct în inventar = zero entități rămase |
| Chat (format + spam) | **ChatManager** (async chat modern) + LiteBans/Vulcan moderare | chatul NU e pe tick-loop (dispatch pe firul sesiunii, rs-80); loguri rate-limited (rs-60) |
| Holograme | DecentHolograms | **fake packets = zero entități** (confirmat wiki) — zero tick-load |
| Tab/nametag refresh | TAB | interval configurabil 1s; pachete mici |
| Anticheat | Vulcan | checks async (proiectat async); motorul: 20 TPS stabil sub 100 boti |
| Clipe/bani DB | LiteBans, AuthMe, Playtimes, Jobs | interogări async + save-uri periodice (config); motorul: persist A==B kill -9 |
| GUI-uri (crates/menus/shops) | CratesPlus, DeluxeMenus, EconomyShopGUI | event-driven — zero cost per-tick când nimeni nu le deschide |
| Clădiri mari (WorldEdit) | **FAWE** | editări async+chunked (de-aceea am înlocuit stock) |
| Chunk-uri/exploare | (Chunky scos) | streaming nativ la cerere, CPU 0.1% (rs-79) |
| Mob-i/entități | (ClearLag scos) | entity_cull nativ 3.81× + RSS plat 3.5 MB @ 100 boti |
| Join-uri simultane | (ClearLag scos) | storm buffer arena: 100 loginuri 0.13–0.20 s, p50 64–105 ms |
| Leak/RAM | (scose) | LEAK **+0.012 MB/ciclu** la 200 cicluri (cel mai bun) |

**Concluzie**: setul de 47 jars = gameplay RP + moderare + performanță; nimic per-tick-heavy;
clasele de lag rămân acoperite DE PLUGINS (unde e treabă lor) ȘI DE MOTOR (unde e a noastră).
Dacă un plugin se dovedește lagos pe viu (Plan/Job cu intervale prea scurte), îl tunăm din config
sau îl mutăm nativ — asta e coada FINAL-FORM.
