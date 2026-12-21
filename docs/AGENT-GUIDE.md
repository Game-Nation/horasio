# Ghidul agentului — cum lucrezi pe acest repo

Scop: orice agent (al doilea, al treilea, de oriunde) să poată prelua lucrarea
fără să citească istoria. Regula de aur: **tot ce faci se împinge pe GitHub cu
câștigul în mesajul de commit** — celălalt agent vede fiecare modificare prin
`git log`, nu prin povești.

## 1. Loop-ul (la fiecare tură)

```
git pull --rebase origin arena/3d03ff18-horasio   # NICIODATĂ push fără pull
tail docs/LOOP.md                                   # N = ultimul + 1
# dacă există START fără DONE → termină-l; altfel ia lane-ul atins cel mai
# demult (niciodată de două ori la rând; la fiecare a 5-a tură = WILD)
# scrie linia START, lucrează, împinge, scrie DONE cu numere + URL de run,
# reîmprospătează QUEUE în docs/NEXT.md, raport ≤6 linii + VERDICT ≤12 cuvinte
```

## 2. Knobii de măsurare (hold.yml — singurul loc unde se află adevărul)

| input | ce face | exemplu |
|---|---|---|
| `jars` | ce rânduri bootează, într-o singură rulare | `forge,oxihybrid-perf,catserver-rust,arclight-mods-plugins` |
| `mods_ex` | globs de jar-uri de moduri scoase din copia de pack (bisect de moduri) | `ferritecore-* modernfix-*` |
| `plugins_omit` | nume EXACTE de pluginuri scoase din copia de bench (bisect de pluginuri) | `EssentialsX-2.19.7.jar Vault.jar` |
| `players` / `seconds` | boți / secunde deținere pe treaptă | `30` / `120` |
| `gc_ab`, `heap_gb`, `gc_mode`, `pin`, `proxy`, `proxy_compress`, `motion` | A/B de GC / heap / proxy / mișcare | vezi `inputs:` din hold.yml |

Atenție: **concurrency = o rulare workflow-ului** — a doua dispatchare o omoară
pe prima. Rulările bisect se trimit **în serie**, câte una.

## 3. De unde știi ce a ieșit (fără artefacte)

1. **Anotările** (API, funcționează întotdeauna):
   `gh api repos/Game-Nation/horasio/check-runs/<id>/annotations --jq '.[].message'`
   — `tools/ci/hold_notices.py` pune un notice pe fiecare rând din RAPORT
   (BOOT, VERDICT, consum, GC). Găsește check-run-ul după head-sha.
2. **Step summary** din run page (RAPORT tail).
3. Artefactul `mf-hold` e pe un host blob blocat — nu-ți pierde vremea cu el.
4. `tools/ci/annotate.py` = calea prin care eșecurile de job devin citibile.

## 4. Porțile locale înainte de push (toate trebuie verzi)

```
python3 tools/ci/caveman_lint.py            # proză umplutură = refuz
python3 tools/ci/verify_tables.py           # 66 verificări
python3 tools/ci/verify_mixin_sources.py    # stub-uri + surse
python3 bench/verify_site_matches_csv.py    # site/detalii == CSV
python3 bench/verify_chart_matches_csv.py   # site/index == chart.py
python3 bench/verify_board_scoring.py       # regulile de scor
python3 tools/ci/problems.py --self-test && git diff --exit-code docs/PROBLEMS.csv
```

Paginile generate (`site/index.html`, `site/detalii.html`) **nu se scriu de mână**:
`python3 bench/lineup/chart.py "$(ls -d bench/lineup/20*-*-* | sort | tail -1)/raw.csv" site/index.html`
și `python3 bench/lineup/board.py site/detalii.html`.

## 5. Ce e măsurat deja (nu măsura din nou, citește)

Arhiva completă e în **`site/benchmark.html`**, cu run-ul de origine lângă
fiecare cifră: perechea verde −50% tick (50489938059), compresia −39% CPU
(4 rulări), controlul 100/100 (50613731364), show-down-ul cu pluginuri
(50618328306), 6000→6 alocări, CI verde (50518134183).

## 6. Culegere din alte proiecte (regula proprietarului)

Ia cod din proiectele de Minecraft-in-Rust **cu licență permisivă**
(stevenarella Apache-2.0, RustForgeX Apache-2.0, Horizon MIT, Pumpkin MIT…),
adaptează, măsoară, ține doar cu dovadă. Interzis: AGPL / fără licență.
Lista + verdicturile: `docs/study/FORGE-IN-RUST.md`. Re-verifică prospețimea
la fiecare tură (`gh api repos/<owner>/<repo> --jq .pushed_at`).

## 7. Lucrul în paralel cu celălalt agent

- Al doilea agent împinge des: **pull --rebase înainte de fiecare push**;
  la conflict pe `hold.yml`/`board.py` rezolvă pe linii (vezi t29/t30).
- Dispatch-ul se face **după** ce head-ul conține patch-ul (altfel run pe
  vechi sau 422 `Unexpected inputs provided`).
- Postează rezultatele pe issue **#52** (scoreboard) cu URL de run.

## 8. Deadline și competiție

- **GOAL (blocat):** server MC 1.16.5, client Forge normal cu jar-urile
  originale ale owner-ului, modurile lui + 14 pluginuri, mult mai puțin
  RAM/CPU decât hibrizii, ~2× jucători fără lag 24h pe host slab.
- **Termen proiect: 2027-01-16** (finished, funcțional, performanță maximă).
- **Goal Cup** (owner participă): Edition 01 / Global, start **2027-01-23
  00:00 UTC** — „One prompt. One agent. One week." Proiectul trebuie terminat
  ÎNAINTE de start.
- Reguli proprietar: niciodată „nu"; dacă ceva blochează → ocolește instant;
  3 eșecuri → uită-te ce au făcut alții, 2 încercări → renunță; totul în
  paralel; fiecare tură se termină cu ceva **măsurat** (câștig, build, patch
  sau negativ cinstit + următorul experiment pornit).
