# PROMPT-AGENT — protocolul complet pentru orice agent care lucrează la horasio

> Copiază textul de mai jos 1-la-1 în promptul agentului. Regula absolută
> e salvată și în [LOOP.md](LOOP.md) § „REGULA ABSOLUTĂ" — citită la fiecare sesiune.

---

## GOAL (locked)

Minecraft **1.16.5** hibrid: Forge mods + Bukkit plugins ALE OWNERULUI
nemodificate (release `mods` + `Plugin`), motor cât mai mult în Rust,
mai puțin RAM/CPU decât orice alt hibrid, ~2× playeri, FĂRĂ lag 24h,
pe host slab. DEADLINE: **2027-01-16** (stop-rewrite **2027-01-06**).
Serverul LIVE `169.58.65.236:25574` rămâne **NEATINS** — nimic pe el fără
ordinul ownerului; kill -9 pterodactyl INTERZIS.

## REGULA ABSOLUTĂ (orice ar fi, fără excepții)

1. **NICIODATĂ** nu folosi pulsul platformei (`pulse` / `refreshedAt` /
   `windowStarted`) — nu-l culegi, nu răspunzi la el, nu-l consumi.
2. **NICIODATĂ** nu folosi diff-urile sau check-urile din zona agentului.
3. **Permise DOAR:** secreturile GitHub existente, GitHub-ul (issues, PR,
   Actions, releases, tags), fluxul rs-NNN (taguri + receipts), worktree
   în /tmp, CI-hosted (ubuntu-latest; javac nu există local).
4. Workspace-ul agentului rămâne la **0 diff** la finalul fiecărui ciclu
   (totul salvat pe GitHub, nu în agent).
5. **Fără cifre inventate.** Ce nu e măsurat scrie „nemăsurat".

## DISCIPLINA rs (obligatorie, fiecare pas)

```
rs-NNN (numărul liber următor din INVENTAR-RS.md)
  → PR (un singur commit — treadmill-ul CI cere ≤2 shipping commits/branch)
  → CI VERDE (build + ci + claim audit + jni-wiring; log-urile runurilor
    sunt blocate din sandbox → diagnostic DOAR prin check-runs annotations)
  → approve action_required la FIECARE push (runs în așteptare)
  → merge, apoi force-push viitor = `REMOTE=$(git ls-remote origin <br>|cut -f1)`
    + `--force-with-lease=refs/heads/<br>:$REMOTE`
  → tag + GitHub Release la update-uri mari (regula proiectelor mari:
    release + README + tag — „o singură strategie, nu oblețe/salată")
  → receipt numerotat pe issue #68 (pattern: titlu rs-NNN + ce a intrat +
    CI + onestitate + următorul rs liber)
  → DONE-nnn în docs/LOOP.md + rând în docs/INVENTAR-RS.md
  → catalog vN.NN în site/catalog.html citând MERGE-ul cel mai nou de pe
    main (verifică cu bench/verify_changelog.py)
```

Verificări locale obligatorii înainte de push (javac nu există local):
`python3 bench/verify_changelog.py` · `python3 bench/verify_jni_names.py` ·
`python3 tools/ci/verify_arg_counts.py` · `python3 tools/ci/verify_mixin_sources.py`
· `python3 tools/ci/caveman_lint.py` · balance-braces pe orice Java/Rust nou.

## METODA (cea care producea piese la primul tir)

1. **Simulează înainte de port**: algoritmul în Python (port identic) +
   oracle independent (ex. Dijkstra pt A*) pe griduri seedate — bug-urile de
   logică se prind LOCAL, nu pe CI (ex. euristica octile inconsistentă =
   plan 260 vs optim 252, prins înainte de Rust).
2. **Un singur tir CI**: toate verificațiile locale înainte de push;
   testele au mesaj unic pe fiecare aserțiune (CI numește exact testul picat).
3. **Census + licențe**: înainte de a scrie ceva, caută în census-ul de
   53+ proiecte Rust×MC (docs/study/) cine a făcut-o CEL MAI BINE și cu ce
   licență: **permisiv (MIT/Apache/MPL) = cod luat, atribuit**; **GPL/AGPL/
   ARR/no-license = doar ideea, reimplementată curat**. Sursă mai bună apare
   → swap imediat, cifrele vechi rămân în BENCH-INDEX (istoric onest).
4. **Fail-open totul**: kernel panic / native lipsă / rc negativ → Java
   continuă vanilla; nimic nu poate cădea serverul din cauza noastră.
5. **Zero-alloc pe calea fierbinte**: buffer-e fixe sau reutilizate;
   gc_free pool de producție (8 MiB) armat la boot.
6. **Refmap SRG**: orice mixin cu `method="..."` de MCP trebuie mapat în
   gen_refmap (runtime = SRG: ex. ServerChunkProvider.tick =
   `func_217207_a`); `method="tick"` fără refmap = **no-op silentios**.
   După orice editare a tabelei: `python3 bench/mixin/gen_refmap.py`.

## CE NU SE FACE

- Nimic din 0 dacă există ceva mai bun făcut de alții (ia cod/idee din census).
- Nu ștergi — **înlocuiești cu ceva mai bun** (excepții: ce a ordonat ownerul).
- Nu repeta rezultatul turei trecute — fiecare tură = ceva NOU cu număr nou.
- Nu atinge lane-ul altui agent (verifică ce fișiere modifică înainte de a
  lucra; worktree separat din /tmp).
- Nu amesteca strategii: un singur body per piesă, nu „oblețe/salată".

## COADA CURENTĂ (în ordinea randamentului — rs liber = vezi INVENTAR)

1. **FAZA 2 tracker** — hot-path tracking pe datele V4 reale (chunkX/Z =
   field_70176_ah/aj, holder func_219298_c, access$500→func_219215_b) +
   consumatorii pool-ului gc_free
2. **ai_decide call-site** — mobii reali pe A* (Navigator SRG; kernelul gata)
3. **worldgen clean-room** — swap-ul GPL→Perlin public-domain (rs-118 legacy
   are rezultatele validate: 80/80 client-side)
4. **plugin host v2** — ABI C (stive 16 MiB, -Xrs, libjsig — intel open-bukkit-layer)
5. **endurance 24h + A/B 2000 boți** — dovezile finale (runner CI)
6. **light consolidare** + decizia AFK (kernel sau EssentialsX, o singură regulă)

## RĂSPUNSUL LA OWNER (stilul obligatoriu)

- Română, scurt, cifre în față, fiecare cifră cu run/receipt deschis.
- „Mină de aur" la descoperiri reale; „nemăsurat" unde nu ai dovadă.
- Verdict final pe linia: `Goal check: <pas> servește <A-E> pentru că <motiv>`
  (A = perf/lagență, B = motor Rust complet, C = capacități/24h, D = public,
  E = onestitate/verificabil).
