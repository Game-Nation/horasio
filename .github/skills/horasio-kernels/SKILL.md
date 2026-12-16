---
name: horasio-kernels
description: Regulile de lucru pentru cele 14 kerneluri Rust din native/. Folosește-l când atingi native/, când un run CI pică, când adaugi un kernel sau când cineva propune o „optimizare" fără măsurătoare.
---

# horasio-kernels

## Când se aplică

- Orice modificare în `native/` (14 membri: afk_idle, clumps_xp, cramming, entity_cull,
  host, long_map, net_stage, packet_admit, packet_zlib, spatial_hash, stove_cook,
  tick_budget, tick_loop, worldgen_noise).
- Un run `kernel tests` roșu.
- Cineva propune o optimizare „de 7000×" fără benchmark.

## Reguli care nu se încalcă

1. **Nu optimiza ce nu ai măsurat.** Un `grep` care întoarce 0 rezultate înseamnă că
   optimizarea nu are obiect. S-a întâmplat de două ori: `entry()` și `swap_remove`.
2. **Un pas verde nu dovedește că a rulat.** Fiecare pas nou scrie un contor în
   adnotări (`ran=yes warnings=N errors=N`). Trei bug-uri de la `cramming` au trecut
   verzi pentru că testele nu rulau deloc.
3. **Nu schimba un test ca să treacă.** Dacă testul e greșit, scrie de ce în commit și
   în doc; dacă codul e greșit, repară codul.
4. **Paritatea cu vanilla înainte de viteză.** Un kernel mai rapid care dă alt rezultat
   e un bug.
5. **Fără `unsafe` nou** fără un motiv scris în comentariu și un test care îl acoperă.
6. **Fiecare cifră are un run ID.** „3.62×" fără `gh run list` e o poveste.

## Cum se rulează local

```bash
cd native
cargo test -p <kernel> --release          # un kernel
cargo test --all-targets --release        # toate (ce rulează CI-ul)
cargo clippy --all-targets --release      # advisory, 0 warnings azi
```

Fără toolchain în sandbox → simulare Python + CI. Nu reîncerca `rustup` (Exec format
error).

## Cum citești un eșec CI

1. `gh run list --limit 5` → găsește run-ul.
2. `gh api repos/iZentric/horasio/actions/runs/<RUN>/jobs --jq '.jobs[0].id'`
3. `gh api repos/iZentric/horasio/check-runs/<JOB>/annotations`
   → **singura cale**: logurile de job sunt pe `blob.core.windows.net`, inaccesibil.
4. Dacă nu există adnotări și run-ul e verde: **verifică dacă pasul a rulat**, nu
   presupune că a trecut.

## Ce s-a încercat și NU merge

| Încercare | Rezultat |
|---|---|
| `git pull --rebase` pe branch | conflict la `487075f2` — folosește `git push origin HEAD:<branch>` |
| `entry()` / `swap_remove` | 0 potriviri în `mods/**/*.java` — nu au obiect |
| `cargo flamegraph` local | fără toolchain |
| Deschidere PR | branch fără istoric comun cu `main`; trigger doar din push |
| `grep -rc` | întoarce 0 în sandbox — folosește `find … | xargs grep -c` |

## Starea la ultima actualizare

- 2026-12-14: 14 kerneluri, **215 teste, 0 picate**; clippy **0 warnings, 0 errors**
  (run `49248035073`, adnotarea `clippy result`).
- Hold `49245918920`: **success**, rampă 30/60/100. arclight-pack **HELD 100/100**
  (0.0120 nuclee/jucător → 333 pe 4 nuclee); oxihybrid **BROKE at 15**, 0.0933
  nuclee/jucător (7.8×) → 43 pe 4 nuclee. Recipt: `bench/hold/mf-2026-12-14T08-52-34Z.txt`.
- **Toate 4 hook-uri din oxihybrid sunt nefuncționale**: compress intră și refuză
  (2.945e9 apeluri, native=0), compression level neaplicat, collision 312/312
  `NoSuchMethodError` pe `AxisAlignedBB`, `cull() calls=0`. Nu Rust e lent — Rust nu
  face nimic, iar hook-urile costă.
- Deschis: mod jar `49245918821` failure, `markApplied()` mincinos.
- MCP: `tools/mcp/horasio-mcp.mjs`, 9 unelte, 29 teste. Nu adăuga o unealtă de scriere.
- Context complet: `docs/EXPLICATIE-TOT-CORPUSUL.md`.
