# Pluginurile reale — cele7 care lipsesc din măsurătoare

Owner-ul a întrebat (2026-12-23) dacă pluginurile din pachet sunt doar de test.
Răspunsul, din `bench/lineup/plugins.json` (sursa de adevăr):

## Cele7 care SE MĂSOARĂ deja în fiecare rulare (au URL + sha1)
| jar | sursă |
|---|---|
| EssentialsX-2.19.7.jar | GitHub release oficial |
| EssentialsXAntiBuild-2.19.7.jar | idem |
| EssentialsXChat-2.19.7.jar | idem |
| EssentialsXProtect-2.19.7.jar | idem |
| EssentialsXSpawn-2.19.7.jar | idem |
| Vault.jar (1.7.3) | idem |
| ProtocolLib.jar (4.8.0 — ultima cu suport 1.16.5) | idem |

## Cele7 care LIPSESC (`url` gol = refuzăm să le inventăm)
| jar | de ce nu-l are proiectul |
|---|---|
| LuckPerms-Bukkit-5.5.71.jar | Hangar, fără URL stabil; **5.5 cere Java 11, serverul bench are Java 8** (a fost mutat în plugins-off pe rularea reală) |
| SkinsRestorer.jar | GitHub-ul are MOD-ul (Fabric/NeoForge); pluginul Bukkit e de pe Hangar — **dar release-urile noi15.x au `SkinsRestorer.jar`** |
| Chunky-1.2.217.jar | Hangar (pop4959/Chunky nu are releases) |
| worldedit-bukkit-7.2.5-dist.jar | EngineHub nu publică pe GitHub |
| worldguard-bukkit-7.0.5-dist.jar | idem |
| claimchunk-0.0.22.jar | ckenx/ClaimChunk fără release asset (repo-ul s-a mutat) |
| Cuantic-Brand-1.7.7.jar | **pluginul ownerului** — doar el îl are |

## Cum le primim (o singură cale, două variante)
1. **Drag-and-drop într-un GitHub release** al acestui repo (ex. tag `pluginuri`),
   cele7 fișiere exact cu numele din tabel → `fetch_plugins.py` le ia de acolo,
   verifică sha1 și le pune în `plugins/`. sha1-ul îl scriem după prima primire.
2. **URL-uri directe** (Hangar / EngineHub / luckperms.net) — runnerul are internet
   nelimitat; le punem în `plugins.json`, sha1-ul tot după prima descărcare.

## Ce urmează după primire
- `plugins.json`: cele7 primesc `url` + `sha1` → `fetch_plugins.py` complet;
- fiecare hold raportează `pluginuri plasate:14 / încărcate:14` (numărate din logul serverului);
- LuckPerms: versiunea Java 8 (5.4.x) SAU bench-ul trece pe Java 11 — decizie de stack,
  se ia după ce știm ce rulează producția ownerului;
- A/B: rulare cu14 vs7, ca să vedem costul real al punții pe pluginuri.
