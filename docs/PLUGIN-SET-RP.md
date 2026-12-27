# SETUL FINAL — cel mai mare server RP(+Survival combinat) din România (rs-87, 2026-12-27)

51 jars, organizate pe rol. Principal = RP; survivalul = aceeași lume sau lume de resurse (1 decizie).

## 1. RP CORE (inima serverului)
Blackjack · SlotMachine · Robbery · Taxi · TicketSystem · ExamsPlus · Handcuffs · BetterRevive ·
RPGDeath · CratesPlus · DeluxeMenus · DeluxeCoinflip · PuzzlePayday · HeadDatabase ·
EconomyShopGUI-Premium · Shopkeepers · CommandItems · ItemEdit · zItemStacker · Playtimes ·
ajLeaderboards · BanItem · AutoPickup · OreRegenerator · IronDoors ·
ImageMaps · DecentHolograms · ChatManager · nCore · KlemmsPlugins · Spigot-CommandSigns (ȚINE)

## 2. INFRA MARE (paritate Hypixel-level ops)
EssentialsX · LuckPerms · Vault · ProtocolLib · PlaceholderAPI · TAB · SkinsRestorer · eGlow ·
LibsDisguises · Citizens · Skript + skript-gui · MyCommand · WorldGuard · FastAsyncWorldEdit
(înlocuiește WorldEdit) · GriefDefender · **CoreProtect** (NOU) · LiteBans · AuthMe · Vulcan ·
**DiscordSRV** (NOU) · **Plan** (NOU) · **Jobs Reborn** (NOU)

## 3. SURVIVAL COMBINAT
- **Jobs Reborn** = meserii survival → bani → shop-uri RP (bucla între moduri)
- **OreRegenerator** = mineritul nu consumă lumea RP (regenerare minereuri)
- **GriefDefender + CoreProtect** = claim-uri survival + rollback instant
- Lume de resurse resetabilă? **1 decizie**: dacă DA → pui înapoi DOAR Multiverse-Core (nu Inventories);
  dacă NU → rămâi single-world cu OreRegenerator (recomandat: lumea RP rămâne curată, motorul ține 1 lume nativ)

## 4. Opționale survival (zici și le adaug)
mcMMO (skill-uri RPG), EliteMobs (boss-uri)

## 5. Pe motorul Rust (fără JVM) — deja dovedit
Gate MOTD+ping 0.108 ms · streaming chunks la cerere · entity_cull 3.81× · /spawn nativ ·
plugin host v1 (/ping /tps /mem /version /plugins /help) · persist kill -9 A==B · LEAK +0.012 MB/ciclu ·
SYSCALLS 4+0 · 100 boti @ 3.5 MB · hold mods+plugins SUCCESS (52169343457)

## SCOSE (25): PixelMOTD, Chunky, Clearlag, ConsoleSpamFix, bStats, PluginMetrics, MCStatsXYZ,
pStats, Votifier, CmdSigns, CommandSigns, HolographicDisplays, EssentialsXChat, ImageFrame,
EssentialsXSpawn, Multiverse-Core, Multiverse-Inventories, FindPlayer*, Updater, PlugManX, spark,
nuvotifier*, VotingPlugin*, GPS*, IronDoors*, ServerBooster, CraftingStore, Resources, NexEngine,
Infinity-Filter (+WorldEdit stock înlocuit). (* = condiționate, revin dacă le folosești)

## TURA 4 — ZERO DUPLICATE (rs-88): fiecare pereche rămâne cu UN singur plugin

### SCOT acum (4):
| Jar | Duplicat cu | Cine rămâne |
|---|---|---|
| **Drop2Inventory** | EXACT același lucru ca AutoPickup (dropuri direct în inventar) | **AutoPickup** |
| **MyCommand** | Skript face tot ce face MyCommand (comenzi custom) + mai mult | **Skript + skript-gui** (migrați comenzile din config) |
| **GPS** | era deja decis SCOT în tura 2 (rămas din eroare în lista 127) | EssentialsX (coordonate/compas) |
| **IronDoors** | idem tura 2 (flavor minor) | — |

### Perechi care PAR dublate dar NU sunt (roluri distincte, rămân ambele):
| Pereche | Roluri distincte |
|---|---|
| Shopkeepers vs EconomyShopGUI-Premium | prăvălii player-owned cu NPC (RP) vs shop-ul admin global GUI |
| GriefDefender vs WorldGuard | claim-uri jucători (survival) vs regiuni admin (evenimente RP) |
| Blackjack / SlotMachine / DeluxeCoinflip | 3 jocuri diferite = CONȚINUT, nu duplicate (blackjack, sloturi, duel 1v1) |
| BetterRevive vs RPGDeath | mechanică revive (knockdown) vs efecte/loot la moarte |
| Playtimes / Plan / ajLeaderboards | recompense pt timp jucat vs analytics owner vs panouri de top |
| TAB vs ChatManager | tab-list/nametags/scoreboard vs format chat |

### NATIV în Rust (fără JVM — deja pe fir, rs-79/80): gate+MOTD, streaming chunks, entity_cull,
/spawn, plugin host (/ping /tps /mem /version /plugins /help), persist kill -9, LEAK +0.012.
Coada FINAL-FORM: redstone/events/inventar native → după aceea JVM-ul scade și mai mult.

**BILANȚ FINAL: 76 → 48 jars.**

## TURA 5 — IronDoors re-intră + CommandSigns confirmat ținut (rs-90, cerință owner)
| Jar | Verdict | De-ce |
|---|---|---|
| IronDoors-1.8.jar | **RE-INTRĂ (ȚINE)** | ușile de fier se deschid din click (vanilla cere redstone) — event-driven, ZERO cost per-tick, feature RP cerut; CANDIDAT NATIV în coada FINAL-FORM: slice-ul „blocuri interact" (click pe ușă → Block Change cu state deschis) îl înlocuiește când ajungem la blocuri native |
| Spigot-CommandSigns.jar | **ȚINE** | ownerul le folosește — semne cu comenzi = tool RP clasic; rămâne singura variantă (CmdSigns/CommandSigns scoase) |

Bilanț: 47 → 48 jars (IronDoors înapoi).
