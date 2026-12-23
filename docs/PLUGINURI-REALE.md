# Pluginurile reale ale ownerului — inventar, alegere, predare (2026-12-23)

Ownerul a dat lista reală de pe serverul lui (52 de nume, „nu te lua după versiune")
și a cerut: **nu neapărat toate — înlocuite cu altele mai bune și mai light, tu alegi ce scoatem.**

## Alegerea noastră: 48 păstrate, 4 scoase

### SCOASE (4) — cu motivul legat de regulă (viteză, fără să stricăm gameplay-ul)
| scos | de ce | cu ce rămâne |
|---|---|---|
| HolographicDisplays | dublon, mai greu pe pachete | **DecentHolograms-2.8.9** (deja în listă) |
| ChatManager_3.7.7 | dublon de chat | **EssentialsXChat-2.20.1** |
| Clearlag | șterge dropurile jucătorilor = gameplay pierdut; lag-ul de entitati îl rezolvă **kernels Rust** (entity_culling) | kernelii noștri |
| ImageMaps | cel mai greu utilitar: randare continuă de hârtii = pachete + server-thread non-stop | — |

### PĂSTRATE (48) — toate celelalte, inclusiv:
- **nucleu**: EssentialsX-2.20.1 + Spawn + Chat, Vault, ProtocolLib, **LuckPerms-5.4.131 (Java 8 — rezolvă blocajul Java 11)**, AuthMe (offline-mode), LiteBans, Vulcan
- **lume/hărți**: WorldEdit-7.2.16 + WorldGuard-7.0.5, griefdefender (înlocuiește ClaimChunk), Chunky-1.2.164, Multiverse-Core, OreRegenerator
- **economy/shop**: Shopkeepers, EconomyShopGUI, DeluxeMenus, CommandItems, ItemEdit, slotmachine, PuzzlePayday
- **UI/social**: TAB, PixelMOTD, PlaceholderAPI, HeadDatabase, DecentHolograms, eGlow, SkinsRestorer
- **gameplay**: Citizens, Skript (cel mai greu — se urmărește cu spark), Handcuffs, Robbery, BetterRevive, ExamsPlus, TicketSystem, Resources, IronDoors, FindPlayer, PlayTimes, zItemStacker (stacking-ul SCade entități)
- **unealte**: **spark** (profilerul — îl vrem ca să măsurăm pe ceilalți), ConsoleSpamFix, BanItem, NexEngine, item-nbt-api, Spigot-CommandSigns, MyCommand, ChatManager scos, ClaimChunk păstrat ca opțiune, Cuantic-Brand păstrat ca opțiune

### Versiunile ownerului prevalează unde diferă
- EssentialsX **2.20.1** (manifestul măsoară 2.19.7, singurul cu URL+sha1 verificat)
- worldedit **7.2.16** (manifest: 7.2.5→actualizat), Chunky **1.2.164** (actualizat), LuckPerms **5.4.131** (actualizat, Java 8)

## Starea manifestului (`bench/lineup/plugins.json`)
- **51 intrări: 7 fetchabile** (URL+sha1, se descarcă singure în fiecare rulare) **+ 44 fără URL**
  (refuzăm să inventăm surse — scriu „de predat", nu se prefac).
- `fetch_plugins.py --check` funcționează pe toate cele 51 și numește exact ce lipsește.

## Cum predai cele 44 (două căi, alege una)
1. **Drag-and-drop** cu fișierele (numele din manifest) într-un release al repo-ului, tag `pluginuri`
   → le adăugăm cu `url` pe release + `sha1` calculat la prima primire → devin fetchabile în orice rulare.
2. **URL-uri directe** (Hangar / EngineHub / spigotmc / luckperms.net) → le punem în manifest,
   sha1 după prima descărcare; conținut greșit = respins, nu folosit.

## După primire (automatic)
- fiecare hold raportează **`pluginuri plasate: N / încărcate: N`** din logul serverului (nu din intenție);
- A/B **48 vs 7** = costul real al punții complete pe performanță;
- Skript + griefdefender + Vulcan se urmăresc cu spark în idle (sunt cei mai grei păstrați).

## v3 — audit cu căutare pe net (2026-12-23, cerut de owner)

> „asigură-te, caută-le pe net și asigură-te că ai nevoie100% de ele — accept să scoți,
> să înmulțești sau să le înlocuiești cu ceva mai bun, mai nou, mai modern, mai light."

| verdict | plugin | dovada |
|---|---|---|
| **SCOS** | NexEngine | librarie pentru familia NEX (GoldenCrates/ExcellentCrates/MCPets) — **niciun plugin din lista ta n-o cere**; GitHub **arhivat**, succesorul `nightcore` = linie Java17. Re-adus dacă apare un dependent. |
| **PĂSTRAT — complementar** | MyCommand + DeluxeMenus | nu sunt dublicate: documentația DeluxeMenus **recomandă MyCommand** pentru comenzile meniurilor |
| **PĂSTRAT — distincte** | EconomyShopGUI + Shopkeepers | GUI (1.6 MB, light) vs magazine NPC (entități); Shopkeepers are deja cozi de spawn la5 tick-uri |
| **PĂSTRAT — fără variantă modernă pe Java8** | ConsoleSpamFix (original13.7 KB) | „Reborn" cere **Java17 +1.18+** = refuzat; originalul are suport1.16.5 |
| **PĂSTRAT — varianta modernă e Paper-only** | DeluxeMenus original1.14.x | fork-ul „Modern" cere Paper/Adventure = incompatibil cu Mohist; originalul e open-source și actualizat (aug2025) |
| **ÎNLOCUIT** | AuthMe5.6.0-**beta2** → ultimul5.x **stabil** | AuthMe6.0.1 = **Java17+ chiar și pentru1.16–1.19** = refuzat pe Java8; rămâne linia5.x |
| **PĂSTRAT — cu reguli** | Skript2.8.7 | echivalent mai light nu există; reguli: fără `every tick` pe toți jucătorii, munca grea `async`, profilat cu **spark** |
| **URMĂRIȚI CU SPARK** | Skript, griefdefender, Vulcan, Citizens, Shopkeepers, TAB, LiteBans | cei mai grei păstrați — se măsoară, nu se presupune |

Rezultat: **47 rămân** (48 − NexEngine), **5 scoase în total** (4 de la alegere + NexEngine după cercetare).

## v4 — ConsoleSpamFix: scos (întrebarea ownerului) + scara Java confirmată

**„ConsoleSpamFix chiar ai nevoie, chiar ajută?" — NU, și iată dovada:**
1. **Castigul e doar igiena de log**, nu performanță — iar filtrarea însăși face match pe fiecare linie scrisă (cost, nu pavăză).
2. **Pericol de măsurare**: configurațiile lui ascund linii precum `Can't keep up! Is the server overloaded?` — exact ce citesc grep-urile noastre. Un plugin care **poate ascunde lag-ul** n-are ce căuta într-un benchmark a cărui regulă e „absența avertismentelor nu dovedește lipsa lagului".
3. Creșterea logului o rezolvă rotația de loguri.

**Scara Java (ownerul are dreptate100%):** hibrizii1.16.5 **nu merg pe toate Java-urile**.
- bench-ul nostru = **Java11** (dovadă în stivele jstack: `java.base@11.0.33.1`),
- serverul real al ownerului = **Java8**,
- plafonul pentru Forge/Mohist1.16.5 = **Java11**, **Java17 = imposibil**.
De aia au fost refuzate: AuthMe6 (Java17+), ConsoleSpamFix Reborn (Java17+1.18+), DeluxeMenus Modern (Java17/Paper).
**LuckPerms5.4.131** a fost alegerea corectă a ownerului: merge și pe8, și pe11.

**Total:46 rămân din lista ownerului** (5+1 scoase: HolographicDisplays, ChatManager, Clearlag, ImageMaps, NexEngine, ConsoleSpamFix).

## v5 — capacitățile întrebate de owner: nu au dispărut

| ownerul vrea... | răspunsul |
|---|---|
| **chat ținut în fraue, fără lag** | **EssentialsXChat-2.20.1 rămâne**: formatare, culori, mute, raza chat-ului; **TAB** pentru tablist, **LiteBans** pentru mute/ban. Chat-ul nu produce lag (pachete mici) — spam-ul îl ține mute-ul din EssentialsX + LiteBans. ChatManager era dublon exact pe formatare. |
| **holograme** | **DecentHolograms-2.8.9 rămâne** — e chiar capacitatea de holograme, varianta modernă și mai light (pachete, activ 2025+). HolographicDisplays era dublonul mai greu. |
| **poze în joc** | **ImageMaps RE-ADUS** — decizia inversată la obiectia ownerului: funcționalitatea > presupunerea de performanță. Imagini statice = randare o dată (cost mic); animate = urmărite cu spark. Rețeala noastră e deja −47% (zlib-rs + frame-cache), deci și pachetele de hartă costă mai puțin. |

**Total:47 din lista ownerului** (5 scoase: HolographicDisplays, ChatManager, Clearlag, NexEngine, ConsoleSpamFix).

## v6 — înlocuirile cerute de owner („altele care simți că sunt mai bune")

| # | era | devine | de ce |
|---|---|---|---|
| 1 | SkinsRestorer (versiune necunoscută, doar de predat) | **SkinsRestorer15.12.7 de pe GitHub** | **Java8+**, Bukkit **MC1.8→26.1 (1.16.5 ok)**, mai nou, și **acum e al8-lea jar fetchabil** — release asset-ul e imobil, sha1 se scrie la prima descărcare |
| 2 | DeluxeMenus1.14.0 | **1.14.1** (aug2025) | mai nou, open-source, suportă1.16.5+ |
| 3 | Chunky1.2.164 | **1.2.217** | mai nou, aceeași linie, pregen mai rapid |
| 4 | AuthMe5.6.0-**beta2** | **ultimul5.x stabil** | beta gratuit când există stabil pe Java8 |

**Rămân fără înlocuire** (nu există variantă mai bună compatibilă Java8 + hibrid +1.16.5):
EssentialsX2.20.1, Vault, ProtocolLib4.8.0 (ultimul cu1.16.5), **LuckPerms5.4.131** (cea mai nouă linie Java8),
WorldEdit7.2.16, WorldGuard7.0.5, **TAB v4** (v5 = MC mai nou), spark, LiteBans, Vulcan, griefdefender,
Citizens, **Skript** (fără echivalent light funcțional), Shopkeepers, EconomyShopGUI, zItemStacker,
PixelMOTD, HeadDatabase, PlaceholderAPI, item-nbt-api.

**Candidate la înlocuire DOAR dacă ownerul confirmă că nu le folosește**: FindPlayer + PlayTimes
(baza există în EssentialsX: `/seen`, `/playtime`, `/who`, `/near`) — deocamdată **păstrate**:
capacitatea > presupunerea. **Resources vs OreRegenerator**: nu s-a dovedit dublul — amândouă rămân.

**Stare:51 intrări,8 fetchabile,43 de predat;47 ale ownerului.**

## v7 — ce rămâne + ce lipsește pentru un server de RP cu oraș

### Ce rămâne (47 ale ownerului, pe roluri)
- **Economie/magazine**: Vault, EssentialsX(+Spawn+Chat), Shopkeepers, EconomyShopGUI, DeluxeMenus, CommandItems, ItemEdit, slotmachine, PuzzlePayday, zItemStacker
- **Moderare/secu­ritate**: AuthMe, LiteBans, Vulcan, BanItem, LuckPerms
- **Lume**: WorldEdit, WorldGuard, griefdefender, Multiverse-Core, Chunky, OreRegenerator, Resources
- **UI/social**: TAB, PixelMOTD, PlaceholderAPI, HeadDatabase, DecentHolograms, eGlow, SkinsRestorer, ImageMaps, PlayTimes, FindPlayer
- **Gameplay**: Skript, Citizens, Handcuffs, Robbery, BetterRevive, ExamsPlus, TicketSystem, IronDoors, Spigot-CommandSigns, MyCommand
- **Unealte**: ProtocolLib, spark, item-nbt-api + **NexEngine/ConsoleSpamFix/ChatManager/Clearlag/HolographicDisplays = scoase**

### Pentru RP cu oraș — golurile, în ordinea valorii
| ce lipsește | de ce e necesar | verdict |
|---|---|---|
| **Towny** | mecanica de ORAȘ: primar, rezidenți, taxe, ploturi, națiuni — griefdefender dă doar claims | **NECESAR — adăugat în manifest; ÎNLOCUIEȘTE griefdefender** (nu amândouă) |
| **Jobs Reborn** | salarii/roluri (miner, farmer, polițist) = motorul economiei de RP | **NECESAR — adăugat** |
| Residence | închiriat case în oraș | opțional (WorldGuard/griefder acoperă protecția) |
| Quests | misiuni cu NPC-ii din Citizens | opțional, mai greu — mai târziu |
| PlotSquared | cartiere în grid | opțional — Towny are ploturi |
| chat local | **deja**: EssentialsXChat = rază local/global | acoperit |

**Manifest:53 intrări** (47 owner +4 opțiuni vechi + Towny + Jobs),8 fetchabile.
