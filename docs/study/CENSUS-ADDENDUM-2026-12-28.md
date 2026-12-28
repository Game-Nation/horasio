# CENSUS ADDENDUM — căutarea „la sânge" (2026-12-28, rs-145)

**Verdict: census-ul nostru (31 proiecte) acoperă 23/23 proiecte din timeline-ul oficial
(dayssincelastrustmcserver.com). Niciun proiect MC-Rust din lume nu a fost ratat.**
Unghiuri verificate azi: timeline oficial complet, GitHub topic `minecraft+rust` (151 repos —
restul = framework-uri de joc non-MC, panouri hosting, monitoare), crates.io (msp, craftio-rs,
mcproto-rs, mc-ping, minecraft-client-rs), căutare separată proxy/bot/plugin-host.

## Proiectele de azi, pe licențe și ce luăm

| Proiect | Ce e | Licență | Ce luăm |
|---|---|---|---|
| **Soulshale** (24 Nov 2026) | server Vanilla-like Rust, multithreaded, 61 MiB empty, 500 bots in-place, pluginuri **native + WASM sandboxed + Bukkit beta** | **Apache-2.0 → COD LUAT DIRECT permis** | arhitectura plugin-host v2: pluginuri native Rust + WASM cu sandbox (wasmtime), memory/time limits, capability grants; ideea „multiversion în server" (traducere handshake, ca ViaVersion să nu mai fie nevoie) |
| **PicoLimbo** (MIT) | limbo multi-versiune 1.7.2–26.4.1 NATIV (fără ViaVersion), 0% CPU idle, <10 MB la sute de jucători | **MIT → cod luat direct permis** | tabelele de versiuni/protocol ranges pentru gate; ideea „limbo de așteptare pe gate în timp ce backend-ul bootează" (73–80s boot la hibrizi = jucătorul așteaptă în limbo-ul nostru, nu pe ecran negru) |
| **Infrarust** (8 Jun 2026) | reverse proxy MC în Rust: routing pe domenii, rate limiting, IP/ban, pluginuri cu events | **AGPL-3.0 → IDEES-ONLY (D-015)** | idei: routing pe domeniu în gate, rate-limit per IP, coadă de login |
| **Temper** (fork FerrumC) | server Rust rapid | **GPL-3.0 (din 14/02/2026) → IDEES-ONLY** | atenție legală: FerrumC **pre-14/02/2026 rămâne MIT** — palette_codec-ul nostru (luat din FerrumC MIT) e LEGAL și rămâne; tot ce e post-fork Temper = idees-only |
| msp / mc-ping | crate-uri client SLP | MIT / non-standard | nimic de luat (gate-ul nostru propriu e mai rapid deja) |
| craftio-rs / mcproto-rs | librării protocol | văzute | nimic de luat (protocolul 754 îl avem hand-rolled complet) |
| minecraft-client-rs | client RCON Rust | **GPL-3.0 → idees-only** | ideea: RCON admin în Rust pentru consola serverului (protocol public, reimplementăm) |

## Concluzie pentru owner (răspunsul la „mai este ceva de luat?")

**Cod permisiv rămas netratat = 2 piese reale** (Soulshale WASM plugin host, PicoLimbo
multiversion/limbo) — intră în coadă după AI/hoppers. **Restul lumii MC-Rust e deja în
census; licențele GPL/AGPL/ARR rămân idees-only.** Mai mult Rust „de la alții" nu se poate
lua LEGAL decât aceste 2 + ce va apărea nou; multiplicatorii rămași vin din kernelurile
PROPRII (AI 2–3×, hoppers 2–3×, lumină 12–28× deja facută).
