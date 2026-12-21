# HARVEST surse Rust-MC — 2026-12-21 (clone reale + tool instalat)

Clonă directă din sursă (nu din studii vechi), licențe verificate, ce copiem/reimplementăm.

| Proiect | SHA clone | Licență | De ce |
|---|---|---|---|
| JLSkyzer/RustForgeX | `62cf552` | Apache-2.0 (NOTICE required) | modelul „offload doar cu dovadă" — 16 cratoare, JNI batch |
| iceiix/stevenarella | `815ac88` | Apache-2.0 OR MIT | singurul client Rust FML2 1.13.2–1.16.5 (referință protocol) |
| EL4CTEO/fast-anything (fork iZentric) | `77167b9` | MIT OR Apache-2.0 | tool real: găsește funcțiile lente, portare Rust, replay dovadă |

## 1. RustForgeX — reguli de arhitectură COPIABILE (Apache-2.0 → cu NOTICE)

- **R-700 (FFI batching)**: granița Java↔Rust se traversează **în batch, o dată pe tick**, niciodată per element. „1000 de apeluri JNI devin 1 apel cu un buffer de 1000 de elemente. Buget țintă: **<50 traversări per tick** în regim stabil, oricare ar fi încărcarea." → AUDIT pentru oxihybrid kernels: `net_stage`, `packet_admit`, `compress` — câte JNI/tick fac acum? Dacă e per-packet, batch-ul e următorul câștig măsurabil.
- **H-04 + C-45**: costul unui apel JNI ≈ 20–100 ns; au un **Hardware Probe care recalibrează modelul de cost la start** → copiem ideea: măsurăm JNI crossings/tick live în tick-agent.
- **C-05**: batching INTERIOR permis (pregătire/serializare/comprimare), batching pe wire INTERZIS în mod compat → exact regula noastră de compresie.
- **rfx-validate (C-24/C-26)**: o strategie e activă **doar dacă e dovedită corectă și rentabilă, și se oprește la prima îndoială** (oracle.rs, determinism.rs, rollback.rs → demote la `JAVA_ONLY` permanent pentru acel WorkID) → formalizăm: orice kernel Rust nou intră în build doar cu parity-gate verde + rollback automat la failure (avem bigul, leagăm gate-ul de promovare).
- **rfx-kernels**: kernels PURI (aceleași intrări → aceleași biți, fără stare global), **probate bit-exact împotriva ieșirii reale a jocului** înainte de a fi folosiți (perlin noise, improved_noise, climate_tree/biome search = candidați de portat pentru chunk-gen). Reimplementăm ideea pe viitorii noștri kernels de terrain.
- **R-660**: „o valoare nemăsurată nu se publică" (zero ≠ lipsă) — regula noastră „never faked number", acum cu nume de la ei.
- **Bugete per-hook**: contoare `rfx.tick.hook_budget_exceeded{hook=begin|phase|end}` + `..._by_wait` (blocaj de lock ≠ muncă) → model pentru tick-agent: buget per fază de tick, nu doar durata totală.
- **JNI bridge concret** (`rfx-ffi`, 2883 linii): transfer default = `DirectByteBuffer` (nu copy per call), tablouri de entry-uri `rfx_probe_buffer_acquire/flush` pentru profilare cu buffer pe graniță.

## 2. fast-anything — INSTALAT ȘI RULEAZĂ în sandbox (receipt)

- `npm i -g @el4cteo/fast-anything` → **v1.8.1**, `/usr/local/bin/fast-anything` (worker: warning GLIBC_2.39 weak pe Debian 12 — nu blochează).
- `fast-anything doctor`: python 3.11.2 ✓, node v22.22.3 ✓, clang ✓, **cargo lipsă** (portarea cere rustup — pe VPS/CI se pune).
- **PRIMUL SCAN pe codul nostru**: `fast-anything scan -- python3 -m unittest discover -s tests -p test_gc_summary.py` → „ran in 47ms under the profiler", top funcție `…ed_log_pauses_and_allocations` 57.3% (✗ = e method, nu se poate porta încă), verdict sincer „Nothing portable takes a real share yet". Log: `.fast/app.log` (ignorat de git).
- Fluxul lui = exact GOAL-ul: `scan` (află cele mai lente 5%) → `port` (creează crate-ul Rust) → `verify` (replay fiecare apel real, dovadă) → `enable` → `bench`. Benchmarkurile lor: Python dedup **8.21×**, TS invoices 4.69× (cu A/A noise măsurat).
- Următoarea folosire reală: `fast-anything scan -- node tools/ci/bot/hold.js` (sau loadbot) pe un hold care se termină, ca să portăm funcțiile lente din bota — NU pe server (serverul e Java, nu-l vede).

## 3. stevenarella — referință FML2 (Apache-2.0/MIT)

- `protocol/src/protocol/forge.rs` = modulul FML handshake/registry — sursa a treia pentru loadbot-ul nostru ( deja triple-sourced, byte-pinned). Nu copiem cod direct (același fapt confirmat), păstrăm ca oracle pentru viitoarele diagrame de protocol.

## 4. ce NU putem lua

- **ForgeRust (AbdelrahmanKaoud007)**: closed-source, fără licență → doar idei (deja în FORGE-IN-RUST.md: Word-RLE+LZ77, region inflate CoW, fail-closed fallback).
- **Magma**: AGPL → read-only. **Pumpkin**: GPL → read-only.

## 5. acțiunea următoare (item7n candidat)

1. **Audit JNI crossings/tick** pe oxihybrid kernels (regula R-700 <50/tick) — măsurătorie nouă în tick-agent.
2. RustForgeX probe-buffer pattern → dacă crossings > buget, batch-uim per tick.
3. `fast-anything scan` pe hold.js/loadbot (fără cargo, doar scan) → listează funcțiile lente de portat.
