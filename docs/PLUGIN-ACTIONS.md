# ACȚIUNI PE JAR-URI — șterge / înlocuiește / ține (listă executabilă, rs-83, 2026-12-27)

Lista ta exactă de jars → acțiuni concrete. SCOT = ștergi fișierul; INLOCUIESTE = scoți vechiul,
pui cel nou; TINE = rămâne. Verdictul complet (cu de-ce): [PLUGIN-FINAL.md](PLUGIN-FINAL.md),
auditul: [PLUGIN-AUDIT.md](PLUGIN-AUDIT.md), sănătatea motor+mods: [ENGINE-CHECK.md](ENGINE-CHECK.md).

## SCOT — 15 jars din lista ta (motorul face nativ sau duplicat)

| Jar exact din lista ta | De ce scoți | Ce îl înlocuiește |
|---|---|---|
| PixelMOTD-9.4.1-SNAPSHOT.jar | MOTD+ping = în gate-ul Rust | gate: 0.108–0.26 ms, fără JVM la poartă (rs-79/80) |
| Chunky-1.2.164.jar | streaming chunks la cerere = nativ | 17 chunks/320 blocuri în 8 s, CPU 0.1% (rs-79) |
| Clearlag.jar | entity_cull kernel + RSS plat | cull 3.81×, leak +0.012 MB/ciclu (rs-79) |
| ConsoleSpamFix-1.10.0.jar | loguri rate-limited în motor | rs-60 |
| bStats | telemetrie = stats publice #68 | fiecare run publicat |
| PluginMetrics | idem | idem |
| MCStatsXYZ | idem | idem |
| pStats | idem | idem |
| Votifier | duplicat vechi | **TINE nuvotifier-2.7.2.jar** |
| CmdSigns | duplicat semne | **TINE Spigot-CommandSigns.jar** |
| CommandSigns | duplicat semne | idem |
| HolographicDisplays.jar | duplicat holograme | **TINE DecentHolograms-2.8.9.jar + NexEngine.jar** |
| EssentialsXChat-2.20.1.jar | duplicat chat | **TINE ChatManager_3.7.7.jar** (formate per-grup PAPI) |
| ImageFrame | duplicat imagini | **TINE ImageMaps.jar** (hărți = zero entități) |
| EssentialsXSpawn-2.20.1.jar | /spawn nativ pe motor (rs-80) + Multiverse-Core rămâne pe hybrid | /spawn: 0x35 PRIMIT pe fir (rs-80) |

## INLOCUIESTE — 1 jar

| Scoți | Pui | De-ce |
|---|---|---|
| worldedit-bukkit-7.2.16.jar | **FastAsyncWorldEdit** (build 1.16.5) | async+chunked, 10–100× mai rapid pe clădiri mari; WorldGuard/GriefDefender compatibile |

## ADAUGI — 4 jars noi (standartul serverelor mari, lipseau)

| Jar nou | De-ce |
|---|---|
| CoreProtect | rollback/grief-audit #1 (GriefDefender previne, CoreProtect repară) |
| DiscordSRV | Discord: chat bidirecțional + rank sync (comunitatea mare trăiește acolo) |
| Plan | analytics retenție self-hosted pentru owner |
| Jobs Reborn | bucla economică meserii→bani→shop-uri (perechea EconomyShopGUI-Premium) |

## TINE — restul (gameplay RP + infra, pe lane JVM hibrid, jar-uri nemodificate)

EssentialsX, LuckPerms-Bukkit, Vault, ProtocolLib, PlaceholderAPI, TAB, Vulcan, LiteBans,
AuthMe, Citizens, LibsDisguises, eGlow, SkinsRestorer, Skript + skript-gui, MyCommand,
WorldGuard, griefdefender, Multiverse-Core + Multiverse-Inventories, DecentHolograms +
NexEngine, EconomyShopGUI-Premium, Shopkeepers, CraftingStore, CratesPlus, DeluxeMenus,
DeluxeCoinflip, HeadDatabase, ItemEdit, zItemStacker, CommandItems, Playtimes, TicketSystem,
ExamsPlus, Handcuffs, BetterRevive, RPGDeath, Robbery, Blackjack, slotmachine, Resources,
PuzzlePayday, ajLeaderboards, FindPlayer, GPS, Taxi, ServerBooster, OreRegenerator, BanItem,
AutoPickup, Drop2Inventory, ItemEdit, item-nbt-api, nuvotifier + VotingPlugin, ChatManager,
ImageMaps, Spigot-CommandSigns, skript-gui, PlugManX, spark, IronDoors, Infinity-Filter,
KlemmsPlugins, nCore, ConsoleSpamFix-scot, Updater.

