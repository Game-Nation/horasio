# AUDIT PLUGINURI — ce scoatem din serverul RP performant în Rust (2026-12-27, rs-80)

Lista ownerului = **76 pluginuri**. Verdict pe fiecare: **SCOT** (motorul nostru face asta nativ,
sau duplicate), **ȚIN** (gameplay RP + infrastructură Bukkit — lane-ul JVM hibrid), **DE CONFIRMAT**
(decizia ta). Regula: nimic care ține loc nu rămâne; tot ce e pe calea fierbinte e deja în Rust.

## A. SCOT — înlocuite NATIV de motorul Rust (dovada = run public)

| Plugin | De ce nu mai e nevoie | Dovada noastră |
|---|---|---|
| **PixelMOTD** | MOTD + ping la public = în gate-ul Rust (fără JVM la poartă) | gate servește `{"name":"1.16.5"...}` + **ping 0.108–0.26 ms** (rs-79) |
| **Chunky** | pre-generare chunks = streaming NATIV la cerere, pe măsură ce jucătorii merg | **17 chunks noi / 320 blocuri în 8 s**, CPU 0.1% (rs-79) |
| **ClearLag** | lag clear = entity_cull kernel + RSS plat + leak controlat | cull **3.81×**, LEAK **+0.012 MB/ciclu**, storm 100 loginuri curat (rs-79) |
| **ConsoleSpamFix** | loguri curate = rate-limit nativ în motor (stream log % 20) | rs-60 |
| **bStats** | telemetrie = stats native publice în #68/BENCH-INDEX la fiecare run | fiecare tura are numere măsurate |
| **PluginMetrics** | idem | idem |
| **MCStatsXYZ** | idem | idem |
| **pStats** | idem | idem |
| **Votifier** | DUPLICATE (NuVotifier 2.7.2 e versiunea modernă) | ȚINE doar NuVotifier |
| **CmdSigns** | DUPLICATE x3 semne de comenzi (Spigot-CommandSigns rămâne) | ȚINE o singură variantă |
| **CommandSigns** | idem (a 2-a duplicată) | idem |
| **HolographicDisplays** | DUPLICATE cu DecentHolograms (modern + NexEngine) | ȚINE DecentHolograms |
| **ChatManager** SAU **EssentialsXChat** | DUPLICATE chat (ține una; decid tu care) | una rămâne |
| **ImageFrame** SAU **ImageMaps** | DUPLICATE imagini pe hărți (ține una) | una rămâne |
| **Multiverse-Core** | dacă serverul rămâne SINGLE-WORLD (motorul nostru = 1 lume) | DE CONFIRMAT |
| **Multiverse-Inventories** | idem (inventare per world) | DE CONFIRMAT |

Bilanț A: **8 nativ-înlocuite + 5 duplicate sigure + 3 de confirmat** = până la 16 jars scăzuți din JVM
(mai puține clase, mai puține hook-uri ProtocolLib, mai puțin heap — JVM-ul rămâne doar pentru RP).

## B. ȚIN — gameplay RP + infrastructură (JVM lane hibrid, jar-uri nemodificate)

**Economy/RP gameplay** (inima serverului RP): Blackjack, SlotMachine, Robbery, Taxi, Resources,
PuzzlePayday, CraftingStore, EconomyShopGUI-Premium, Shopkeepers, DeluxeCoinflip, CratesPlus,
DeluxeMenus, HeadDatabase, ItemEdit, zItemStacker, CommandItems, Playtimes, TicketSystem,
ExamsPlus, Handcuffs, BetterRevive, RPGDeath, ServerBooster, FindPlayer, GPS, OreRegenerator,
BanItem, AutoPickup, Drop2Inventory, ajLeaderboards, IronDoors, Infinity-Filter, KlemmsPlugins,
nCore, NBTAPI, ItemEdit.

**Infrastructură/permisiuni/protecție** (rămân pe JVM, integrate cu kernelurile noastre):
LuckPerms, Vault, EssentialsX (+Chat/Spawn), WorldGuard, WorldEdit, GriefDefender, ProtocolLib,
PlaceholderAPI, LiteBans, AuthMe, Vulcan, TAB, Citizens, LibsDisguises, eGlow, SkinsRestorer,
DecentHolograms (+NexEngine), NuVotifier, VotingPlugin, Spigot-CommandSigns, skript-gui, Skript,
MyCommand, PlugManX, spark (debug JVM), Chunky-scot deja.

## C. De ce merge totul pe hibridul nostru (dovezi)

- soak-ul ownerului 24h: SUCCESS (run 51995994422) — moduri + pluginuri reale, 0 creștere RAM
- serverul live: 169.58.65.236 (gate + motor + JVM lane)
- jar `fin-final-15`: 22 kerneluri Rust, 19 .so, mods nemodificate
- kernelurile apelate din pluginuri: FFI 64.7–74 ns (run 52144913127)

## D. /spawn nativ (rs-80) — prima bucată EssentialsSpawn înlocuită pe motorul pur

Comanda `/spawn` (nouă, în motor): teleport absolut la spawn (0x35, y = worldgen adaptiv)
+ mesaj 0x0E. Bench `plugin_chat.py` o verifică pe fir (citește 0x35 după /spawn).

## DECIZII FINALE (owner a delegat — rs-81): vezi docs/PLUGIN-FINAL.md
- Chat: ChatManager (scot EssentialsXChat). Imagini: ImageMaps (scot ImageFrame).
- Lumi: RAMÂN Multiverse-Core+Inventories (hub/RP/resurse = norma serverelor mari).
- ADĂUGATE: CoreProtect, DiscordSRV, FastAsyncWorldEdit (înlocuiește WorldEdit stock),
  Plan, Jobs Reborn. Bilanț: 76 -> ~64 jars.
