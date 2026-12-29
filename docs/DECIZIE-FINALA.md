# DECIZIA FINALĂ — „maximul de Rust din toate Rust-urile" (rs-104, 2026-12-27)

## 1. Toate proiectele Rust×MC din lume — census COMPLET (28+1, auditate rs-70/71)
MCHPRS · Valence · FerrumC · Horizon · Pumpkin · Hyperion · Spinel · pkmc · CactusMC ·
PicoLimbo · Ferrite · RustForgeX/R-700 · stevenarella · hematite · Quartz · fast-anything ·
gritmc · SoulShale · Feather · BeichenMC · Bamboo · Coral · Temper · Calcite · Infrarust ·
SteelMC · kittymc · rust-horizon · **ForgeRust (decompilat — ARR, idei-only)**.
**NIMICUL din acestea nu acoperă 1.16.5 + Forge mods + Bukkit plugins** — census-ul e public
(#68 8128402936 + LICENSE-AUDIT + LEVEL-RUST). E complet și rămâne monitorizat (Horizon/Calcite
au apărutrecent; le regăsim la fiecare tură cu web_search).

## 2. „Maximul de Rust" = cele 3 straturi, toate pe nuclee proprii
| Strat | Ce e Rust | Dovada |
|---|---|---|
| **Poarta** | gate 100% Rust (MOTD+ping+proxy) | ping 0.108–0.26 ms |
| **Sub Mohist** | oxihybrid-core: 22 kerneluri + 19 .so (zlib/cull/chunk/batching/persist) | FFI 64–74 ns, hold 100 boti mods SUCCESS |
| **Motorul pur** | oximc: protocol+world+persist+plugin host proprii | rs-79..82 verzi, LEAK +0.012, persist A==B |
Luate de la celelalte proiecte: batching (Valence), arena/persist (FerrumC), disciplines
streaming (Horizon), ideile MCHPRS — toate cu credit în docs/OPTIMIZARI.md; GPL (Pumpkin/MCHPRS
kernel) = doar idei, NICIODATĂ cod (licențe audit).

## 3. HIBRIDUL CÂȘTIGĂTOR (D-012): Mohist + Rust — nu CatServer, nu Arclight, nu Magma
- **Mohist 1.16.5** (server.jar, com.mohistmc, Forge 36.2.42) = shell cu Forge+Bukkit.
- CatServer = arhivat (jar vechi Dec 12); Arclight/Magma = testate în bench, pierzători.
- Rețeta v7 (100/100 hold): guava31 primul în -cp + Xbootclasspath/a.
- **ȘI ESTE CHIAR ACUM pe VPS**: banner com.mohistmc confirmat pe live.

## 4. REGULA OWNERULUI (PERMANENTĂ): serverul de pe VPS NU rămâne vechi niciodată
Dacă pe VPS e CatServer/Mohist vechi/gol → **SE ȘTERGE TOT FOLDERUL live-server** și se
montează **build-ul NOU direct**: Mohist curent + oxihybrid fin-final-15 + mods (release `mods`)
+ pluginurile finale (49, checklist rs-131) + gate Rust + run-live.sh. Deploy = workflow
`live-deploy.yml` pe runnerul hostului (executat deja rs-96..102) — cu backup tar înainte
și rollback dacă boot-ul nu vine. Această regulă e acquis (nu se mai întreabă).

## 5. Starea de acum (fapte, nu opinii)
- live 25574: DESCHIS (public) · java = Mohist + oxihybrid agent · props 0.0.0.0 (public direct)
- gate Rust: la următorul APPLY (rs-103 yml valid; bins din artefact 18003882022 + release)
- pluginurile de pe VPS sunt încă vechi-pack (Towny/Cuantic/…) → SYNC cu cele 49 la APPLY următor

## UPDATE 2026-12-29 — clarificarea de BAZĂ (întrebarea ownerului)

- **Codul nostru nu se trage din Mohist**: 29 kerneluri Rust + jarul oxihybrid-core + poartă +
  limbo = scrise de noi / adaptate din surse permisive (PROVEN-SCARA). Din afară vine DOAR
  baza hibridă care încarcă mods+plugins.
- **BAZA ACTUALĂ = Arclight 1.16.5 (1.0.25)**: bench-ul (hold) și kit-ul de deploy rulează
  Arclight de la loop-urile cu pachetul ownerului (boot 68s/100 boti, probes verzi).
- **Mohist = live-ul legacy** (D-012 din 27 dec) — merge, dar e EOL oficial (vândut ian 2025),
  deci pe termen lung migrarea pe Arclight + bundle-ul nostru e drumul recomandat.
- **De ce alegerea e sigură**: kernelurile nu știu de bază — baza e schimbabilă fără rescriere.