## BILANȚ: 76 → 64 jars (−15 scose, −1 înlocuit, +4 adăugate), minus dublurile de nume din listă.

## TURA 2 — tăieri profunde la cererea ownerului (rs-84, căutări făcute)

| Jar | Verdict | Dovada/dl-ce |
|---|---|---|
| Infinity-Filter | **SCOT** | NU e chat filter — e **reverse-proxy anti-DDoS PLĂTIT (10€/lună)** care rulează ca serviciu extern; fără abonament jar-ul nu face nimic. Gate-ul nostru Rust face deja proxy+compresie la poartă |
| Multiverse-Core + Inventories | **SCOT ×2** | server single-world; spawn = EssentialsXSpawn (**RE-INTRĂ**, mic) + /spawn nativ rs-80 |
| FindPlayer | **SCOT** | EssentialsX are /list /tpa |
| Updater | **SCOT** | doar update-checker |
| PlugManX | **SCOT** | tool de dev; restart-ul e suficient |
| spark | **SCOT** | doar debugging (re-adăugi când profilizezi) |
| nuvotifier + VotingPlugin | **SCOT (condiționat)** | doar dacă ai site-uri de voting configurate; când le setezi, le pui înapoi |
| GPS | **SCOT (condiționat)** | dacă nu-l folosești în RP; EssentialsX compass acoperă parțial |
| IronDoors | **SCOT** | flavor minor |
| **NexEngine** | **ȚINE!** | CONFIRMAT: e LIBRARIA de care Depinde DecentHolograms (fără ea hologramele mor) — scot doar dacă renunți și la DecentHolograms |
| **Resources** | **ȚINE (condiționat)** | căutare = plugin nedicumentat public; pare din suite-ul custom RP (Robbery/Taxi/nCore/Klemms) — nu-l ating fail-closed ca să nu rup suite-ul; confirmi dacă e folosit |
| ServerBooster / CraftingStore / PuzzlePayday | **condiționat** | Booster: doar la evenimente; CraftingStore: doar când magazinul web e live; PuzzlePayday: doar dacă dai salarii |

**Bilanț tura 2: 64 → 55 jars** (−10, +1 EssentialsXSpawn), min 51 dacă confirmi că nici condiționatele nu-s folosite.

## HOLOGRAME MODERNE = DA (rs-85, confirmat): DecentHolograms 2.8.9 + NexEngine rămân în set
- Compat 1.16.5 confirmat (lista oficială de versiuni include 1.16.5; range 1.8–26.2).
- Stilul modern: text RGB + rainbow, animații per-linie (inclusiv custom), linii item/head/entitate,
  PlaceholderAPI per-viewer, totul server-side prin pachete fake — ZERO entități reale = zero tick-load.
- Exact de-aceea am ținut DecentHolograms și am scos HolographicDisplays; NexEngine = dependința lui.

## TURA 3 — decizia ownerului (rs-86): SCOT ServerBooster, CraftingStore, Resources, NexEngine
| Jar | Verdict | De-ce |
|---|---|---|
| ServerBooster | **SCOT** | boost = motorul Rust nativ (batching 4+0 syscalls, streaming la cerere, cull, RSS 3.5 MB) |
| CraftingStore | **SCOT** | magazinul web nu e live; EconomyShopGUI-Premium ține shop-ul in-game |
| Resources | **SCOT** | owner nedeclară folosirea; nedicumentat public |
| NexEngine | **SCOT** | CONFIRMAT wiki: DecentHolograms are ZERO dependințe obligatorii (PAPI/HeadDatabase opționale); NexEngine era pentru ExcellentCrates — pe care NU-l avem (avem CratesPlus) |
| DecentHolograms | **ȚINE** | exact ce vrea ownerul: hologramele moderne (RGB, animații, PAPI per-viewer, 1.16.5 OK) |

**Bilanț final: 76 → 51 jars.** Setul = gameplay RP (economy/shops/crates/jobs-cronici/moderare)
+ infra mare (LuckPerms/Vault/WorldGuard/GriefDefender/Vulcan/LiteBans/AuthMe/Citizens)
+ DecentHolograms standalone. Tot ce era pe calea fierbinte sau inutil = scos.
