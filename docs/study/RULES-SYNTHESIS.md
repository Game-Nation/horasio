# Sinteză de guvernanță — ce reguli avem, de unde, și cum se aplică în horasio

_Scris 2026-12-16, după ce biblioteca `docs/study/` a fost completată din catalogul
[dayssincelastrustmcserver](https://github.com/GoldenStack/dayssincelastrustmcserver)
(22 de servere, 3 menționate adițional). Fiecare afirmație are fișierul sursă lângă ea._

## 1. Setul ACTIVE în acest repo

`AGENTS.md` (rădăcină) = **BeichenMC**, adus verbatim la pasul 4. Politica de
securitate în vigoare: `SECURITY.md` (raportare privată prin Security Advisories).
Setul anterior (Pumpkin) e arhivat în `docs/arhiva/AGENTS-pumpkin-2026-12-16.md`
+ skills-urile Pumpkin în `.agents/skills/pumpkin-*`. Regulile vechi horasio:
`docs/arhiva/AGENTS-2026-12-16.md`.

## 2. Comparația seturilor de reguli pe care le deținem

| Temă | Pumpkin | Horizon | SteelMC | BeichenMC (ACTIV) | Alte note |
|---|---|---|---|---|---|
| Paritate vanilla | vs. sursă decompilată, call chain complet | port ledger, 1:1 cu 26.3 | 1:1, verify înainte de implementare | comportament original Rust verificat diferențial; **fără citări `.java`** | Feather: clean-room absolut, niciun cod derivat din Mojang |
| Agenți & PR-uri | **agenții nu deschid niciodată PR-uri**; handover + disclosure | `/claim`–`/unclaim`, prefix `🤖 Agent:` | ASK, DON'T GUESS la ambiguitate | (nu reglementează PR-urile agentului) | PicoLimbo: deloc PR-uri generate de LLM |
| Date vanilla | Extractor + codegen, zero hardcode | `tools/update-minecraft-src.sh` | SteelExtractor; hardcode doar cu etichetă prototype | extractor EULA-gated local, `vanilla-data/` gitignored | Valence/FerrumC: codegen din assets |
| Siguranță jurinică | GPL-3.0; plugin API MIT | Apache? (repo orphan) | AGPL-3.0 | MIT; plugin-uri clean-room + `Interoperability Notice` | Temper GPL-3.0, Calcite AGPL-3.0, Valence/FerrumC/Hematite/Quartz MIT |
| Porți CI | clippy advisory → gate, teste pe fiecare push | `check_public_tree`, `check_layers` | import-policy fix, lockfile | `check-eula` obligatoriu înainte de commit, `--locked` | MCHPRS: clippy/rustfmt/cargo-audit enforce pe CI |
| Securitate | security@pumpkinmc.org (email) | — | — | Advisories private, fail-closed gates, fuzz ținte | Soulshale: private vulnerability reporting |
| Conducere | (nu are governance doc la noi) | founder → council (2026-11-09) | — | — | Hyperion: Lead/Core/Contributors, quorum |

## 3. Conflicte și cum le rezolvăm

1. **Ambiguitatea**: SteelMC spune „stop and ask", Pumpkin spune „pick the best-supported
   reading and keep going". Rezolvat: BeichenMC nu reglementează punctul; pentru
   horasio rămâne valabilă regulă locală veche de pragmatism + întrerupere la
   blocare >2h (arhivat). Practic: continui ce e clar, documentez alegerea, nu
   inventez date.
2. **Citările de sursă decompilată**: BeichenMC interzice formulări „ported from
   decompiled"/citări `.java`. **Codul existent în horasio încalcă masiv asta** —
   zeci de comentarii de tip „Ported from Lithium, `alloc/chunk_ticking/...`,
   read from the 1.16.x/stable branch" (`ChunkListReuseMixin.java`,
   `PlayerTrackingSetMixin.java`) și citări de linii din mappings. Decizie
   aplicată: regula e valabilă pentru cod NOU; codul existent nu se rescrie fără
   sarcină dedicată (aranjamente istorice, nu distribuție de cod Mojang — Lithium
   e GPL și sursa citată e atribuită, nu copiată).
3. **PR-urile agentului**: Pumpkin (archived) interzice; vechile reguli horasio
   permiteau PR-uri de branch curent. BeichenMC tace. Practic: nimic nu se
   deschide fără cerere explicită de la owner.
4. **Hardcode de date de joc**: toate seturile converg — datele vin din
   extractor/codegen, niciodată transcrise din memorie. Pentru horasio: kernelurile
   Rust deja au vectori golden și oracole; se păstrează acel stil.

## 4. Ce înseamnă asta pentru horasio, concret

- Proiectul e un **hibrid Forge 1.16.5 + JNI**, nu un server Rust from-scratch —
  regulile de paritate „1:1 vanilla" se aplică la fel (kernel = aceeași decizie
  ca Java, dovedită pe vectori), dar ținta e comportamentul serverului hibrid,
  nu 26.4.
- Reguli BeichenMC direct aplicabile aici: zero assets Mojang (deja regula case),
  zero secrete/IP-uri (SARCINĂ DESCHISĂ: `SERVER.md` + `bench/live/*` conțin IP
  public; curățarea cere decizie de repo, nu se face unilateral), fail-closed la
  porți, `Cargo.lock` sincron dacă se atinge `native/Cargo.toml`.
- Security policy: vulnerabilitățile se raportează **privat**, niciodată issue public.

## 5. Pași următori propși (nu executați fără owner)

1. Curățarea IP-ului public din `SERVER.md`, `bench/live/`, `vps-measure-*.log` + decizia de istorie (force-push interzis implicit).
2. Reconcilierea istoriei `main` ↔ branch (fără strămoș comun — blocant pentru orice PR).
3. `git rm --cached` pe ~664 de log-uri track-uite și cele 2 fișiere-junk din rădăcină.
4. Fix-ul `CompressLevelHook` (doc vs. `enabled = true`) + testul de round-trip compresie.
