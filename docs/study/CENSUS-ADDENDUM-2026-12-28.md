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

## UPDATE rs-161 (re-verificare „din lume", aceeași zi)

- **Horizon** (cel mai mare, 15.8k stele): licența a SCHIMBAT — MIT **până la 15 Nov 2026**, apoi **LGPL-3.0** (deja corect în docs ca „citit/idei"); ținta lor = MC 26.4.1 (nu 1.16.5). **LUAT CA IDEE (LGPL=idees-only): `horizon-ctl`** — CLI/MCP prin care un agent AI citește starea jocului, caută blocuri, pathfande, minează, gestionează inventarul = EXACT „botul de experimente de lag" cerut de owner → îl construim ca harness propriu pe mineflayer (deja avem infra).
- **TCMine/tiny-core packaging**: release-uri server cu **SHA-256 + checksums semnate minisign** → luăm IDEA: semnăm assets-urile release-urilor noastre (versiunea-finala + următoarele) cu minisign — lanț de încredere pentru deploy.
- **Mohist = EOL oficial** confirmat (mohistmc.com: „no longer maintained", vândut ian 2025) — kernelurile noastre compensează fix-urile care nu mai vin.
- Rezultat re-verificare: **nimic nou de luat ca COD în afara celor 2 piese deja în coadă** (Soulshale WASM host — Apache, PicoLimbo multiversion — MIT); restul lumii = LGPL/GPL/AGPL → idees-only (horizon-ctl, TCMine signing, Infrarust routing, Tenet event-thread guard — toate deja în coadă cu licența lor).

## UPDATE 2026-12-29 (re-verificare fresh, cerută de owner: „ești SIGUR?")

- **thetxt/oxide** (server MC pur-Rust 1.21.10, 721 commits, foarte activ): LICENSE = **GPL-3.0** → **idees-only** (regula D-015). Ideii luate: e2e_tests cu client_lib propriu (testare end-to-end cu client real = exact ce ne trebuie pentru probes), proxy separat în subdirectory.
- **tvin4/MineRust** (MC 26.3): M1 = doar handshake/status, dev timpuriu — nu avem ce lua (handshake-ul îl avem deja în gate+multiversion); urmărit.
- **horizon-rust/horizon**: reconfirmat **LGPL-3.0** („Code merged before the move from MIT stays available under MIT" = doar istoricul vechi; nou = LGPL) → idees-only, cum e deja în census.
- **Concluzie re-verificare: census rămâne ÎNCHIS ca COD permisiv** — Soulshale (Apache) = singurul cod rămas de luat, în coadă. Restul = idees-only (Oxide, Horizon, MineRust, Temper, Infrarust, Tenet).

## ADDENDUM 2 (2026-12-29, „cel mai bun din fiecare" — cerință owner)
- **simdnbt (MIT, azalea-rs)**: cel mai rapid parser NBT din ecosistem dovedit (borrow 4.30 GiB/s vs fastnbt 160 MiB/s) → ADOPTAT ÎN COADĂ ca dep direct pe calea NBT/Anvil (kernel NBT-tape).
- **zune-inflate (MIT)**: decompress mai rapid decât zlib full → benchmark pe calea packet_zlib decompress.
- **na_nbt**: claims #1 (6.36 GB/s) dar repo tânăr → watch, verificăm licența la adoptare.
- Sursă: docs/BEST-OF-SCARA-2026-12-29.md (tabelul complet per subsistem cu verdict).
