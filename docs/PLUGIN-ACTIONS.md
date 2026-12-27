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
