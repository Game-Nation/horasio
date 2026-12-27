# SETUL FINAL DE PLUGINURI — decis de agent (owner a delegat, 2026-12-27, rs-81)

Țintă: **experiența serverelor mari** (Hypixel-level ops discipline: hub/RP separate, Discord
integrat, rollback instant, analytics de retenție, economie cu jobs). Tot ce scoatem e
înlocuit nativ (motorul Rust) sau deduplicat; tot ce rămâne pe JVM e gameplay RP + infra.

## DECIZII FINALE pe grupurile dubioase (alese de mine, cu de-ce)

1. **Chat: rămâne ChatManager 3.7.7, SCOT EssentialsXChat.**
   De-ce: plugin de chat dedicat — formate per-grup (LuckPerms), hover/click pe nume,
   PlaceholderAPI full; EssentialsXChat doar formatează minimal. Standartul pe RP-urile mari.
2. **Imagini: rămâne ImageMaps, SCOT ImageFrame.**
   De-ce: ImageMaps desenează pe HĂRȚI (zero entități noi); ImageFrame spawnează item-frame-uri
   = entități în plus = exact clasa de lag pe care o scot cu kernelul entity_cull.
3. **Lumi: RĂMÂN Multiverse-Core + Multiverse-Inventories (pe lane JVM).**
   De-ce: serverele mari au hub / lumi RP / lumi resurse resetabile — asta e norma, nu
   single-world; Inventories ține inventarele separate (RP vs resurse). Motorul pur rămâne
   overworld-ul principal (1 lume), dar JVM lane-ul deserveste setul complet.

## SCOT definitiv (17 jars din JVM, fiecare cu de-ce)

| # | Plugin | Înlocuitor | De-ce e ok |
|---|---|---|---|
| 1 | PixelMOTD | gate-ul Rust | MOTD+ping nativ, 0.108–0.26 ms, fără JVM la poartă |
| 2 | Chunky | streaming nativ | chunks la cerere pe măsură ce jucătorii merg (17/8s, CPU 0.1%) |
| 3 | ClearLag | entity_cull + RSS plat | cull 3.81×, leak +0.012 MB/ciclu, storm 100 curat |
| 4 | ConsoleSpamFix | rate-limit nativ | loguri motor curate din 109 |
| 5 | bStats | stats publice #68 | telemetrie măsurată la fiecare run |
| 6 | PluginMetrics | idem | idem |
| 7 | MCStatsXYZ | idem | idem |
| 8 | pStats | idem | idem |
| 9 | Votifier | NuVotifier 2.7.2 | duplicat veche versiune |
| 10 | CmdSigns | Spigot-CommandSigns | 3 duplicat de semne — ține 1 |
| 11 | CommandSigns | idem | idem |
| 12 | HolographicDisplays | DecentHolograms (+NexEngine) | modern, mai eficient, standard azi |
| 13 | EssentialsXChat | ChatManager | vezi decizia 1 |
| 14 | ImageFrame | ImageMaps | vezi decizia 2 |
| 15 | ImageFrame jar din listă | idem | idem |
| 16 | EssentialsXSpawn | /spawn NATIV (rs-80) | teleport 0x35 de pe motor, y de pe worldgen — dovedit pe fir |
| 17 | (opț) WorldEdit stock | FastAsyncWorldEdit | vezi ADĂUGATE: FAWE e best-of-breed |

## ADĂUGATE — ce folosesc cele mai mari servere și NU erau în lista ta

| Plugin | De-ce (paritate cu serverele mari) |
|---|---|
| **CoreProtect** | #1 rollback/grief-audit: «cine a spart, în=date» + undo instant. Fiecare server mare îl are; GriefDefender previne, CoreProtect repară. |
| **DiscordSRV** | comunitatea mare = Discord: chat bidirecțional, rank-uri sync, announce-uri. Standart absolut azi. |
| **FastAsyncWorldEdit (FAWE)** | WorldEdit cu editări async+chunked — de 10–100× mai rapid pe clădiri mari; compatibil cu WorldEdit existent (scot stock WorldEdit). |
| **Plan** | analytics jucători (retenție, sesiuni, jucători unici) — ceea ce bStats/metrics scose ofereau, dar self-hosted și pentru owner. |
| **Jobs Reborn** | buclă economică pentru comunitate mare (meserii → bani → shop-uri): perechea standard cu EconomyShopGUI pe RP-uri mari. |

Opționale (nu le pun în setul final, doar notez): EliteMobs (boss-uri RP), mcMMO (skill-uri RPG) — spui și le adaug.

## BILANȚ FINAL

- 76 → **~64 jars** (17 scose, 5 adăugate) — JVM mai mic, mai puține hook-uri ProtocolLib,
  fewer paths per tick; tot gameplay-ul RP rămâne.
- Pe motorul Rust pur (fără JVM): gate MOTD/ping, streaming chunks, cull, /spawn, plugin
  host v1 (/ping /tps /mem /version /plugins /help) — parte din cele 17 deja nativ.
- Setul e aliniat cu ops-ul serverelor mari: hub+lumi separate, Discord, rollback, analytics,
  economie+jobs, anticheat (Vulcan), protecție (GriefDefender), moderare (LiteBans).

## LISTĂ EXECUTABILĂ PE JAR-URI (rs-83): docs/PLUGIN-ACTIONS.md — 15 SCOT, 1 INLOCUIT (FAWE), 4 ADAUGATE.
