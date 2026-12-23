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
