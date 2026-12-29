
## ADDENDUM 3 (2026-12-29, sweep „moduri/plugins/server în Rust" — cerință owner, Soulshale găsit de el)

| Proiect | ★ | Licență | Verdict + ce luăm |
|---|---|---|---|
| Pumpkin-MC/Pumpkin | 13.4k | **GPL-3.0** | idees-only: plugin format = **WASM components prin wasmtime** (Rust/Python/Go/C#/C/Kotlin sandboxed!) + PatchBukkit (JVM embedded, Bukkit bridge JNI/FFI) — confirmă direcția noastră WASM v2 |
| **qexed/qexed** | tânăr | **MIT — COD!** | **LUAT ÎN COADĂ**: wasmtime **fuel/epoch guardrails** + **capabilities whitelist** (14 clase, refuse la load + degrade la runtime) + **hot-reload reload_changed()** + bukkit-bridge pe subproces JVM cu frame protocol — EXACT piesele de inginerie pentru plugin bus/WASM v2 al nostru |
| **qdark0night/ember-horizon** | tânăr | **MIT — COD!** | **LUAT ÎN COADĂ**: **stable C ABI versionat** (mod built la ABI N merge pe host ABI≥N, refuz clar) + **event bus cu priorități + cancel** + **panic în mod = oprește DOAR modul** (nu serverul) — pattern-ul nostru witness-ABI extins la event bus |
| F000NKKK/Yog-Mod-Loader | 3 | AGPL-3.0 | idees-only: natives **bundled în jar** (resources/natives/<os>-<arch>, extrase la startup) + ABI MAJOR.MINOR forward-compat — deja aproape identic cu livrarea noastră de .so-uri |
| W3eklyPlayTT/LithumMC | tânăr | GPL server / API MIT-Apache | idees-only: plugin API crate separat + java -jar launcher pentru panouri hosting (Pterodactyl) |
| hthoene/soulshale | 445 | **Apache-2.0 — COD** | confirmat în coadă (vanilla-exact pe kerneluri native) |

**Concluzia sweep-ului**: lumea Rust-MC a CONVERGIT spre exact arhitectura noastră (native kernels + WASM/ABI plugin systems + guardrails). Noi suntem UNICI în ce avem deja: hibridul cu mods+plugins Java nemodificate + kerneluri batched. De luat ca COD permisiv NOU: **Qexed + ember** (MIT) — ambele direct pe piesele din coadă (plugin bus, WASM v2). Census re-deschis și re-închis: acum e COMPLET.
