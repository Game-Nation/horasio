# STRATEGIA NIVELUL 2 — proiect gândit pentru VIITOR (2026-12-28, rs-162)

_Răspuns la owner: „ce facem ca proiectul să treacă la alt nivel — să bată ORICE server, cu
toate modurile noastre, gândit pentru viitor"_ — plan pe 6 piloni, fiecare cu sursa piesei
din lume (nimic de capul nostru) și cu starea lui:

## Pilon 1 — Inimă: kernelurile cu multiplicator (în mers, CI verde fiecare)
- ✅ #26 ai_batch (2–3× mobs, 20–40% tick) — GATA rs-159; **JNI aiDecideAll = ASTĂZI rs-162**
- #27 hoppers batch (2–3×) → #28 fizică (1.5–2×) → plugin bus (1.2–1.5×)
- light_full call-site (12–28× lumină) + A/B pe hold cu numere

## Pilon 2 — Viitor: INDEPENDENȚĂ DE VERSIUNE (de la PicoLimbo MIT + Soulshale Apache)
- **multiversion pe gate**: 1.7.2–1.16.5+ în același port (tabel PicoLimbo + ideea Soulshale de
  traducere handshake) → când MC face update, CLIENȚII VECHI nu mor; Rust engine-ul (oximc) e
  version-agnostic, contractele kernel = bytes-in/out stabile
- **WASM plugin host v2** (wasmtime, Apache-2.0): pluginuri viitoare în Rust/WASM, sandbox cu
  limits — ecosistem care NU depinde de Bukkit

## Pilon 3 — Masă: GATE ca ROUTER (de la Infrarust AGPL — idei)
- routing pe domenii: un port public → N backend-uri (RP #1 + survival + minigames), rate-limit
  per IP, coadă login, ban list — scalare ORIZONTALĂ: capacitatea crește cu backend-uri, nu cu
  hardware mai mare

## Pilon 4 — Încredere: RELEASE-uri semnate + reproducibile (de la TCMine)
- minisign: SHA-256SUMS semnate la fiecare release (versiunea-finala + următoarele) — lanț de
  încredere pentru deploy pe VPS

## Pilon 5 — Demonstrație: BOTUL DE EXPERIMENTE (de la horizon-ctl LGPL — idee)
- harness propriu pe mineflayer: botul pune/sparge blocuri DIN MODURI, lovește entități,
  măsoară ping/MSPT în timp real, scrie CSV per run — „testul suprem" rulat CONTINUU în CI,
  nu doar când cer eu; differential harness per kernel (oracle) rămâne garda

## Pilon 6 — Dovada de 24h: ENDURANCE + auto-heal
- soak 24h pe build-ul final (owner live) + watchdog existent (cron resurrect) + gc_free/arena
  = RAM plat măsurat; obiectiv: 0 creștere RAM la 24h, TPS 20, zero kick

## Ce „bate orice server prost" = combinația
Un server prost = vanilla/Paper/Mohist singur. NOI la nivelul 2 = gate multiversion + limbo
(boot ocupat) + kerneluri cu multiplicatori + pluginuri Bukkit NEMODIFICATE + mods Forge
NEMODIFICATE + ecosistem WASM nou + router multi-backend + release semnate + bot de test continuu.
Fiecare pilon are sursa citată și starea; nimic nu e „promis fără run".

## CLARIFICARE IMPORTANTĂ (rs-181) — NU trecem la 1.21.1, NICIODATĂ pe mods
- **Serverul = 1.16.5 + modurile tale + pluginurile tale, neschimbate** — asta e cerința #1 și rămâne.
- Multiversion NU înseamnă „server 1.21": înseamnă că **POARTA** (gate, în Rust) înțelege și clienții
  mai VECHI (1.12.1–1.16.4): ei intră ocupat în limbo în loc de eroare. **Clienții NOUI (1.17+/1.21)
  primesc kick curat** — nu-i suportăm, pentru că MODS-urile tale sunt de 1.16.5 și rămân așa.
- Pe scurt: SERVER = 1.16.5 fix; GATE = politețea în plus pentru clienți vechi; nimic nu schimbă
  versiunea, modurile sau pluginurile.
