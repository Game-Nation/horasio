# LICENȚE — AUDIT FRESH prin GitHub API (2026-12-27, rs-71)

Decizie owner (D-015, 2026-12-27): „avem voie de la majoritate să luam cod; zonele parțiale
ne-deținute de nimeni (specuri/formate/algoritmi vanilla) sunt libere; decompilezi orice; dacă
zice lumea ceva, înlocuim mai târziu." Notă onestă aplicată: codul GPL/AGPL rămâne IDEI-ONLY
(copyleft-ul nu se „înlocuiește mai târziu" legal — luăm doar idei); tot ce e MIT/Apache/MPL
= cod luat cu credit, agresiv.

| Repo | API spdx (azi) | Verdict | Schimbare vs census vechi |
|---|---|---|---|
| MCHPR/MCHPRS | **MIT** | **COD LIBER** (redstone/plot/net batch) | era „GPL-class" — CORECTAT |
| Pumpkin-MC/Pumpkin | **GPL-3.0** | IDEI-ONLY (structure/chunk/light = idei) | era „MIT copyable" — CORECTAT COBORÂT |
| andrewgazelka/hyperion | **Apache-2.0** | COD LIBER (scheduler/profiled) | era „check" — DEBLOCAT |
| PointOfPressure/gritmc | **MIT** | COD LIBER | era „check" — DEBLOCAT |
| Spinel-MC/Spinel | **Apache-2.0** | COD LIBER | era „check" — DEBLOCAT |
| Vulae/pkmc | **MIT** | COD LIBER | era „check" — DEBLOCAT |
| Cactus-minecraft-server/CactusMC | **MPL-2.0** | COD per-fișier (cu notice) | era „check" — DEBLOCAT parțial |
| tinuxongit/calcite | **AGPL-3.0** | IDEI-ONLY (claims: −56% CPU, −71% RAM) | confirmat AGPL |
| Steel-Foundation/SteelMC | **AGPL-3.0** | IDEI-ONLY | confirmat (era „check") |
| temper-mc/temper | GPL-3.0 | IDEI-ONLY | confirmat |
| Shadowner/infrarust | AGPL-3.0 | IDEI-ONLY | confirmat |
| Rinny-Inc/Coral | NOASSERTION | IDEI-ONLY (până la verificare manuală) | — |
| Kek5chen/kittymc | **404 (repo lipsă)** | IDEI-ONLY | repo dispărut |
| rust-horizon/horizon | **404** | repo VECHI dispărut → **mutat: horizon-rust/horizon (MIT!)** | vezi competitors |
| MCHPR list dayssincelastrustmcserver | GPL-3.0 | lista = read-only | — |
| valence-rs/valence | MIT | COD LIBER | confirmat |
| sweattypalms/ferrumc | MIT | COD LIBER | confirmat |
| Quozul/PicoLimbo | MIT | COD LIBER | confirmat |
| Rusty-Quartz/Quartz | MIT | COD LIBER | confirmat |
| beichenmc/beichenmc | MIT | COD LIBER | confirmat |
| hthoene/soulshale | Apache-2.0 | COD LIBER | confirmat |
| feather-rs/feather | Apache-2.0 | COD LIBER (proiect mort — idei vii) | confirmat |
| PistonDevelopers/hematite_server | MIT | COD LIBER (vechi) | confirmat |
| ForgeRust | ARR (decompilat jadx) | IDEI-ONLY | neschimbat |

Bilanț: **16/23 repos cu SPDX permisiv (MIT/Apache/MPL) = cod luabil cu credit** — „majoritatea"
confirmată cu API. Specuri/formate vanilla (protocol 754, NBT, Anvil, heightmaps, biome array) =
ne-deținute de nimeni (Mojang spec public) — hand-rolled de noi deja.

## Concurenți noi (2026-10..12) — „mai multă înfricare"

1. **Horizon** (MIT, https://github.com/horizon-rust/horizon, playhorizon.dev) — rewrite MC 26.3:
   parity claims „100%" (2352 chunks identice), client 2× FPS vs Java @RD12, RAM 1.6 vs 3.3 GB,
   server dedicat fără Java, resurse construite din instalația proprie (clean-room). NU acoperă
   1.16.5+Forge+Bukkit. Harvest candidat (MIT): tehnici worldgen parity, upgrade saves vanilla.
2. **Calcite** (AGPL, tinux) — vanilla server beta, claims −56% CPU / −71% RAM; IDEI-ONLY.
3. **ForgeRust** (ARR) — decompilat deja (docs/study/FORGERUST-decompiled-*), idei Harvest.
