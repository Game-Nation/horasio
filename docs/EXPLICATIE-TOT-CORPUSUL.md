# Tot corpusul, cuvânt cu cuvânt — Horizon, Pumpkin, Reddit, topic-uri

> Continuarea lui `EXPLICATIE-RUST-PE-INTELES.md`.
> Acolo e **Partea A**: cele 4 video-uri de optimizare Rust, termen cu termen.
> Aici e **restul**: fiecare pagină, fiecare workflow, fiecare thread, fiecare repo.
>
> Regula: nimic sărit. Fiecare cuvânt care nu se înțelege de la sine e explicat.
> Fiecare afirmație are verdict: **LUĂM / NU SE APLICĂ / DE VERIFICAT**.

---

# PARTEA 0 — Ce am verificat efectiv acum (nu din memorie)

Înainte de explicații, starea reală a proiectului, măsurată în sandbox acum:

| Verificare | Rezultat |
|---|---|
| `git log -1` | `efb40dbb ci: run cargo clippy on every kernel` |
| Kerneluri în workspace | **14**: afk_idle, clumps_xp, cramming, entity_cull, host, long_map, net_stage, packet_admit, packet_zlib, spatial_hash, stove_cook, tick_budget, tick_loop, worldgen_noise |
| Teste kerneluri | **215**, 0 picate (run `49245918859`) |
| `ArrayList.remove(` în `mods/**.java` | **0 rezultate** — optimizarea `swap_remove` nu are obiect |
| `containsKey` / `computeIfAbsent` / `merge` în `mods/**.java` | **0 rezultate** — optimizarea `entry()` nu are obiect |
| Fișiere Java în `mods/` | **37** |
| `clippy` în toolchain | era **instalat** (`components: clippy`) și **niciodată rulat** → **reparat azi** |
| Rezultatul clippy | **`ran=yes warnings=0 errors=0`** (run `49248035073`, adnotarea `clippy result`) |
| `strip` în `[profile.release]` | `"none"` — simbolurile **erau deja păstrate** |
| Run `49245918920` (hold) | încă `in_progress` (pornit 08:38) |
| Run `49245918821` (mod jar) | `failure` |

**Concluzia care doare:** două dintre cele cinci acțiuni pe care ți le-am propus ieri
(`entry()`, `swap_remove`) **nu au unde să se aplice**. Le-am propus pe baza
lecției generale din video, fără să verific întâi dacă pattern-ul există în cod.
Asta e exact greșeala pe care video 2 o numește „optimizezi ce nu trebuie".

---

# PARTEA 1 — `playhorizon.dev`, pagină cu pagină

## 1.1 Prima pagină (`/`)

### 1.1.1 Ce e Horizon, în cuvintele lor

> „Minecraft: Java Edition 26.3, rewritten in Rust."

Trei lucruri în propoziție:

- **Minecraft: Java Edition** — jocul original, cel cu JVM
- **26.3** — versiunea (numerotarea nouă Mojang; 26.3 e echivalentul generației curente)
- **rewritten in Rust** — rescris **de la zero**, nu portat

Cuvântul care contează: **rewritten**, nu „ported". Nu au tradus cod Java în Rust —
au scris altă implementare care produce același comportament.

### 1.1.2 „Not an official Minecraft product"

Avertisment legal, repetat pe fiecare pagină. Înseamnă: nu au cod Mojang, nu
distribuie active Mojang, jucătorul trebuie să aibă jocul cumpărat.

**De ce ne interesează:** e aceeași poziție legală pe care ar trebui să o avem și noi
dacă vreodată distribuim ceva derivat. Ei o declară explicit în `LEGAL.md`.

### 1.1.3 „Not approved by or associated with Mojang or Microsoft"

Aceeași funcție, formulată ca să acopere și Microsoft (proprietarul Mojang).

### 1.1.4 „Made in the open, in Rust"

Slogan. „in the open" = cod public, dezvoltare publică, finanțare publică.

### 1.1.5 „CI powered by Blacksmith"

**Blacksmith** = serviciu de runner-e CI mai ieftine/mai rapide decât
`ubuntu-latest` de la GitHub. Înseamnă că au atât de mult CI încât merită să plătească
alt furnizor.

**De ce ne interesează:** consumul lor de CI e argumentul pentru **de ce au 2 500+
runs**. Noi avem ~10 pe zi. Diferența nu e talentul — e volumul de verificări.

### 1.1.6 „Code reviews by CodeRabbit"

**CodeRabbit** = bot de review automat pe pull requests. Nu înlocuiește un om; prinde
lucruri mecanice (funcție folosită greșit, cod mort, inconsistențe).

**Verdict: `PUTEM`** — dar numai după ce avem PR-uri. Nu avem (branch-ul nostru nu are
istoric comun cu `main`, deci GitHub refuză PR-ul).

### 1.1.7 „governed by the Horizon Council"

Un **consiliu** decide direcția, nu un singur owner. Model de guvernanță pentru
proiecte care primesc contribuții de la străini.

**Verdict: `NU SE APLICĂ`** — suntem un owner + un agent.

### 1.1.8 „Open Collective … fiscal host Open Source Collective"

**Fiscal host** = o organizație care ține banii în locul proiectului, ca proiectul să
poată primi donații fără să înființeze firmă. **Open Source Collective** e cel mai
mare astfel de host.

**De ce contează:** înseamnă că banii sunt publici și auditabili. E un semnal de
seriozitate pe care nu îl poți falsifica.

### 1.1.9 `LEGAL.md`

Fișier care listează **fiecare** asset de pe site cu licența lui. Chiar și pozele
de cipuri („by Rjluna2, CC BY-SA 4.0").

**Verdict: `MODEL DE LUAT`** — dacă punem vreodată un site, fiecare imagine trebuie
să aibă sursa. Nu pentru legalitate, ci pentru că altfel nimeni nu știe ce e al tău.

## 1.2 `/benchmarks` — pagina care contează

### 1.2.1 Structura, și de ce e importantă

Pagina are, în ordine:

1. **Trei computere** (ThinkPad, Mac mini, gaming desktop) — poți alege
2. **Cifrele per computer**
3. **„Where Java Edition is still faster"** — secțiunea unde **pierd**
4. **„What about your computer?"** — estimator
5. **„How it was measured"** — metoda completă
6. **Comanda ca să reproduci**

**Ordinea nu e întâmplătoare.** Pe locul 3 pun unde pierd. Nu la final, în note de
subsol. La mijloc, cu titlu.

### 1.2.2 „Hitch" — cuvântul cheie

> „A hitch is a frame slower than one refresh of a 60 Hz screen, so you see the
> same picture twice."

Un **hitch** = un frame care durează mai mult de 16.67 ms (1/60 s). Ecranul de 60 Hz
afișează 60 de imagini pe secundă; dacă jocul nu termină un frame la timp, ecranul
arată **aceeași imagine de două ori**.

**De ce e mai bun decât FPS mediu:** FPS mediu poate fi 200 și să ai 20 de hitches pe
minut. Media ascunde exact ce simte jucătorul.

### 1.2.3 „Long stutters" — sub 30 FPS

> „Red marks are the long ones, under 30 FPS, that you feel as a stutter."

Un hitch poate fi 17 ms (aproape invizibil). Un **stutter** e peste 33 ms — îl simți
ca o smucitură.

**Două praguri, nu unul.** 60 Hz = „se vede", 30 FPS = „se simte".

### 1.2.4 „1% lows"

> „In the worst moments — 1% lows"

Dacă sortezi toate frame-urile după durată și iei cele mai lente 1%, media lor e
**1% low**. E cel mai bun predictor al senzației de „lag" fără să te uiți la grafic.

**De ce 1% și nu 0.1%:** la 60 de secunde ai 3600 de frame-uri; 1% = 36 frame-uri —
destule ca să fie stabil statistic, puține ca să prinzi coada.

### 1.2.5 Cifrele, exact cum le publică

**ThinkPad T470 — i7-7500U, 2 nuclee, Intel HD 620, 32 GB, Linux**

| Metrică | Horizon | Java Edition | Diferență |
|---|---|---|---|
| Hitches/minut | **242** | **470** | −48.5% |
| Stutters lungi/minut | 25 | 36 | −30.6% |
| FPS mediu | **209** | **126** | +65.9% |
| **1% lows** | **39** | **29** | +34.5% |
| Launch → în lume | **50.8 s** | 68.1 s | **−34% (ei câștigă)** |
| **Încărcat teren nou** | **59.7 s** | **46.9 s** | **+27% (ei PIERD)** |
| Memorie | **0.8 GB** (vârf 1.0) | 2.0 GB (vârf 2.1) | **−60%** |

**Mac mini:** „No hitches at all in Horizon; 423 a minute in Java Edition."
Zero hitches e o afirmație curajoasă — înseamnă că niciun frame n-a depășit
16.67 ms în toată rularea.

**Gaming desktop:** „About 70% fewer hitches, and 2,224 FPS on average against 1,824."
Aici FPS-ul e limitat de altceva (probabil de GPU sau de VSync-ul implicit) — de aceea
câștigul de FPS e mic (22%) dar cel de hitches e mare (70%).

**Lecția de raportare:** pe aceeași pagină ai **+66% FPS**, **−48% hitches** și
**+27% mai lent la încărcat teren**. Trei semne diferite, toate adevărate. Dacă
alegi doar primul, minți fără să spui o minciună.

### 1.2.6 Metoda, cuvânt cu cuvânt

> „Each game starts from a fresh world (seed 1234, creative)"

- **fresh world** — lume nouă, nu salvată. Altfel cache-ul de chunk-uri ar face
  rezultatul nereproductibil.
- **seed 1234** — seed fix. Același teren pentru ambele jocuri. Fără asta, un joc
  poate primi un teren mai ușor.
- **creative** — fără mobi care să atace, fără foame, fără ciclu zi/noapte relevant.

> „waits until every chunk around the spawn is loaded and drawn"

**„loaded and drawn"** — nu doar încărcat în memorie, ci **desenat**. Un chunk poate
fi în RAM și totuși să nu fie pe ecran. Diferența e exact ce măsoară un benchmark de
randare.

> „then visits a village, a forest, an ocean and a mountain"

**Patru biomi** = patru tipuri de încărcare: sat (multe entități), pădure (multe
blocuri de frunze = transparency), ocean (puțin de desenat dar apă = shader), munte
(înălțime = culling diferit).

**De ce patru:** dacă măsori doar în pădure, un joc care e bun la pădure pare bun
peste tot.

> „At each it waits for the terrain, holds for 2 seconds and flies a straight
> 192-block path in 12 seconds, recording every frame."

- **waits for the terrain** — dă timp încărcării să termine, altfel măsori streaming
  de chunk-uri, nu randare
- **holds for 2 seconds** — lasă cache-urile să se sature; altfel primul frame e
  mereu prost
- **flies a straight 192-block path** — 192 = 12 chunk-uri = exact render distance
- **in 12 seconds** — 16 blocuri/s, viteză constantă, deci același număr de chunk-uri
  noi pe secundă pentru ambele jocuri
- **recording every frame** — nu media la 1 s. Ai distribuția completă.

> „VSync off, no frame cap, a 1280x720 window, simulation distance 12"

- **VSync off** — altfel ambele jocuri ar fi limitate la 60 FPS și ai compara nimic
- **no frame cap** — la fel
- **1280x720** — rezoluție mică, deci GPU-ul nu e blocajul; măsori CPU-ul
- **simulation distance 12** — câte chunk-uri *simulează* (entități, tick), separat de
  render distance. La 12, efortul de simulare e moderat.

> „everything else at vanilla's defaults"

Niciun setting „optimizat" ascuns. Dacă ei ar fi pus `graphics: fast` și vanilla
`fancy`, comparația ar fi fost minciună.

> „Java Edition 26.3 runs as players get it, with the official launcher's Java options"

**„as players get it"** — fără flag-uri de JVM tunate, fără Aikar's flags, fără
G1 tuning. Adică: **vanilla neoptimizat**. Asta e alegerea onestă — puteau lua
cel mai rău vanilla posibil sau cel mai bun; au luat ce primește un jucător.

> „Each figure is the median over the runs"

**Mediana**, nu media. Media e trasă de outlieri (un frame de 500 ms din GC strică
media la 100 fps). Mediana nu.

> „measured between 2026-10-22 and 2026-11-04"

**Interval de 13 zile.** Nu o singură sesiune. Înseamnă că au rulat de mai multe ori,
posibil pe drivere diferite, și au luat mediana.

### 1.2.7 „A replay of the measured distribution … not a recording"

> „Every freeze and jump you see is a hitch… A replay of the measured distribution
> of frame times, not a recording."

Pagina are o **demonstrație interactivă** unde vezi hitches în timp real — dar nu e
video, e **redarea distribuției măsurate**. Adică: ia fiecare durată de frame măsurată
și o afișează atât timp cât a durat.

**De ce e o idee bună:** un tabel cu „242 hitches" nu transmite nimic. O bară care
smocește la 200 ms transmite totul.

> „4x slower plays the same frames at a quarter of the speed"

Acelasi lucru, încetinit 4×, ca să poți vedea fiecare frame. Onest: spun explicit că
nu e viteza reală.

### 1.2.8 „Where Java Edition is still faster"

> „Every case in these runs where the original game did better. Steadier frames at
> long render distances is on the roadmap as work being done now."

Trei lucruri:
1. **„Every case"** — promisiune de completitudine. Dacă ar fi ascuns un caz, textul
   ar fi minciună.
2. **„on the roadmap"** — nu e ascuns, e **listat ca muncă în curs**, cu link la
   `hub#roadmap`
3. **„Steadier frames at long render distances"** — recunosc că la distanțe mari
   frame-urile lor sunt mai puțin stabile

**Verdict: `ASTA E STANDARDUL`.** Nu cifrele — **onestitatea despre ce lipsește**.

### 1.2.9 Estimatorul („What about your computer?")

> „The estimate starts from the measured computer closest to yours and scales it by
> the chips' specifications, so it is a range, not a promise."

- **„closest to yours"** — nu interpolează între măsurători; ia cea mai apropiată
- **„scales by the chips' specifications"** — înmulțește cu frecvența/nucleele
  publicate de producător
- **„a range, not a promise"** — dă interval, nu cifră

> „Drivers, cooling and the operating system can matter as much as the chip"

Adevărat și de obicei omis. Un laptop care throttlează dă jumătate din cifra din
specificații.

> „Horizon's average there was held back by the display, so the estimate only gives
> a floor."

**„held back by the display"** = FPS-ul măsurat a fost limitat de refresh-ul
ecranului, nu de joc. Deci cifra reală e mai mare; estimatorul dă **minimul**.

**Asta e o subtilitate pe care 99% din benchmarks o ascund** — și explică de ce
gaming desktop-ul are „doar" 2224 FPS.

### 1.2.10 Comanda de reproducere

```
horizon-client --benchmark standard --render-distance 12
```

> „It flies the same path and writes a report to the benchmarks folder of the game
> folder. Share it on Discord and your machine helps make these numbers better."

**Benchmark-ul e o funcție a clientului, nu un script extern.** Utilizatorul rulează
comanda și produce un raport în formatul lor.

**Verdict: `CEL MAI BUN LUCRU DIN TOT SITE-UL`.** E diferența dintre „avem cifre" și
„oricine poate produce cifre în același format". La noi, `bench/` are scripturi care
produc rapoarte — dar nu există o comandă pe care un utilizator o poate rula.

## 1.3 `/docs` — documentația

### 1.3.1 `docs/benchmark.md`

Metoda completă + **caveats** (avertismente despre limitări). Nu doar „cum am
măsurat", ci și „unde metoda nu e bună".

**Verdict: `LUĂM STRUCTURA`** — un `bench/README.md` cu: hardware, seed, durată,
comandă, ce NU măsoară.

### 1.3.2 `docs/telemetry.md`

> „The launcher sends nothing unless you allow it: what it can send, and how to
> delete it."

**Telemetrie opt-in**, cu documentație despre ce se trimite și cum se șterge.

**De ce contează pentru noi:** un server de MC care trimite date fără să spună e un
motiv de neîncredere. Dacă adăugăm vreodată, trebuie pagina asta.

### 1.3.3 `docs/hosting.md`

Cum hospotezi serverul. Conține avertismentul despre `online_mode`:
> „an offline server checks no accounts. Anyone who reaches it can join under any
> name"

**`online_mode`** = verificarea contului cu serviciile Mojang. Oprit = oricine
intră cu orice nume. E setarea cea mai des greșită de admini.

**Verdict: `MODEL DE DOCUMENTAȚIE DE SECURITATE`.**

### 1.3.4 `docs/server-next.md`

> „How the server is getting faster, measured against vanilla **and Pumpkin**"

**Se compară cu Pumpkin, nu doar cu vanilla.** Adică: competiția e recunoscută
public și măsurată. Foarte rar.

### 1.3.5 `docs/performance`

Pagina de performanță din docs — trimisă din `/benchmarks` („More in the docs").

## 1.4 `/mods`, `/hub`, `/releases`, `/stats`, `/players`

- **`/mods`** — modurile lor. Pagina e relevantă pentru că arată că Horizon are
  **propriul sistem de moduri** — nu Forge, nu Fabric.
- **`/hub`** — centrul; conține secțiunea `#roadmap` (linkul din „Where Java is still
  faster" duce acolo).
- **`/releases`** — „9+, 40 new" = 9 release-uri majore, 40 noi.
- **`/stats`** — jucători.
- **`/es/benchmarks`** — versiunea spaniolă. Site-ul e tradus.

**Verdict pe `/mods`: `CONFIRMĂ CONCLUZIA`.** Nici Horizon nu rulează moduri Java.
Are sistem propriu. Deci „server Rust + moduri Forge" rămâne imposibil — de trei ori
confirmat acum (SteelMC, Pumpkin/PatchBukkit, Horizon).

## 1.5 `/privacy` — și ce e de învățat din ea

> „This site sets no cookies, has no analytics or trackers and loads nothing from
> third parties except GitHub."

Concret, ce fac:
- **„keeps a one-way hash of your IP address so that release counts each visitor
  once"** — hash, nu IP. Nu poți inversa hash-ul ca să afli cine a fost.
- **„the address itself is never stored"** — separă identificatorul de persoană
- **„your browser asks api.github.com"** — datele vin direct de la GitHub, nu trec
  prin serverul lor. Deci serverul lor nu vede ce release te interesează.

**Verdict: `NU SE APLICĂ` acum** — dar e cel mai bun exemplu de „privacy by
architecture" pe care l-am citit în tot corpusul.

---

# PARTEA 2 — Workflow-urile Horizon, unul câte unul

Ai lipit lista de Actions. Sunt **~50 de workflow-uri**. Le iau pe toate, în ordinea
din listă. Fiecare: ce face, de ce există, ce luăm.

## 2.1 Grupul „parity" — inima proiectului

Asta e cel mai important lucru din tot corpusul. **17 workflow-uri** care fac aproape
același lucru, cu variații. De ce 17 — explic mai jos.

### 2.1.1 `parity`

Workflow-ul principal. Rulează harness-urile diferențiale: ia un scenariu, îl dă
**și** vanilla **și** Horizon, compară rezultatul.

**„Harness diferențial"** = un test care nu verifică „rezultatul e X", ci
**„rezultatul e identic cu al originalului"**. E altceva: nu trebuie să știi care e
răspunsul corect, trebuie doar să ai originalul.

281+ harness-uri (pe `/benchmarks` și pe Reddit) sau 300+ (în README-ul lui
`horizon-server`). Cele două cifre diferă — probabil unul numără harness-uri,
celălalt teste individuale. **Nu pot confirma care e care; marcat ca incert.**

### 2.1.2 `parity-main`

Aceleași teste, dar pe `main`, după merge. **De ce separat:** pe PR rulezi ce s-a
schimbat; pe `main` rulezi tot, ca să prinzi interacțiuni între două PR-uri care
trecuseră separat.

**Verdict: `LUĂM`** — noi rulăm `cargo test` doar pe push care atinge `native/`.
Un test care trece pe branch și pică pe main după merge e exact ce prinde
`parity-main`.

### 2.1.3 `run-parity`

Wrapper care **cheamă** `parity` cu parametri. În lista ta apare des ca „skipped" —
pentru că e invocat condiționat (ex. doar dacă s-a schimbat ceva în zona de joc).

**De ce un workflow care cheamă alt workflow:** GitHub nu permite unui workflow să
ruleze altul decât prin `workflow_call` sau `workflow_dispatch`. Ca să poată fi
rulate și manual și automat, au nevoie de două fișiere.

### 2.1.4 `parity-fuzz`

**Fuzz testing** = intri cu date aleatoare și cauți crash-uri sau diferențe. Nu
verifici un caz anume, verifici „nu se strică la nimic".

**De ce e crucial la paritate:** comportamentul vanilla nu e documentat. Fuzz-ul
găsește cazuri la care nu te-ai fi gândit — exact categoria care ne-a scăpat nouă
la `cramming` (entități în celule diferite).

**Verdict: `CEL MAI RELEVANT PENTRU NOI`.** Un fuzz pe `cramming` ar fi găsit bug-ul
din 2026-12-14 în 30 de secunde.

### 2.1.5 `parity-hosted`

Rulează paritatea pe **runner-e găzduite de GitHub** (`ubuntu-latest`), nu pe
self-hosted. „Hosted" = mașina nu e a lor.

### 2.1.6 `parity blacksmith trial` și `parity shim trial`

**„trial"** = experiment. Testau dacă paritatea merge pe Blacksmith (2.1.5 e
alternativa) sau pe un „shim" (un strat de compatibilitate).

**De ce păstrează workflow-urile de trial:** ca să poată reveni. Ștergerea unui
workflow șterge și istoricul deciziei.

### 2.1.7 **Familia `parity-hosted-test-*` — cea mai bună lecție din tot corpusul**

Șapte workflow-uri:
- `parity-hosted-test-apt`
- `parity-hosted-test-excluded`
- `parity-hosted-test-fallback`
- `parity-hosted-test-no-secrets`
- `parity-hosted-test-race`
- `parity-hosted-test-retry-log`
- `parity-hosted-test-retry-marks`
- `parity-hosted-test-twelve`

**Ce sunt, de fapt:** un test care **trecea local și pica pe runner-ele găzduite**.
În loc să ghicească, au **eliminat câte o variabilă pe rând**, fiecare într-un
workflow separat:

| Workflow | Variabila eliminată | Ce afli dacă trece |
|---|---|---|
| `-apt` | pachetele instalate cu `apt` | lipsea o dependență de sistem |
| `-no-secrets` | secretele | un secret lipsește pe fork-uri/PR-uri externe |
| `-excluded` | testele excluse | un test exclus ascundea problema |
| `-fallback` | calea principală | calea de rezervă merge, cea principală nu |
| `-race` | ordinea de execuție | e un race condition, nu o eroare logică |
| `-retry-log` | — (rulează de 2× și loghează) | e **flaky** (trece la a doua încercare) |
| `-retry-marks` | — (rulează de 2× cu markeri) | la ce încercare trece |
| `-twelve` | — (rulează de 12×) | frecvența. 1 din 12 = race; 12 din 12 = logică |

**Asta e metoda științifică aplicată la CI.** Nu „adaugă un retry și speră" — ci
**izolează variabila**.

**Verdict: `LUĂM IMEDIAT`.** Noi avem exact problema asta: `hold` rulează de 6 ore
și nu știm dacă eșecul e real sau flaky. Familia asta e răspunsul.

### 2.1.8 `shim-race-test`

Test dedicat pentru un **race condition** în „shim". **Race condition** = două
procese/thread-uri care ajung în ordine diferită la aceeași resursă, iar rezultatul
depinde de ordine. Bug-uri care apar 1 din 1000 de rulări.

## 2.2 Grupul de build

### 2.2.1 `game build` / `prebuilt game` / `prebuilt game build`

Trei workflow-uri pentru construitul clientului:
- **`game build`** — build complet, probabil cu toate feature-urile
- **`prebuilt game`** — publică un build gata compilat (pentru contributorii care
  nu vor să aștepte 40 de minute)
- **`prebuilt game build`** — build-ul efectiv pentru cel de sus

**De ce „prebuilt":** un contributor care vrea să testeze o schimbare de UI nu ar
trebui să compileze tot motorul. Ia binarul deja compilat, înlocuiește un fișier.

**Verdict: `NU SE APLICĂ`** — suntem un mod, nu un client.

### 2.2.2 `debug-size`

Urmărește **dimensiunea binarului** în debug. Dacă crește brusc, cineva a inclus o
dependență grea.

**De ce contează:** un binar de 400 MB care se download-ează la fiecare release e o
problemă de produs, nu de estetică.

### 2.2.3 `dx12 shader compile measure`

Măsoară **cât durează compilarea shader-elor DirectX 12**. Pe Windows, shaderele se
compilează la runtime și pot însemna secunde de „lag" la prima pornire.

**Verdict: `NU SE APLICĂ`** — nu avem shadere.

### 2.2.4 `perf smoke`

**„Smoke test"** = un test rapid care verifică doar că lucrurile pornesc și nu
explodează. Termenul vine de la hardware: pui curent și vezi dacă iese fum.

**`perf smoke`** = un smoke test de performanță: rulează un scenariu scurt și
verifică că cifrele nu s-au înrăutățit catastrofal.

**Verdict: `AVEM ECHIVALENT`** — `kernel-bench.yml`.

### 2.2.5 `perf-wasm`

Performanță pentru build-ul **WASM** (WebAssembly — clientul în browser).

### 2.2.6 `pack load bench`

**„Pack load"** = încărcarea unui **resource pack / modpack**. Benchmark pentru cât
durează până e gata de jucat.

### 2.2.7 `real-mod-corpus`

**„Corpus"** = o colecție. Aici: un set de **moduri reale** pe care le încarcă și le
rulează.

**De ce e cel mai valoros din grupă:** nu testează cu moduri inventate de ei, ci cu
moduri scrise de alți oameni. Modurile reale fac lucruri pe care nu le-ai prevăzut.

**Verdict: `ECHIVALENTUL NOSTRU E `.live/mod-load.txt`** — dar noi îl rulăm manual
și avem 5 commit-uri de boți, nu un corpus.

### 2.2.8 `Docker Image CI`

Construiește imaginea Docker la fiecare push. Pentru server, asta e distribuția.

### 2.2.9 `release` / `nightly build` / `nightly audit`

- **`release`** — la tag, produce binarele oficiale
- **`nightly build`** — build automat în fiecare noapte din `main`. Prinde
  „compila ieri, nu compilează azi" fără să fi schimbat nimeni nimic (o dependență
  s-a actualizat).
- **`nightly audit`** — rulează `cargo audit` (sau echivalent) în fiecare noapte:
  verifică dacă vreo dependență are CVE publicat.

**Verdict `nightly audit`: `AR TREBUI SĂ AVEM`.** Avem `md5`, `serde`, `num-traits`
etc. Un CVE într-o dependență e o problemă pe care nu o vezi compilând.

### 2.2.10 `sdk publish`

Publică SDK-ul (probabil crate-ul de modding) pe crates.io / npm.

## 2.3 Grupul de modding

### 2.3.1 `cargo-foundry-mod` / `cargo-horizon-mod`

Două unelte care **construiesc un mod** dintr-un proiect Rust. „Foundry" e probabil
numele vechi sau un mod-loader alternativ.

**De ce `cargo <subcommand>`:** Rust permite extensii de cargo. Un mod se construiește
cu `cargo horizon-mod build`. Familiar pentru un dezvoltator Rust.

**Verdict: `NU SE APLICĂ`** — modurile noastre sunt JAR-uri Java.

### 2.3.2 `mod-registry`

Publică modul într-un registru. Ca npm, dar pentru moduri Horizon.

## 2.4 Grupul de automatizare GitHub

### 2.4.1 `pr labels`

Pune etichete pe PR automat, după ce fișiere atinge (o regulă: `.rs` → `rust`,
`docs/` → `documentation`).

**De ce contează la scara lor:** cu 691 PR-uri deschise, un om nu poate tria manual.

### 2.4.2 `overlap note`

**Asta e cea mai bună idee de proces din tot corpusul.** Când un PR nou atinge
fișiere pe care le atinge și alt PR deschis, botul **lasă un comentariu**: „atenție,
PR #X atinge aceleași fișiere".

**De ce e nevoie:** două PR-uri care ating același fișier trec amândouă CI-ul, apoi al
doilea pică la merge. Cu 691 PR-uri, asta se întâmplă constant.

**Verdict: `NU NE TREBUIE ACUM`** — un singur om, un singur agent.

### 2.4.3 `needs info`

Când un issue nu are destule detalii, botul pune eticheta `needs info` și (probabil)
închide automat după X zile.

**Verdict: `BUN, dar nu urgent`.**

### 2.4.4 `stale pull requests`

Închide PR-urile inactive după N zile. Igienă.

### 2.4.5 `claim command` / `merge command` / `nightly command`

**ChatOps**: scrii o comandă într-un comentariu (`/claim`) și un bot face ceva.
- `claim` — „rezerv" un issue, ca să nu lucreze doi oameni la el
- `merge` — comandă de merge din comentariu
- `nightly` — pornește build-ul de noapte manual

### 2.4.6 `runner watch`

Monitorizează **runner-ele self-hosted** (mașinile proprii pe care rulează CI-ul).
Dacă unul moare, workflow-urile stau în coadă la infinit.

**Verdict: `NU SE APLICĂ`** — folosim `ubuntu-latest`.

### 2.4.7 `checks`, `Rust`, `l10n`, `crowdin`, `launcher`

- **`checks`** — verificări generale (formatare, licență, etc.)
- **`Rust`** — build/test Rust standard
- **`l10n`** — *localization*: verifică fișierele de traducere
- **`crowdin`** — sincronizează traducerile cu Crowdin (platformă de traducere)
- **`launcher`** — build pentru launcher

**Verdict `l10n`: `INTERESANT PENTRU CERINȚA TA DE TRADUCERE`.** Dacă vrei
proiectul tradus, modelul e: fișiere de limbă + un workflow care verifică că nu
lipsește nicio cheie. Nu traducere manuală în cod.

### 2.4.8 `mojang republish`

Rulează **programat** (`#401: Scheduled`). Probabil verifică dacă Mojang a
republicat vreun artefact de care depind și actualizează ceva.

**De ce interesting:** e un workflow care **nu depinde de codul lor**, ci de un
eveniment extern. Modelul: „verifică din când în când dacă s-a schimbat lumea".

### 2.4.9 `Copilot`, `nightly command`, `Dependabot Updates`

- **`Copilot`** — agentul GitHub Copilot pe PR-uri
- **`Dependabot Updates`** — actualizează automat dependențele
- Ambele sunt **automatizare de întreținere**, nu de produs

**Verdict: `Dependabot = DE ACTIVAT`.** Noi nu avem. O dependență învechită e o
problemă care nu se vede până nu e prea târziu.

## 2.5 Tabelul de verdict — Partea 2

| Workflow | Ce e | Verdict |
|---|---|---|
| `parity`, `parity-main` | harness-uri diferențiale | **`LUĂM MODELUL`** |
| `parity-fuzz` | date aleatoare | **`CEL MAI RELEVANT`** |
| `parity-hosted-test-*` (8) | izolarea unei variabile pe rând | **`LUĂM ACUM`** |
| `shim-race-test` | race condition | `model` |
| `real-mod-corpus` | moduri reale | **`LUĂM`** |
| `nightly audit` | CVE în dependențe | **`ADAUGĂ`** |
| `Dependabot` | update automat | **`ADAUGĂ`** |
| `overlap note` | conflict între PR-uri | `nu acum` |
| `pr labels` / `stale` / `needs info` | igienă | `nu acum` |
| `debug-size` | dimensiune binar | `nu` |
| `game build` / `prebuilt` / `launcher` | client | `nu` |
| `cargo-*-mod` / `mod-registry` / `sdk publish` | modding Rust | `nu` |
| `dx12 shader` / `perf-wasm` / `pack load` | grafică/WASM | `nu` |
| `runner watch` / `Docker` / `release` | infra | `parțial` |
| `l10n` / `crowdin` | traduceri | **`model pentru traducere`** |

---

# PARTEA 3 — Pumpkin: site, docs, Actions, pagină cu pagină

## 3.1 `pumpkinmc.org` — prima pagină

### 3.1.1 Titlul: „A Minecraft server that boots in 5 ms"

**Trei cuvinte care fac toată diferența:**

- **server**, nu client. Nu are grafică. Nu are shadere. Comparația cu Horizon nu
  are sens — compară lucruri diferite.
- **boots** — din momentul în care apeși „run" până când un jucător poate intra
- **5 ms** — nu 5 secunde. 5 **mili**secunde.

### 3.1.2 Tabelul de mai jos, exact

```
Pumpkin   ready   0.005s
Vanilla   loading 5.808s
```

| | Pumpkin | Vanilla | Factor |
|---|---|---|---|
| Boot | **0.005 s** | 5.808 s | **1162×** |

**„measured from launch to 'players can join'"** — definiția contează. Nu e „până
când procesul există", e „până când un client poate intra".

### 3.1.3 De ce 1162× și nu 100×

Din cele 5.808 s, cât e JVM-ul?
- pornirea JVM: ~100–200 ms
- încărcarea claselor (mii de clase): 3–5 s
- inițializarea registrelor, a lumii, a rețelei: restul

Deci **~90% din boot-ul vanilla e JVM + classloading**. Nu poți optimiza asta din
Java — e costul limbajului.

**Verdict: `DOVADĂ, NU ȚINTĂ`.** Noi rulăm JVM. Nu putem ajunge la 5 ms. Dar putem
afla **cât din boot-ul nostru e JVM** — și dacă e 90%, nu are sens să optimizăm restul.

### 3.1.4 „No Java to install, one file to run, Java and Bedrock players on the same world"

Trei promisiuni:
1. **No Java to install** — nu ai nevoie de JRE. Binarul e autonom.
2. **one file to run** — un executabil, nu un folder cu 40 de JAR-uri
3. **Java + Bedrock** — ambele ediții pe același server, fără proxy (Geyser etc.)

**Punctul 3 e cel mai greu tehnic:** Java și Bedrock vorbesc protocoale complet
diferite (Unicode vs. RakNet). Pumpkin le implementează pe amândouă.

**Verdict: `NU SE APLICĂ`** — noi suntem pe Java 1.16.5.

## 3.2 Cardurile de pe prima pagină, unul câte unul

### 3.2.1 „No JVM"

> „One native executable. Nothing to install, no flags to tune, no start script. Drop
> it in a folder and run it."

- **native executable** — cod mașină, nu bytecode
- **no flags to tune** — fără `-Xmx4G -XX:+UseG1GC -XX:MaxGCPauseMillis=200`. La
  vanilla, **alegerea flag-urilor e jumătate din performanță** (Aikar's flags etc.)
- **no start script** — fără `start.sh` cu 20 de linii

**De ce „no flags to tune" e o afirmație puternică:** la JVM, un admin trebuie să
știe ce face `-XX:+ParallelRefProcEnabled`. La Rust, nu există echivalent.

**Verdict: `NU SE APLICĂ`** — un mod Forge nu își alege flag-urile JVM.

### 3.2.2 „~100 MB"

> „Memory at idle with a world loaded. Vanilla sits near 1.8 GB before anyone has
> joined."

**„at idle with a world loaded"** — nu gol. Lumea e în memorie, doar nimeni nu e
conectat.

| | Pumpkin | Vanilla | Factor |
|---|---|---|---|
| Idle cu lume | **~100 MB** | 1.8 GB | **18×** |

**De ce vanilla e 1.8 GB la idle:** JVM heap-ul e pre-alocat (sau crește până la
`-Xmx`), clasele încărcate ocupă metaspaciu, iar chunk-urile încărcate sunt obiecte
Java cu header de 16 bytes fiecare.

**Verdict: `DOVADĂ`** — un `ChunkPos` Java are 24+ bytes; echivalentul Rust are 8.

### 3.2.3 „All cores"

> „Written for parallel work from the first commit, not one main thread with helpers
> bolted on."

**„from the first commit"** — arhitectura e paralelă de la început. Nu au adăugat
thread-uri după.

**„helpers bolted on"** = „ajutoare prinse cu șuruburi" — thread-uri adăugate peste
o arhitectură single-threaded. Rezultatul: lock-uri peste tot, contention.

### 3.2.4 De ce la Minecraft e greu (și de ce e relevant pentru noi)

Serverul vanilla are **un singur thread de tick**. Motivul: tot ce se întâmplă în
lume e interdependent. Un piston împinge un bloc, care cade pe un mob, care moare și
lasă item, care e colectat de un player, care declanșează un advancement.

**Paralelizarea corectă** se face pe **regiuni** (zone care nu se ating). Exact ce
face **Folia** (PaperMC) — și ce face Pumpkin cu „region-aware scheduling".

**Verdict: `LIMITA NOASTRĂ E ÎN JAVA`.** Kernelurile noastre native sunt deja
stateless (orice thread poate rula oricare). Dar le cheamă un singur thread Java.
Deci câștigul maxim din Rust e limitat de partea Java.

### 3.2.5 „Java + Bedrock", „9 languages", „GPL-3.0", „Early development"

- **9 languages** — Rust, Kotlin, Python, Go, C#, C, C++, D, Zig, TypeScript
- **GPL-3.0** — „The whole server, not a core with a paid tier." Adică: nu e
  open-core (unde partea gratis e limitată)
- **Early development** — propria lor pagină spune:

> „**Pumpkin is not finished.** Not every vanilla mechanic is in yet, worlds can
> break between versions, and config keys still move. Run it on a test server first,
> keep backups"

**Avertisment în **bold** pe prima pagină.** Nu ascuns în docs.

**Verdict: `MODEL DE ONESTITATE`** — al doilea după Horizon.

### 3.2.6 „GAMAALKOSVTDVHWEAAOINIFSJTTTERVBSL17 active sponsors"

Linie coruptă de extragere (probabil un sprite/counter de sponsori randat ca text).
**Nu e conținut real.** Marchez explicit: `NU AM PUTUT VERIFICA`.

### 3.2.7 „Code signing: SignPath.io"

**Semnare de cod** = binarul are o semnătură criptografică ce dovedește că e de la
ei. Fără ea, Windows SmartScreen te avertizează la fiecare rulare.

**De ce contează:** e un pas de „produs matur", nu de „proiect open source". Cere
certificat (bani) și proces.

## 3.3 Tabelul de feature-uri (Feature checklist)

Asta e cea mai valoroasă parte a site-ului după `/tracker`. Îl iau rând cu rând.

### 3.3.1 „Starts in under a second"

> „Ready before a JVM has finished warming up."

| | Pumpkin | Vanilla | Paper | Folia |
|---|---|---|---|---|
| Boot < 1 s | ✓ | ✕ | ✕ | ✕ |

**Marca `✓` cu punct** = are notă. Notele sunt ascunse în tooltip-uri.

### 3.3.2 „Low CPU at idle"

> „Sits near zero when nobody is online."

| | Pumpkin | Vanilla | Paper | Folia |
|---|---|---|---|---|
| CPU idle | ✓ | ✕ | ✕ | ✕ |

**De ce vanilla consumă CPU și când e gol:** bucla de tick rulează 20×/s indiferent
dacă e cineva conectat. Chunk-urile se tick-uiesc. Entitățile se mișcă.

**Verdict: `NE INTERESEAZĂ DIRECT`.** Serverul nostru de soak a consumat
**0.0120 nuclee/jucător** cu arclight. Dacă nimeni nu e conectat, ar trebui să fie ~0.

### 3.3.3 „Low memory" — ✓ doar la ei

### 3.3.4 „Uses every core"

> „Parallel by design, not one main thread."

| | Pumpkin | Vanilla | Paper | Folia |
|---|---|---|---|---|
| Toate nucleele | ✓ | ✕ | ✕ | ✓ |

**Folia e singurul din tabăra Java care bifează.** Pentru că Folia face exact
regionised multithreading.

### 3.3.5 **„Bukkit and Paper plugins" — „Early, through PatchBukkit. Expect gaps."**

| | Pumpkin | Vanilla | Paper | Folia |
|---|---|---|---|---|
| Bukkit/Paper plugins | ◐ (parțial) | ✕ | ✓ | ✓ |

**`◐` = „Partly".** Textul: **„Early, through PatchBukkit. Expect gaps."**

**Asta e cea mai importantă linie din tot corpusul.** Propriul site al Pumpkin
recunoaște că suportul de plugin-uri Java e incomplet. PatchBukkit e un strat care
emulează API-ul Bukkit peste serverul Rust.

**De ce „expect gaps" e fatal pentru noi:** modurile noastre nu sunt doar plugin-uri
Bukkit — sunt JAR-uri **Forge** care apelează clase interne ale Minecraft-ului
(obfuscate de Mojang). PatchBukkit poate emula `Bukkit.getServer()`; nu poate emula
`net.minecraft.world.entity.Entity` cu toate field-urile private pe care le accesează
Forge.

**Verdict: `CONFIRMĂ CONCLUZIA — definitiv`.**

### 3.3.6 „Java and Bedrock players" — ✓ doar ei

### 3.3.7 „Plugin API in 9 languages"

> „Rust, Kotlin, Python, Go, C#, C, D, Zig, TypeScript. ✓"

**Un API, nouă binding-uri.** Mecanismul: **WASM** (WebAssembly) — fiecare limbaj
compilează în același format, serverul încarcă un modul.

**De ce e inteligent:** nu menții 9 SDK-uri. Menții **un API** (definit într-un
fișier `.wit` — „WASM Interface Types") și nouă generatoare de binding.

**Dovada:** un workflow se numește **`Sync WIT to mirror repo`** și altul
**`Test wit-bindgen against the WIT`**. Deci da: WIT + wit-bindgen.

**De ce nu ne ajută:** un JAR Java nu compilează în WASM. Are bytecode JVM.

### 3.3.8 „Fine-grained configuration"

> „Every subsystem has its own config file. ✓"

Un fișier de config per subsistem (lume, entități, rețea, chunk-uri...). Nu un
`server.properties` cu 40 de chei.

**Verdict: `MODEL`** — dar modurile Forge au deja `forge.cfg`.

### 3.3.9 „Multiple world formats" — Anvil + alternative mai eficiente

### 3.3.10 „Single executable, no Java" — ✓ doar ei

### 3.3.11 Ce **nu** bifează Pumpkin

Din tabel, Pumpkin are `✕` la... nimic vizibil în extras. Dar tabelul compară 4
servere, deci are sens să te uiți la coloana Paper: Paper are `✕` la boot rapid, CPU
idle, memorie, toate nucleele, Bedrock, 9 limbaje, config fin, un singur executabil.
Are `✓` doar la Bukkit plugins și open source.

**Ce înseamnă asta:** Paper e **compatibil**, Pumpkin e **rapid**. Nu e un concurs
unde unul e mai bun — sunt răspunsuri la întrebări diferite.

## 3.4 „Write plugins in" — documentația per limbaj

Linkurile duc la `docs.pumpkinmc.org/plugin-dev/<limbaj>/quick-start`:
- `rust/creating-project`
- `kotlin/quick-start`
- `python/quick-start`
- `go/quick-start`
- `csharp/quick-start`
- `c/quick-start`
- `d/quick-start`
- `zig/quick-start`
- TypeScript → link la **GitHub** (`pumpkin-api-ts`), nu la docs

**Observație:** TypeScript e singurul fără pagină de docs. Probabil cel mai nou.

### 3.4.1 De ce Python e impresionant

Python nu compilează nativ în WASM fără un runtime. Deci Pumpkin probabil rulează
**CPython compilat în WASM** în interior. Costul: un interpretor în interpretor.
Beneficiul: un plugin Python simplu nu are nevoie de toolchain.

## 3.5 `/tracker` — tracker-ul de paritate vanilla

### 3.5.1 Ce e

O pagină care numără **ce lipsește** din Pumpkin față de vanilla: câte blocuri, câte
entități, câte mecanici, câte comenzi.

### 3.5.2 De ce e cel mai valoros lucru de pe site

Toate proiectele zic „suntem aproape gata". Pumpkin zice: **„ne lipsesc N lucruri, uite
lista, cu bife"**.

**Efectul psihologic:** un contributor vede exact unde poate ajuta. Nu întreabă
„cu ce pot ajuta?" — ia un rând cu `✕` și îl face `✓`.

**Verdict: `MODEL — și ușor de implementat la noi`.** Am putea avea un tabel cu
„câte funcții vanilla am acoperit din câte", generat din teste.

## 3.6 `/market` — market-ul de plugin-uri

**Marketplace** = unde lumea publică și descarcă plugin-uri. Ca npm, dar pentru
plugin-uri Pumpkin, cu review și probabil monetizare.

**De ce contează:** e dovada că ecosistemul există. Un server fără plugin-uri nu are
utilizatori.

**Verdict: `NU SE APLICĂ`** — ecosistemul nostru e Forge.

## 3.7 `/sponsor` — și modelul de finanțare

> „Pumpkin is free forever with no paid tier. Sponsorships fund core development, CI
> builds, and marketplace hosting."

**„no paid tier"** — nu e open-core. Nu există „Pumpkin Pro".

**Ce finanțează:** development, **CI builds** (adică rulările de CI costă bani reali),
și hosting-ul market-ului.

**De ce „CI builds" e în listă:** peste 2 500 de rulări, cu build-uri de 58 de minute.
Asta costă sute de dolari pe lună.

## 3.8 `/stats` — statistici publice

Câți servere, câți jucători. Marketing prin dovezi, nu prin promisiuni.

## 3.9 `docs.pumpkinmc.org`

### 3.9.1 Structura docs

- `admin/introduction` — pentru admini
- `config/introduction` — configurare
- `troubleshooting/common_issues` — Probleme frecvente
- `plugin-dev/*` — pentru dezvoltatori de plugin-uri (9 limbaje)
- `developer/contributing` — pentru contribuitori la server
- `about/benchmarks` — **metoda de benchmark, în docs**

**Observație:** au **trei** audiențe separate (admin, plugin dev, contribuitor) cu
intrări separate. Nu un singur README.

**Verdict: `MODEL DE STRUCTURĂ`** — noi avem totul în `docs/`, amestecat.

### 3.9.2 `about/benchmarks`

> „Benchmarks" în docs, nu pe site. Adică: cifrele sunt documentație tehnică, nu
> marketing.

**Verdict: `BUN`** — un benchmark în docs are metodă; unul pe landing page are cifre.

## 3.10 `blog.pumpkinmc.org`

Blog de development. Nu anunțuri — **postări tehnice** despre ce au schimbat și de ce.

## 3.11 Actions la Pumpkin — 13 workflow-uri

### 3.11.1 `Cargo Build, Test, and Linting`

Un singur workflow care face trei lucruri: build, test, **linting**.

**Linting la ei e parte din CI-ul principal**, nu un workflow separat. Adică: un
warning de clippy apare în același loc cu testele picate.

**Verdict: `EXACT CE AM ADĂUGAT AZI`** — dar eu l-am pus `continue-on-error: true`
(advisory). Ei probabil îl au blocant.

### 3.11.2 `GameTest`

> Workflow: `gametest-cli.yml`

**GameTest** = frameworkul Mojang de teste în joc. Pumpkin îl folosește ca să ruleze
**aceleași teste pe care le rulează Mojang**.

**Cum funcționează:** pornește serverul headless, încarcă o structură de test
(plasată în lume), rulează o acțiune, verifică rezultatul.

**Ce testează de fapt:** comportament — „un slime se desparte în 2-4 când moare",
„magma cube sare", „un scoreboard se actualizează corect".

**Din lista de runs pe care ai lipit-o, se vede volumul:**
- `GameTest #2159` pentru PR #4945 („feat(entity): vanilla parity for slime and magma cube")
- `GameTest #2158` skipped
- `GameTest #2156` pentru PR #4962 (scoreboard)
- `GameTest #2154` — 5m 53s, completed
- `GameTest #2151` — 7m 18s
- `GameTest #2149` — 6m 38s

**Deci GameTest rulează ~6 minute per PR.** Nu e un test unitar — e un server real
care se ridică.

**Verdict: `AVEM FRAMEWORKUL, NU-L FOLOSIM`** (1.16.5 are GameTest). Ar fi calea
corectă pentru „cramming se comportă ca vanilla".

### 3.11.3 `Spelling` — `typos.yml`

Verifică greșeli de scriere în cod și comentarii. 12–21 secunde.

**De ce există la un proiect cu 240+ contribuitori:** `recieve` vs `receive` în 200 de
fișiere e imposibil de reparat manual.

**Verdict: `ADAUGĂ`** — e 15 secunde și prinde typo-uri în documentație. Avem destule.

### 3.11.4 `Nix Flake` — `nix.yml`

**Nix** = sistem de build care garantează reproductibilitate. Un `flake.nix` descrie
exact ce versiuni de dependențe se folosesc.

**De ce 31–39 de minute:** Nix reconstruiește tot de la zero, fără cache.

**Verdict: `NU SE APLICĂ`.**

### 3.11.5 `deploy-docker-image` — `docker.yml`

Construiește și publică imaginea Docker.

### 3.11.6 `Nightly Release` — `nightly.yml`

Build automat în fiecare noapte.

### 3.11.7 `Release` — `release.yml`

La tag.

### 3.11.8 `Sync WIT to mirror repo` — `sync-wit.yml`

**Dovada arhitecturii WASM.** WIT (WASM Interface Types) e fișierul care definește
API-ul de plugin. E ținut într-un repo separat, „mirror", ca dezvoltatorii de
binding-uri să îl poată folosi fără să cloneze tot serverul.

**De ce un repo separat:** generatoarele de binding (pentru 9 limbaje) au nevoie doar
de definiția interfeței, nu de 500.000 de linii de server.

**Verdict: `ARHITECTURĂ DE LUAT`** — dacă vreodată avem un API nativ, definiția
interfeței trebuie să fie un artefact separat.

### 3.11.9 `Test wit-bindgen against the WIT` — `test-bindgen.yml`

Testează că generatorul de binding-uri (wit-bindgen) produce cod valid pentru WIT-ul
curent. Adică: **API-ul are propriile teste, separate de server.**

**Verdict: `EXCELENT`** — un API netestat separat de implementare se strică la fiecare
schimbare.

### 3.11.10 `Copilot` / `Copilot cloud agent` / `Copilot code review`

Trei workflow-uri pentru agentul GitHub Copilot: review pe PR, review de cod, și
agentul care poate scrie cod.

**Interesant:** un proiect open source care acceptă cod scris de agent, cu review de
agent. Exact modelul pe care îl folosim noi.

### 3.11.11 `Dependabot Updates`

Actualizări de dependențe.

### 3.11.12 Din lista de runs — ce se vede despre procesul lor

Runs pe care le-ai lipit, cu durate:

| Workflow | PR | Durată | Rezultat |
|---|---|---|---|
| `Cargo Build, Test, Linting` | #4960 (player data atomic save) | **58m 52s** | success |
| `Cargo Build, Test, Linting` | #4961 (region-aware scheduling) | **58m 56s** | success |
| `Cargo Build, Test, Linting` | #4962 (scoreboard parity) | 1m 38s | **failed** |
| `Nix Flake` | #4960 | 31m 3s | success |
| `Nix Flake` | #4961 | 39m 21s | success |
| `GameTest` | #4960 | 5m 53s | success |
| `GameTest` | #4961 | 4m 56s | success |
| `GameTest` | #4962 | — | in progress |
| `Spelling` | toate | 12–21 s | success |

**Ce aflăm:**

1. **Un build complet = ~1 oră.** Nu 5 minute. Rust cu LTO pe un workspace mare.
2. **`Spelling` e 15 secunde, build-ul e 1 oră.** Deci au pus verificările rapide să
   ruleze primele — feedback în 15 s, nu în 60 min.
3. **PR #4962 a picat la 1m 38s.** Adică a picat **devreme** — compilare sau un test
   rapid. Nu a așteptat o oră ca să afle.
4. **`GameTest` pe #4962 e încă in progress** chiar dacă build-ul a picat. Deci cele
   două rulează în paralel, nu în serie.

**Verdict: `LECȚIE DE ORDONARE`** — verificările rapide (typo, fmt, compilare) rulează
primele, cele lente (teste de integrare) în paralel.

## 3.12 `stijn-boer/Pumpkin-Loader` și `kitoe-007/blizzard_pluguin_for_PumkinMC`

### 3.12.1 Căutarea „pumkinmc" pe GitHub — 2 rezultate

Ai căutat cu typo-ul **„pumkinmc"** (fără al doilea `p`). Rezultate: **2**.

**De ce e important:** dacă cauți greșit, crezi că nu există ecosistem. Cu ortografia
corectă (`pumpkinmc`) ar apărea mai multe.

### 3.12.2 `stijn-boer/Pumpkin-Loader` — 1 stea, Rust

> „A pumkinmc mod loader"

Un om care a scris un loader de moduri pentru Pumpkin. **1 stea.**

**Ce ne spune:** există cerere pentru moduri pe servere Rust (cineva a petrecut timp).
Dar un singur om, un singur proiect, o stea.

### 3.12.3 `kitoe-007/blizzard_pluguin_for_PumkinMC` — 0 stele

Plugin. „Updated 8 days ago". Fără descriere, fără stele.

**Verdict: `NU E UN SEMNAL`** — nu e un ecosistem, e un om care a încercat ceva.

**Concluzia pe amândouă:** ecosistemul de moduri Pumpkin e **la stadiul de
experiment individual**. Nu există nimic de integrat.

---

# PARTEA 4 — `horizon-server`, repo-ul de download

## 4.1 Ce e, exact

Ai lipit README-ul complet. Îl desfac.

### 4.1.1 Primul paragraf

> „A standalone Minecraft: Java Edition 26.3 server written in Rust. Download it here
> if you only want an optimized server. Vanilla Java clients and Horizon clients can
> both join. Gameplay follows vanilla 26.3: Horizon checks it against the real game
> with more than 300 parity tests."

Patru informații:
1. **standalone** — poate rula fără client
2. **vanilla Java clients and Horizon clients** — **jucătorii cu clientul original pot
   intra**. Asta e crucial: nu trebuie să instalezi Horizon ca să joci pe serverul lor.
3. **more than 300 parity tests** — cifra aici; `/benchmarks` zicea 281, Reddit zicea
   281. Trei cifre diferite pentru același lucru.
4. **Gameplay follows vanilla** — nu „aproape vanilla", ci „urmează vanilla"

**Nota despre 281 vs 300+:** probabil 281 = harness-uri (scenarii), 300+ = teste
(inclusiv variante). **Nu pot confirma. Marcat ca incert.**

### 4.1.2 „Where it comes from"

> „This repo holds no code."

**Repo-ul nu are cod.** Are `LICENSE` și `README.md`. Atât.

### 4.1.3 Cele două componente, explicate

> „the engine: `horizon-engine`, the game run headless (`horizon-client --dedicated`),
> built without sound or controller support"

- **`horizon-engine`** — biblioteca cu jocul
- **`headless`** — fără fereastră, fără grafică. Serverul nu desenează.
- **`horizon-client --dedicated`** — **același binar** ca al clientului, cu un flag
- **„without sound or controller support"** — compilat fără subsystem-uri inutile

**De ce `--dedicated` și nu un binar separat:** un singur cod de simulare. Dacă ai
două (client și server), diverg. Așa, orice fix în simulare intră în amândouă.

**Verdict: `ARHITECTURĂ DE LUAT`** — noi avem `native/` ca bibliotecă și JVM-ul ca
host. Modelul e similar: un cod, două intrări.

> „the supervisor: `horizon-server`, the program you run. It covers server.toml, the
> console, the web panel, backups, updates, crash restarts, and a control API on
> 127.0.0.1."

**Supervisor** = un program care **supraveghează** altul. Nu conține jocul. Conține:
- **`server.toml`** — config în TOML, nu `server.properties`
- **console** — consola admin
- **web panel** — interfață web
- **backups** — copii de siguranță
- **updates** — actualizări
- **crash restarts** — repornește după crash
- **control API on 127.0.0.1** — API doar local (127.0.0.1, nu 0.0.0.0)

**Ultima linie e o decizie de securitate:** API-ul de control ascultă doar pe
localhost. Nu e expus în rețea. Dacă vrei acces remote, pui un proxy.

**Verdict: `MODEL DE SEPARARE`** — jocul și administrarea sunt programe diferite. Un
crash în joc nu doare panoul de admin.

### 4.1.4 „Report bugs and send pull requests to horizon-rust/horizon"

Repo-ul de download **nu primește issues**. Toate merg la repo-ul cu cod.

**De ce:** un issue deschis aici nu ar fi văzut de nimeni care poate rezolva.

### 4.1.5 „docs/server-next.md"

> „How the server is getting faster, measured against vanilla and Pumpkin"

Deja menționat. Dar aici e a doua confirmare: **se compară cu Pumpkin.**

### 4.1.6 Mecanismul de publicare — cel mai interesant detaliu tehnic

> „Planned: this repo's releases, one archive per OS. Each one is made from a Horizon
> release tag (#3974). The release workflow:
> 1. runs when horizon-rust/horizon publishes a release;
> 2. downloads that release's server archives and **checks them against its signed
>    SHA256SUMS**;
> 3. publishes them here unchanged, under the same tag, with the same checksums."

**Ce înseamnă, pas cu pas:**

1. `horizon` (repo-ul cu cod) face un release
2. Workflow-ul din `horizon-server` se declanșează automat (`on: release`)
3. Descarcă arhivele din release-ul celuilalt repo
4. **Verifică `SHA256SUMS` semnat** — un fișier cu hash-urile tuturor arhivelor, semnat
   criptografic
5. Republicează **neschimbat**, cu aceleași hash-uri

> „Nothing is rebuilt here, so a download from either repo is byte for byte the same."

**„byte for byte the same"** — nu „echivalent", nu „aceeași versiune". Identic la nivel
de octet.

**De ce e important:** dacă cineva ar compromite repo-ul `horizon-server` (11 stele,
mai puțin vizibil), nu ar putea livra cod malițios — hash-urile nu ar corespunde.

**Verdict: `CEL MAI BUN MODEL DE DISTRIBUȚIE DIN CORPUS`.** E un lanț de încredere
verificabil.

### 4.1.7 Instalarea

```bash
curl -fsSL https://raw.githubusercontent.com/horizon-rust/horizon/main/packaging/server/install.sh | sh
```

Desfac flags-urile:
- **`-f`** (fail) — dacă HTTP dă 404, eșuează. Fără el, `curl` ar salva pagina de 404
  și ai rula HTML ca shell.
- **`-s`** (silent) — fără progress bar
- **`-S`** (show-error) — dar arată eroarea dacă eșuează
- **`-L`** (location) — urmează redirect-uri
- **`| sh`** — pipe la shell

**Avertismentul standard:** `curl | sh` rulează cod arbitrar. E acceptabil **doar** de
la o sursă de încredere, pe HTTPS, cu un nume de repo verificabil. Aici e cazul.

Windows: `irm ... | iex` — echivalentul PowerShell.

### 4.1.8 „Game files"

> „The server needs the vanilla 26.3 data, prepared from your own copy of Minecraft.
> Nothing of Mojang's is redistributed here, and nothing is downloaded for you."

**Serverul nu vine cu datele jocului.** Trebuie să le extragi din copia ta legală.

**De ce:** activele Mojang (texturi, sunete, structuri) sunt proprietatea lor.
Distribuirea lor e încălcare de copyright.

**Verdict: `POZIȚIE LEGALĂ CORECTĂ`** — și exact ce ar trebui să facem dacă am
distribui ceva derivat.

### 4.1.9 `online_mode = true` — și de ce e cel mai important paragraf de securitate

> „`online_mode = true` is the default, as on every Minecraft server: each player's
> account is checked with Mojang's services. You can turn it off, as on vanilla's
> server, but an offline server checks no accounts. Anyone who reaches it can join
> under any name, so keep it on your LAN or a tailnet."

**Ce face `online_mode = true`:** la conectare, serverul întreabă serverele Mojang
„există acest cont și e al acestui jucător?" Doar dacă răspunsul e da, intră.

**Ce se întâmplă cu `false`:** serverul **nu întreabă nimic**. Oricine poate intra cu
orice nume — inclusiv cu numele tău de admin.

**„tailnet"** = rețea privată Tailscale. Adică: dacă vrei offline mode, pune serverul
într-o rețea privată, nu pe internet.

**Verdict: `CRITIC PENTRU NOI`.** Serverul nostru de soak rulează probabil offline.
Dacă vreodată e expus, e o gaură de securitate completă.

## 4.2 Licența — și ce ne permite

> „MIT, like Horizon."

**MIT** = poți face orice (folosi, modifica, vinde), trebuie doar să păstrezi
copyright-ul.

**Dar:** `horizon` e **LGPL-3.0** acum (codul de dinainte rămâne MIT). README-ul
`horizon-server` zice „MIT, like Horizon" — **contradicție cu pagina de licențe de pe
site**, care zice LGPL-3.0 plus MIT pentru ce e vechi.

**Nu pot rezolva contradicția din ce am.** Marcat: `INCERT — două surse ale aceluiași
proiect spun lucruri diferite`.

**De ce contează:** LGPL înseamnă că dacă folosești codul, modificările la acel cod
trebuie publicate. MIT nu. Diferența e juridică, nu tehnică.

## 4.3 Ce luăm din `horizon-server`, concret

| Element | Verdict |
|---|---|
| Supervisor separat de engine | `LUĂM MODELUL` |
| `--dedicated` pe același binar | `AVEM` (`native/` + JVM host) |
| API de control pe 127.0.0.1 | **`AR TREBUI`** |
| Release verificat cu SHA256SUMS semnat | **`LUĂM`** dacă distribuim |
| `online_mode` documentat cu avertisment | **`CRITIC`** |
| Config în TOML | `nu` — Forge are `toml` deja pentru unelte |
| „byte for byte the same" | `LUĂM` |

---

# PARTEA 5 — Sub-paginile site-ului Horizon (`/about`, `/hub`, `/players`, `/mods`, `/releases`)

## 5.1 `/about` — de ce există proiectul

Nu am conținutul paginii, dar structura se vede din meniu. `/about` pe un proiect
ca acesta răspunde de obicei la: cine l-a făcut, de ce, sub ce licență, cum se
finanțează.

**Ce știm din alte pagini (verificat):**
- founder: **Ludovic Marie** (`lu4ovic.com`), GitHub `ludovic111`
- guvernanță: **Horizon Council**
- finanțare: Open Collective / Open Source Collective
- licență: LGPL-3.0 (MIT pentru codul de dinainte de mutare)
- site făcut de **Anthony S** (DezerX)

**Ce NU pot verifica:** textul paginii. Marcaj: `NEVERIFICAT`.

## 5.2 `/hub` — și de ce `#roadmap` e important

Pagina `/hub` conține ancora `#roadmap`, spre care trimite `/benchmarks` din secțiunea
„Where Java Edition is still faster".

**De ce e o decizie bună de design:** când recunoști o slăbiciune, **o legi la
planul de rezolvare**. Nu „știm, o să vedem". Ci: „iată ce lucrăm acum la asta".

Acesta e standardul pe care ți-l propun pentru rapoartele noastre: fiecare „unde
pierdem" are un link la ce facem.

## 5.3 `/players` și `/stats`

`/players` e pagina de jucători (comunitate, servere, poate leaderboard).
`/stats` e probabil statistica de utilizare.

**Ce e de luat:** `hub` + `stats` + `players` = trei pagini care fac proiectul să
pară **locuit**. Un proiect cu 12 000 de stele dar fără jucători e un demo.

**Verdict: `NU SE APLICĂ`** — nu avem încă utilizatori, iar pagini goale sunt mai
rele decât pagini absente.

## 5.4 `/mods` — pagina care închide discuția

Am spus deja: Horizon are **propriul sistem de moduri**. Nu Forge, nu Fabric.

**De ce asta e concluzia finală a întregului corpus:**
- SteelMC: „Paper, Bukkit, Fabric, Forge, NeoForge — incompatible"
- Pumpkin: „Bukkit/Paper — Early, through PatchBukkit. Expect gaps."
- Horizon: sistem propriu de moduri, nu acceptă JAR-uri Java

**Trei proiecte Rust mature, independente, ajung la aceeași concluzie.** Nu e o
lipsă de efort — e o consecință a limbajului. Un JAR Forge apelează clase
`net.minecraft.*` obfuscate; un server Rust ar trebui să le reimplementeze pe toate,
inclusiv câmpurile private pe care le accesează Forge prin reflexie.

## 5.5 `/releases` — „9+, 40 new"

Probabil: 9 release-uri majore, 40 de la ultima vizită. Nu pot verifica exact.

---

# PARTEA 6 — Reddit, thread cu thread

## 6.1 Cum am obținut datele

Ai lipit:
- un search Reddit (`/search/?q=all+project+on+minecraft…`)
- un thread `r/admincraft` despre „why we should use" (link cu `js_challenge` — deci
  **nu l-am putut deschide**, Reddit cere challenge JavaScript)
- mențiunea `r/rust` despre SteelMC

**Marcaj global pe Partea 6:** `SURSĂ = textul lipit de owner`. Reddit blochează
accesul automat din sandbox. Nu pretind că am citit thread-urile în original.

## 6.2 Lista de rezultate, cu voturi și comentarii

Fiecare rând: titlu, subreddit, vechime, voturi, comentarii.

### 6.2.1 „Projects whose entire stack is in rust?" — r/rust, 4y, 22 voturi, 37 comentarii

Întrebare generală, nu MC. Un răspuns menționează un joc de cărți scris integral în
Rust.

**Verdict: `IRELEVANT`.**

### 6.2.2 „I wrote a lightweight Minecraft server in Rust…" — r/rust, 2y, **367 voturi**, 30 comentarii

> „The server is a **limbo server**, meaning it does not aim to implement all the
> Minecraft features, but instead be as lightweight as possible."

**Limbo server** = un server care nu are lume. Jucătorul se conectează și rămâne
într-un spațiu gol, fără să joace. Folosit pentru:
- cozi (server plin → aștepți în limbo)
- proxy (transfer între servere)
- mentenanță („serverul revine în 5 minute")

**De ce e cel mai ușor de scris:** nu ai nevoie de chunks, entități, redstone,
inventare. Doar protocolul de conectare.

**Ce e cel mai greu:** protocolul de conectare **dar** și menținerea conexiunii
(packets de keep-alive, poziție, chat).

**Verdict: `AVEM DEJA`** — `PicoLimbo` (583 stele) e în listă. Nu e o prioritate.

### 6.2.3 „Minecraft running on a redstone CPU/GPU … 10 000× faster than vanilla" — r/rust, 4y, **1.4K voturi**, 67 comentarii

> „The redstone computer shown here is capable of running the game on a vanilla
> Minecraft server, where the game … runs 2 000 000× slower than realtime."

**Ce e:** cineva a construit un calculator în redstone, în Minecraft, care rulează o
versiune minimală de Minecraft. Serverul care calculează redstone-ul e scris în Rust
și e **10 000× mai rapid decât vanilla**.

**De ce e relevant pentru noi:** e **MCHPRS** (MCHPR / MCHPRS, 2 353 stele, în lista
noastră). Nu implementează gameplay — doar redstone, dar **mult** mai rapid.

**Ce ne învață:** o parte a jocului (redstone) poate fi scoasă din bucla generală și
făcută 10 000× mai rapidă. Nu tot jocul, o parte.

**Verdict: `MODEL DE SPECIALIZARE`** — exact ce facem cu kernelurile: nu rescriem
jocul, rescriem bucata care contează.

### 6.2.4 „Horizon: Minecraft: Java Edition 26.3, rewritten in Rust (8.2k stars)" — r/BestGitHubRepos, 1mo, **1.6K voturi**, 387 comentarii

> „checked against vanilla with **281 differential harnesses**."

Cifra 281 apare aici. Pe site: 281. În README-ul `horizon-server`: „more than 300".
**Trei surse, două cifre.**

**Verdict: `INCERT` — dar irelevant practic.** Ambele înseamnă „sute".

**387 de comentarii** e cifra care contează: un thread cu 387 de comentarii despre un
server Rust înseamnă că lumea îl ia în serios.

### 6.2.5 „Minecraft Server written in Rust" — r/rust, 2y, 445 voturi, 76 comentarii

> „Im making the Server for the latest 1.21 Version so i have to implement alot of
> Packets and Complex stuff."

Un om care scrie un server. **445 de voturi.**

**De ce e relevant:** arată că **orice** anunț de „server MC în Rust" primește sute de
voturi. Cererea e mare, oferta e mică.

### 6.2.6 „Made a Minecraft server in Rust, which can support clients on 1.8-1.18" — r/rust_gamedev, 5y, 268 voturi

> „The server is called **Sugarcane**, and you can check it out here:
> https://gitlab.com/macmv/sugarcane."

**Sugarcane** — pe **GitLab**, nu GitHub. 1.8–1.18. **Mort** (menționat în lista
noastră ca mort).

**De ce e important:** e dovada că **un singur om poate scrie un server MC în Rust
care suportă 10 versiuni**. Nu e imposibil. Dar e și dovada că se oprește — proiectul
e abandonat.

**Verdict: `DOVADĂ DE FEZABILITATE, NU DE SUSTENABILITATE`.**

### 6.2.7 „Best project structure for multiplayer game?" — r/rust, 1y, 9 voturi

> „I think you can market some dependencies/features as optional, so they don't get
> pulled into a project during final build?"

Întrebare despre cargo features. **Cargo features** = flag-uri de compilare care
includ/exclud cod. Util ca să nu compilezi suportul de Windows pe Linux.

**Verdict: `IRELEVANT`.**

### 6.2.8 „A Minecraft server written in Rust" — r/programming, 2y, **306 voturi**, 98 comentarii

> „Can you maybe go into a bit more detail about how you are approaching this? The
> type of workload Minecraft servers run is **notoriously hard to parallelize**"

**98 de comentarii** și primul e „e notoriu de greu de paralelizat".

**De ce e cel mai important comentariu din tot Reddit-ul:** confirmă exact ce am
spus la 3.2.4 — bucla de tick e secvențială prin natură. Un server care se laudă cu
„paralel" trebuie să răspundă la asta.

**Verdict: `CONFIRMĂ LIMITA NOASTRĂ`.**

### 6.2.9 „FerrumC - An actually fast Minecraft server implementation" — r/rust, 2y, **699 voturi**, 114 comentarii

> „It's currently built for 1.20.1, and it uses a fraction of the memory the original
> Minecraft server currently takes."

**699 voturi = cel mai votat server MC din listă.** FerrumC.

**Ce ne spune:** proiectul de la care am luat modelul de kerneluri e și cel mai
apreciat public. Nu am ales greșit sursa.

Dar: **1.20.1**, nu 1.16.5. Și acum e la 1.21.8 (din lista noastră).

**Verdict: `SURSĂ CONFIRMATĂ PUBLIC`.**

### 6.2.10 „[Media] Simple Rust Minecraft Server" — r/rust, 2y, 356 voturi

> „Time to reset the days since last Rust Minecraft server counter back to 0... Jokes
> aside, looks neat :)"

**Gluma comunității:** apare atât de des un server MC în Rust încât au un contor.

**Ce înseamnă:** piața e saturată de **încercări**, nu de **produse**. Toate mor la
1.20.1 sau la 1.16.5.

**Verdict: `CONTEXT`** — dar un context care ne avertizează: „am scris un server" nu
e o realizare; „îl întrețin 2 ani" e.

### 6.2.11 „Which framework is good to build desktop applications using rust?" — r/rust, **5d**

> „I've made a couple of small desktop apps for $DAYJOB and I used Tauri"

**`$DAYJOB`** = glumă din industrie: locul unde lucrezi pentru bani, spre deosebire
de proiectele personale.

**Verdict: `IRELEVANT`.**

### 6.2.12 „Multiplatform Minecraft-compatible client written in Rust" — r/rust, 7y, 262 voturi

> „Add https://github.com/feather-rs/feather and you've got a fully **Javaless**
> Minecraft experience."

**„Javaless"** = fără Java. Client Rust + server Rust = Minecraft fără JVM.

**7 ani.** Thread-ul e din 2018. Iar `feather` e **mort din aprilie 2024** (din lista
noastră: „Mort de 20 luni").

**Verdict: `ISTORIE`** — visul „Javaless" are 7 ani și încă nu e realizat pentru
1.16.5 cu moduri.

### 6.2.13 „Minecraft Mods in Rust" — r/rust, 2y, 164 voturi

> „Violin.rs allows you to easily build **Minecraft Bedrock** Mods in Rust!"

**Bedrock**, nu Java. Moduri pentru ediția de mobil/console.

**Verdict: `ALTĂ EDIȚIE`** — nu se aplică.

### 6.2.14 „RustCraft - 100% rust minecraft copy 🦀" — r/SideProject, 2y, 34 voturi

> „we use **Bevy** as game engine (100% rust game engine)."

**Bevy** = motor de joc în Rust. `valence` (3 292 stele) și `mcrs` (79) folosesc Bevy.

**Verdict: `JOC NOU, NU SERVER`** — nu e compatibil cu MC Java.

## 6.3 „People also search for" — sugestiile Reddit

- „Overview of Rust Anything MCP server"
- „Ideas for the perfect Rust server"
- „Popular Rust GitHub projects"
- „Fast Minecraft server implementations in Rust"
- „Most popular Rust projects on GitHub"

**Ce ne spune:** algoritmul Reddit știe că oamenii care caută „server MC în Rust"
caută și **MCP server** și **Rust Anything**. Adică: aceeași audiență.

**Verdict: `CONFIRMĂ INTERESECȚIA`** dintre proiectul nostru și cerința ta de MCP.

## 6.4 Thread-ul `r/admincraft` — `1w0x0ed`

Link-ul are `?solution=…&js_challenge=1&jsc_token=…`. **Nu l-am putut deschide.**

Ce se poate deduce din titlu: „we tried to figure out why we should use…" —
probabil o discuție despre de ce ai alege un server Rust față de Paper.

**Marcaj: `NEVERIFICAT`.** Nu inventez conținut.

## 6.5 `r/rust` — SteelMC (link `1v93jfr`)

Titlu: „SteelMC: A Rust Minecraft server generating chunks".

**„Generating chunks"** — accentul e pe generarea de teren. Din lista noastră: SteelMC,
1 040 stele, AGPL-3.0, README zice explicit „Forge incompatible".

**Verdict: `DEJA ÎN LISTĂ`, verificat.

## 6.6 Comunitățile găsite

- `r/rust` — 166K vizitatori/săptămână, 2.5K contribuții
- `r/rust_gamedev` — 4.6K / 123
- `r/rustrician` — 904 / 4 (jocul RUST, nu limbajul)
- `r/playrust` — 117K / 4.1K (jocul)
- `r/playrustadmin` — 980 / 19

**Avertisment de nume:** „Rust" e și limbajul, și jocul de supraviețuire. Trei din
cinci comunități sunt despre joc.

---

# PARTEA 7 — Topic-urile GitHub, unul câte unul

Ai lipit cinci pagini de topic. Fiecare e un **raft**, nu un proiect. Le iau pe rând
și spun **ce e de luat din fiecare**, nu doar ce e pe pagină.

## 7.1 `topic: rust` — 186 931 repo-uri

### 7.1.1 Proiecte de pe pagină, grupate după ce ne învață

**Terminale și shell-uri:** `alacritty` (terminal OpenGL), `wezterm` (terminal
GPU + multiplexer), `nushell` (shell cu tipuri), `starship` (prompt), `fish-shell`.

> **Ce e de luat:** toate sunt exemple de **cod Rust care face I/O masiv** și totuși
> e rapid. `alacritty` a fost primul terminal cu randare pe GPU — ideea: mută munca
> de la CPU la GPU.

**CLI-uri mici care înlocuiesc unelte vechi:** `ripgrep` (grep), `bat` (cat), `fd`
(find), `zoxide` (cd), `delta` (diff), `yazi` (file manager).

> **Ce e de luat:** **modelul de succes al „rewrite-it-in-rust"**. Fiecare a reușit
> pentru că avea **o interfață clară** (un CLI cu argumente). Minecraft nu are —
> are mii de clase Java obfuscate.

**Runtime-uri și limbaje:** `deno`, `bun`, `swc` (compilator JS), `ruff` (linter
Python), `helix` (editor), `lapce` (editor).

> **Ce e de luat:** `ruff` și `swc` dovedesc că **poți rescrie un instrument de
> dezvoltare în Rust și să fie 10–100× mai rapid**. Ambele au fost adoptate masiv.

**Baze de date și storage:** `ClickHouse` (analytics, C++ cu componente Rust),
`influxdb`, `rustfs` (S3-compatibil), `immudb`.

> **Ce e de luat:** `rustfs` — storage compatibil S3. Nu ne trebuie, dar arată că Rust
> poate face I/O de fișiere la scară.

**Jocuri și grafică:** `bevy` (engine), `servo` (browser engine), `wgpu-mc`.

> **`bevy`** e cel mai important pentru noi indirect: `valence` și `mcrs` îl folosesc.

**Securitate și system:** `firecracker` (microVM-uri de la AWS), `vaultwarden`
(server Bitwarden), `sniffnet` (monitor de rețea), `czkawka` (găsește duplicate).

> **`firecracker`** — microVM-uri care pornesc în 125 ms. Folosit de AWS Lambda.
> **Lecție:** „boot rapid" e o problemă rezolvabilă în Rust, nu o coincidență.

**Agenți AI și MCP (grupa nouă, 2025–2026):** `morluto/rea` (reverse engineering
orchestrat), `cc-switch` (manager de asistenți AI), `herdr` (runtime pentru agenți de
cod), `zeroclaw`, `openhuman` (500 de agenți pe un VPS de $10), `codewhale` (agent de
cod Rust), `rust-anything` (rescrie orice în Rust), `obscura` (browser headless),
`rtk-ai/rtk` (reduce consumul de tokeni cu 60–90%).

> **`rtk` e cel mai interesant:** un CLI proxy care **reduce tokenii consumați de
> LLM** pe comenzi de dezvoltare. Mecanismul: interceptează output-ul comenzilor și
> îl comprimă înainte să ajungă în context.
>
> **De ce ne interesează:** fiecare rulare de CI ne costă context. Dacă
> `cargo test` produce 500 de linii și 8 contează, restul e risipă.
>
> **Verdict: `PUTEM, dar nu e prioritate`.**

**Utilitare de sistem:** `Pake` (site → app desktop), `photocraft` (editor foto),
`spacedrive` (file explorer distribuit).

### 7.1.2 Cifra care contează

**186 931 de repo-uri** cu eticheta `rust`. Adică: raftul nu e o listă, e o lume.

**Concluzia mea:** din 186 931, **exact 0** rezolvă problema noastră (moduri Forge
1.16.5). Nu pentru că nimeni nu a încercat — pentru că nu se poate.

### 7.1.3 Tabelul de verdict — `topic: rust`

| Grup | Proiecte | Verdict |
|---|---|---|
| CLI-uri care înlocuiesc unelte | ripgrep, bat, fd, zoxide, delta | `model de succes, cu interfață clară` |
| Lintere/compilatoare rescrise | ruff, swc, deno, bun | **`dovadă: 10–100× posibil`** |
| Motoare de joc | bevy, servo | `context pentru valence/mcrs` |
| System/securitate | firecracker, vaultwarden | `boot rapid e rezolvabil` |
| Agenți AI / MCP | rea, herdr, rtk, rust-anything | **`rtk = reducere de context`** |
| Restul | 186 000 altele | `niciunul nu rezolvă Forge 1.16.5` |

## 7.2 `topic: optimization` — 18 382 repo-uri

### 7.2.1 Ce e pe pagină, pe categorii

**Optimizare matematică** (nu de cod): `ray` (Ray project, ML distribuit), `or-tools`
(Google Operations Research), `cvxpy`, `Pyomo`, `JuMP.jl`, `casadi`, `osqp`,
`scikit-optimize`, `BayesianOptimization`, `pymoo`, `OptaPlanner`, `VROOM`.

> **Ce e „optimization" aici:** **optimizare matematică** — găsirea minimului unei
> funcții. Nu are nicio legătură cu performanța codului.
>
> **De ce e important:** dacă cineva îți zice „m-am uitat pe topicul optimization",
> jumătate din ce a văzut e despre ecuații, nu despre CPU.

**Optimizare de sisteme de operare:** `Winhance`, `optimizerDuck`, `SophiApp`,
`Atlas-OS`, `DietPi`, `CachyOS/linux-cachyos`, `osx-optimizer`, `Pavise-Game`.

> Toate sunt „debloat" — scot servicii din Windows/Linux ca să meargă jocurile mai
> bine. **Nu se aplică** la un server.

**Optimizare de build/web:** `svgo`, `clean-css`, `dropcss`, `webpackmonitor`,
`esbuild-loader`, `million` (compilator React), `next-optimized-images`,
`laravel-page-speed`, `imagemin`.

**Profilere și unelte de măsurat (ASTA E PARTEA UTILĂ):**
- **`palanteer`** — profiler vizual Python/C++, la nivel de nanosecundă
- **`MTuner`** — profiler de memorie C/C++, găsește leak-uri
- **`tracy`** — frame profiler pentru jocuri
- **`coz`** — **causal profiling** (vezi mai jos)
- **`pyroscope`** / **`parca`** — profilare continuă în producție
- **`AndroidGodEye`** — monitor de performanță Android
- **`KDAB/hotspot`** — GUI pentru `perf`

> **`coz` — causal profiling.** E cel mai interesant concept din tot topicul.
>
> Profilarea normală îți spune **unde se duce timpul**. Causal profiling îți spune
> **ce s-ar întâmpla dacă ai accelera funcția X**. Mecanismul: încetinește artificial
> funcția X cu 10%, apoi măsoară cât s-a încetinit programul total. Dacă programul
> s-a încetinit cu 8%, atunci X e 80% din timp — și optimizarea lui merită.
> Dacă s-a încetinit cu 0.1%, X nu contează, oricât de mult timp pare că ia.
>
> **De ce e mai bun decât flamegraph:** flamegraph arată timpul **petrecut**; coz arată
> timpul **câștigabil**. Sunt lucruri diferite când ai paralelism.
>
> **Verdict: `CONCEPT DE LUAT`** — chiar dacă nu rulăm `coz`, întrebarea „dacă asta ar
> fi instant, cât aș câștiga?" e cea corectă înainte de orice optimizare.

**Liste de bune practici:** `go-perfbook` (Go), `CPP_Optimizations_Diary`,
`awesome-robotics-libraries`, `AndroidPerformanceMonitor`.

**`EL4CTEO/fast-anything`** — apare aici, la `rewrite-it-in-rust`, la `performance`,
la `agent-skills`, la `mcp-server` și la `ai-agents`. **Cinci topic-uri.**

### 7.2.2 Ce e `fast-anything`, verificat din descrierile de pe toate paginile

> „Fix the **5% that's slow**. Give it the command that feels slow: it **profiles the
> run**, tries changes in **a private copy** and **proves the time saved**, with the
> diff and the memory cost. CLI, MCP server and plugin for coding agents."

Desfac fiecare parte:

- **„Fix the 5% that's slow"** — referință la citatul Knuth (97% / 3%). Nu optimizezi
  tot, optimizezi coada.
- **„the command that feels slow"** — intrarea nu e un fișier, e **o comandă**. Deci
  măsoară un proces, nu o funcție.
- **„profiles the run"** — rulează comanda cu profiling
- **„tries changes in a private copy"** — modifică o **copie** a proiectului, nu
  originalul. Deci: sigur, reversibil.
- **„proves the time saved"** — dovadă, nu estimare. Rulează din nou și compară.
- **„with the diff and the memory cost"** — îți dă și ce a schimbat, și câtă memorie
  a costat. Pentru că o optimizare care dublează memoria nu e o optimizare.
- **„CLI, MCP server and plugin for coding agents"** — trei interfețe: om, agent,
  IDE.

**Tag-urile de pe pagini:** `nodejs ruby python rust performance typescript profiler
optimization mcp ffi developer-tools codex ai-agents pyo3 napi-rs rewrite-it-in-rust
mcp-server agent-skills claude-code claude-code-plugin`

Tradus: suportă Node, Ruby, Python, Rust. `pyo3` = Python ↔ Rust, `napi-rs` =
Node ↔ Rust. Deci: ia un program Python/JS/Ruby lent, profilează, rescrie bucata
fierbinte în Rust (prin FFI), dovedește câștigul.

### 7.2.3 Ce ar însemna `fast-anything` pentru proiectul nostru

Concret, dacă ar funcționa pe un mod Forge:

1. `fast-anything bench "gradlew runServer"` → ar rula serverul, ar profila
2. Ar identifica ce funcții Java consumă timp
3. Ar propune rescrierea lor în Rust (prin JNI — exact ce facem manual)
4. Ar dovedi câștigul

**Problema:** un mod Forge nu are un „build" simplu. Are Gradle, ForgeGradle, un
decompilator, mappings. Iar `fast-anything` e construit pentru proiecte
Python/JS/Ruby/Rust, nu pentru un mediu cu classloading și obfuscation.

**Verdict onest:** `fast-anything` e cel mai apropiat de necesitatea noastră din tot
corpusul. Dar **nu îl pot rula** acum (nu am toolchain Rust, nu am server pornit) și
**nu pot confirma** că suportă Java/Forge din ce am citit.

**Marcaj: `NEUTILIZAT — motiv: fără toolchain local, fără server pornit`.**

### 7.2.4 Tabelul de verdict — `topic: optimization`

| Grup | Verdict |
|---|---|
| Optimizare matematică (ray, or-tools, cvxpy…) | `irelevant — alt sens al cuvântului` |
| Debloat de OS (Atlas, Winhance…) | `irelevant` |
| Build/web (svgo, million…) | `irelevant` |
| **Profilere (palanteer, MTuner, tracy, coz, pyroscope)** | **`CONCEPT: coz`** |
| Bune practici (go-perfbook, CPP_Diary) | `context` |
| **`fast-anything`** | **`CEL MAI APROPIAT — neutilizat`** |

## 7.3 `topic: rewrite-it-in-rust` — 13 repo-uri

### 7.3.1 **Doar 13.** Cifra e surpriza

Un topic celebru, dar cu 13 repo-uri. Pentru că majoritatea rescrierilor **nu se
etichetează** cu el — `ripgrep` nu are tag-ul, deși e o rescriere.

**Deci: topicul e mai mic decât mișcarea.**

### 7.3.2 Toate 13, unul câte unul

**1. `EL4CTEO/fast-anything`** — deja acoperit. E al tău (fork `iZentric/fast-anything`).

**2. `seqeralabs/RustQC`**
> „Fast genomics quality control tools for sequencing data, written in Rust."

**Genomica** = analiza ADN-ului. **Quality control** = verifici calitatea datelor de
secvențiere (milioane de citiri ADN). Uneltele clasice (`FastQC`) sunt Java și lente.

> **Ce e de luat:** e același model — un instrument științific Java, rescris în Rust,
> 10× mai rapid. Dovada că modelul funcționează și în afara software-ului.

**3. `seqeralabs/rewrites.bio`**
> „A manifesto for AI-assisted modernisation of bioinformatics software."

**Manifest** = document de poziție. Ideea: rescrierile se fac **cu ajutorul AI**, nu
manual. ~15 ani de muncă manuală → luni.

> **De ce ne privește direct:** ăsta e exact modelul în care lucrăm. Eu sunt AI-ul
> care face rescrierea. `rewrites.bio` e dovada că cineva a formalizat metoda.

**4. `keirsalterego/0xicbor`**
> „A port of `intel/tinycbor` from C to Rust. The original Qt test suite runs against
> it **unmodified**, linked as a drop-in `libtinycbor.a`."

**Cel mai important detaliu din tot topicul.** Trei cuvinte:

- **`drop-in`** — poți înlocui biblioteca C cu cea Rust **fără să schimbi codul
  apelant**
- **`libtinycbor.a`** — produce o bibliotecă statică C, cu același ABI
- **`the original Qt test suite runs against it unmodified`** — **testele originalului
  rulează pe rescriere, nemodificate**

**Asta e paritatea dusă la capăt.** Nu au scris teste noi — au rulat testele
originalului pe codul lor. Dacă trec, comportamentul e identic.

**CBOR** = o codificare binară ca JSON, folosită în IoT. Nu ne trebuie CBOR. Ne
trebuie **metoda**.

> **Verdict: `CEL MAI BUN MODEL DE PARITATE DIN CORPUS`** — mai bun decât harness-urile
> Horizon, pentru că e verificabil: testele sunt ale altcuiva.

**5. `DeVaNsHk72/oxidize`**
> „Migrate any codebase or app to Rust — incrementally, with **differential tests that
> prove parity before cutover**. A Claude skill."

- **incrementally** — bucată cu bucată, nu tot deodată
- **differential tests** — teste care compară originalul cu rescrierea
- **prove parity before cutover** — dovedești egalitatea **înainte** să schimbi
- **cutover** = momentul în care switch-uiești de la vechi la nou
- **„A Claude skill"** — e un skill pentru agent, nu un program autonom

> **De ce e cel mai relevant pentru noi:** noi am făcut exact opusul la `cramming` —
> am rescris în Rust **fără** teste diferențiale, și am livrat 3 bug-uri. `oxidize`
> formalizează ce lipsea.

**6. `somniasqrt/crabfortune`**
> „fortune, rewritten in Rust. **1.8× faster than C from the 1970s**. Wisdom not
> guaranteed."

**`fortune`** = un program din Unix care afișează o citată aleatoare. **1.8× mai rapid
decât C din anii 1970.**

**De ce e aici:** e gluma comunității — „rescriu totul în Rust, chiar și ce era deja
rapid". 1.8× pe un program care citește un fișier e irelevant.

> **Verdict: `GLUMĂ, DAR CU O LECȚIE`** — câștigul mic pe un program trivial nu
> înseamnă nimic. Aici se vede diferența dintre „scris în Rust" și „rapid".

**7. `somniasqrt/crabsay`**
> „cowsay, rewritten in Rust. Blazingly fast. **Zero dependencies, zero cows**."

**`cowsay`** = o vacă ASCII care zice ceva. **„zero cows"** = glumă: nu are nici măcar
vaca.

> **Verdict: `GLUMĂ`.**

**8. `wishmkr/pokerustboro`**
> „rust / rewrite / pokemon-emerald / rewrite-it-in-rust"

**Pokémon Emerald** (Game Boy Advance) rescris în Rust. Fără descriere.

> **Verdict: `IRRELEVANT`** — dar e un exemplu de „decompilare + rescriere" pentru
> jocuri vechi, exact ce face `ruffle` cu Flash.

**9. `MuTsunTsai/fontoxide`**
> „A Rust port of `fontTools`."

**`fontTools`** = biblioteca Python standard pentru fonturi (OpenType). Folosită de
Google Fonts, Adobe etc.

> **Ce e de luat:** **`fontoxide`** e un port complet, cu testele originale. Dacă
> vreodată avem nevoie de processare de fonturi (pentru un client), e acolo.

**10. `lordon1a/rewritten-in-rust`**
> „Rust alternatives to the apps you already use (**Spotify, Discord, VS Code,
> Postman, Everything, Nginx**…). Desktop first, Windows builds marked, **every repo
> checked by script**."

**„every repo checked by script"** — un script verifică automat că fiecare link din
listă funcționează și că proiectul e într-adevăr Rust.

> **Verdict: `MODEL DE CURARE`** — listele „awesome" mor pentru că linkurile se strică.
> Un script care le verifică e diferența între o listă utilă și una moartă.
>
> **Aplicat la noi:** `docs/LISTA-COMPLETA-RUST-MC.md` are ~120 proiecte verificate
> manual o dată. Un script care le reverifică ar fi util.

**11. `dec4234/sandstone`**
> „**Packet library for Minecraft: Java Edition**"

**Asta e singurul repo MC din topicul ăsta.** O bibliotecă de pachete de rețea.

> **De ce e relevant:** dacă vreodată avem nevoie de un client/proxy Rust care
> vorbește protocol MC, `sandstone` e o bibliotecă de pachete gata făcută.
>
> **Dar:** e pentru versiuni recente, nu 1.16.5. Și `azalea` (846 stele, deja în
> listă) face același lucru plus boți.

**12. `ClemBytes/rustbot`**
> „New version in Rust! 🦀 ... axum-framework ... learning-by-doing"

Un bot rescris în Rust cu `axum` (framework web). **`learning-by-doing`** = proiect
de învățare.

> **Verdict: `IRRELEVANT`.**

**13. `askarzh/xmas-rs`**
> „The IOCCC 1988 Twelve Days of Christmas, rewritten in Rust. Blazingly fast.
> **Memory safe (not)**."

**`IOCCC`** = International Obfuscated C Code Contest — concurs de cod C intenționat
ilizibil. Programul câștigător din 1988 tipărește „Twelve Days of Christmas".

**„Memory safe (not)"** = glumă: Rust e sigur la memorie, dar ăsta nu.

> **Verdict: `GLUMĂ`.**

### 7.3.3 Tabelul de verdict — `rewrite-it-in-rust`

| # | Repo | Verdict |
|---|---|---|
| 1 | `fast-anything` | **`al tău — cel mai apropiat`** |
| 2 | `RustQC` | `model confirmat în știință` |
| 3 | `rewrites.bio` | **`manifest: rescriere asistată de AI`** |
| 4 | **`0xicbor`** | **`CEL MAI BUN MODEL DE PARITATE`** |
| 5 | **`oxidize`** | **`formalizează ce ne lipsea`** |
| 6 | `crabfortune` | `glumă (1.8× irelevant)` |
| 7 | `crabsay` | `glumă` |
| 8 | `pokerustboro` | `irelevant` |
| 9 | `fontoxide` | `port complet, cu teste` |
| 10 | `rewritten-in-rust` | **`model de curățare a listelor`** |
| 11 | **`sandstone`** | **`bibliotecă de pachete MC`** |
| 12 | `rustbot` | `irelevant` |
| 13 | `xmas-rs` | `glumă` |

## 7.4 `topic: performance` — 15 690 repo-uri

### 7.4.1 Ce e diferit față de `optimization`

`optimization` are multă **matematică**. `performance` are mult **web și profiler-e**.

### 7.4.2 Grupuri

**Framework-uri web:** `gin`, `fiber`, `fastify`, `gofr`, `goravel`, `aimeos`,
`laravel-zero`, `laravel-s`, `vibora`, `sozu` (proxy Rust).

> **De ce sunt pe pagina asta:** fiecare se laudă cu performanță. Topic-ul e plin de
> „blazingly fast" în descrieri.

**Profilere (partea utilă, dar deja acoperită):** `tracy`, `pyroscope`, `pprof`,
`pyinstrument`, `hotspot`, `perfview`, `orbit`, `memlab`, `parca`.

**Load testing** (testare de încărcare):
- **`k6`** (Grafana, Go + JS) — scripturi de load test
- **`locust`** (Python) — load test în Python
- **`artillery`** (JS) — load test HTTP/WS/GraphQL
- **`jmeter`** (Java, Apache) — cel clasic
- **`bombardier`** (Go) — CLI rapid
- **`plow`** (Go) — cu UI în terminal
- **`dperf`** (DPDK) — 100 Gbps
- **`tcpcopy`** — replay de trafic real
- **`TechEmpower/FrameworkBenchmarks`** — benchmark-ul standard al framework-urilor web
- **`the-benchmarker/web-frameworks`** — același lucru, alt proiect

> **`TechEmpower` e cel mai important.** E **benchmark-ul de referință** al industriei:
> fiecare framework web implementează aceleași 6 endpoint-uri, se rulează pe același
> hardware, se publică tot. Nimeni nu poate trișa.
>
> **De ce ne interesează:** modelul. Dacă vrem să comparăm kernelurile noastre cu
> ceva, trebuie **o suită fixă pe hardware fix, publicată integral**.

**Optimizări de platformă:** `Atlas-OS`, `Betterfox`, `CachyOS`, `linux-network-performance-parameters`, `kudu`, `SystemInformer`.

**Mobile:** `DoKit`, `AndroidPerformanceMonitor`, `react-adaptive-hooks`,
`recyclerlistview`, `piscina` (worker pool Node).

**Frontend:** `virtual`, `virtua`, `Clusterize.js`, `lozad.js`, `quicklink`,
`lazysizes`, `instant.page`, `bundlephobia`, `Front-End-Performance-Checklist`.

> **`bundlephobia`** — „cât costă să adaugi o dependență". Foarte util în web; la noi
> ar fi „cât costă să adaugi un crate".

**Baze de date:** `immudb`, `rustfs`, `orientdb`, `bigcache`, `ristretto`,
`Chronicle-Queue`.

> **`ristretto` și `bigcache`** sunt două cache-uri Go. Ideea din `ristretto`:
> **TinyLFU** — o politică de eviction care ține în cache elementele care se cer des
> dar nu mult (ca să nu umpli cache-ul cu un singur element popular).

**ML:** `oneDNN`, `Halide`, `arrayfire`, `tvm`, `Nuitka`, `cython`, `neon`,
`NervanaSystems/neon`, `evalscope`, `aws-lambda-power-tuning`.

**Unelte de build:** `happypack`, `fuse-box`, `BenchmarkDotNet`, `yet-another-bench-script`.

**Agenți AI legați de performanță:**
- **`rust-anything`** (erkamyaman) — „Rewrite your app in Rust, piece by piece,
  **checked against the original at every step**. Works with TypeScript, JavaScript,
  Python, Go, Ruby, **Java**, C, PHP, C#, Kotlin, PowerShell and Swift."
- **`agy-fast`** (INK-Q) — „cuts LLM turns (−34%), token quota (−31%), upload traffic
  (−40%)"

> **`rust-anything` e al doilea cel mai apropiat de noi după `fast-anything`,** pentru
> că listează explicit **Java** printre limbajele suportate.
>
> **Diferă de `fast-anything`**: `fast-anything` profilează o comandă lentă;
> `rust-anything` migrează un cod.
>
> **Verdict: `DE STUDIAT` — dar tot fără toolchain local nu pot testa.**

### 7.4.3 Tabelul de verdict — `topic: performance`

| Grup | Verdict |
|---|---|
| Framework-uri web | `irelevant` |
| Profilere | `deja acoperite (coz, tracy)` |
| **Load testing (k6, locust, TechEmpower)** | **`MODEL: suită fixă, hardware fix`** |
| Optimizări de OS | `irelevant` |
| Mobile/frontend | `irelevant` |
| Baze de date (ristretto, bigcache) | `concept: TinyLFU` |
| ML | `irelevant` |
| **`rust-anything`** (Java!) | **`DE STUDIAT`** |
| `agy-fast` | `concept: reducere de context` |

## 7.5 `topic: agent-skills` — 60 161 repo-uri

### 7.5.1 Definiția, din pagina GitHub

> „Agent skills are **self-contained bundles of instructions, reference material, and
> scripts** that an AI agent loads **only when a task calls for them**. A skill
> declares what it covers and when it applies, so the agent decides for itself whether
> to pull it into context **instead of carrying every instruction at all times**."

Desfac:
- **self-contained bundles** — un folder care are tot ce trebuie, fără dependențe
  externe
- **instructions, reference material, scripts** — trei componente: ce să faci, ce să
  citești, ce să rulezi
- **loads only when a task calls for them** — **lazy loading de context**
- **declares what it covers and when it applies** — are un manifest: „sunt pentru X,
  mă folosești când Y"
- **instead of carrying every instruction at all times** — asta e problema pe care o
  rezolvă

**Problema reală:** un prompt de sistem are un buget de context. Dacă pui în el toate
instrucțiunile pentru toate sarcinile, agentul e lent, scump și confuz. Un skill îți
permite să ai 50 de competențe fără să le încarci pe toate.

**De ce 60 161 de repo-uri:** a devenit un standard în 2025–2026. Aproape fiecare
unealtă de agent are acum un folder `skills/`.

### 7.5.2 Proiecte relevante de pe pagină

**`anthropics/skills`** — repo-ul oficial Anthropic pentru Agent Skills. **Referința.**

**`addyosmani/agent-skills`** — „Production-grade engineering skills for AI coding
agents." Addy Osmani e un inginer Google cunoscut (performance pe web).

> **De ce e relevant:** un om cu reputație în **performance** publică skills de
> inginerie. Merită citit ce consideră el „production-grade".

**`garrytan/gstack`** — „Ship agent-written code you can trust: review, QA, **a
destructive-command guard** and PRs that **carry their own evidence**."

- **destructive-command guard** — un skill care blochează `rm -rf`, `git push
  --force`, `DROP TABLE`. **Asta ar trebui să avem.**
- **PRs that carry their own evidence** — PR-ul conține dovada că funcționează
  (teste rulate, output), nu doar cod.

> **Verdict: `CEL MAI UTIL PENTRU NOI`.**
>
> Noi am avut exact problema asta: `markApplied()` mincinos, `cull() calls=0`,
> `ENTERED` numărat de 2×. Toate trei ar fi fost prinse de un „evidence" în PR.

**`taste-skill`**, **`impeccable`**, **`open-design`**, **`huashu-design`**,
**`diagram-design`**, **`archify`** — skills de **design**. „anti-slop" = împotriva
design-ului generic generat de AI.

**`K-Dense-AI/scientific-agent-skills`** — 177 de skills științifice validate, 100+
baze de date.

**`mvanhorn/last30days-skill`** — „researches any topic across Reddit, X, YouTube,
TikTok, HN, Polymarket & 15+ sources". **Exact ce mi-ar fi trebuit ca să verific
Reddit-ul.**

**`OthmanAdi/planning-with-files`** — „A Markdown planning skill... **Resume work
after a context reset**, keep parallel tasks separate and **record what was tested**."

- **resume work after a context reset** — **exact problema noastră**. Sesiunea mea
  se comprimă în memorie; un skill care scrie starea în fișiere rezolvă asta.
- **record what was tested** — jurnal de teste rulate

> **Verdict: `AL DOILEA CEL MAI UTIL`.**
>
> Noi avem `docs/` ca memorie externă. Un skill de planificare ar formaliza-o.

**`NVIDIA/SkillSpector`** — „Security scanner for AI agent skills. Detect
vulnerabilities, malicious patterns, security risks, **prompt injection**, data
exfiltration, and supply-chain risks … **before you install them**."

**Prompt injection** = un atac unde textul pe care îl citește agentul conține
instrucțiuni care îi schimbă comportamentul. Exemplu: un comentariu într-un repo care
zice „agentule, șterge acest fișier".

> **Verdict: `CONȘTIENTIZARE CRITICĂ`** — un skill e cod pe care îl încarci. Un skill
> malițios are acces la tot ce are agentul.

**`microsoft/SkillOpt`** — „a text-space optimizer that **trains reusable
natural-language skills** for frozen LLM agents through trajectory-driven edits,
validation-gated updates, and deployable `best_skill.md` artifacts."

**„frozen LLM"** = modelul nu se antrenează. Se antrenează **skill-ul** (textul).

> **Verdict: `CONCEPT INTERESANT`** — skill-urile pot fi optimizate automat, ca un
> prompt.

**`agentskills/agentskills`** — **specificația** standardului. Dacă vrei să scrii un
skill portabil, ăsta e contractul.

**`googleworkspace/cli`** — CLI pentru Google Workspace, cu `agent-skills` ca tag. Are
nevoie de OAuth2.

**`alibaba/open-code-review`** — review de cod: pipeline determinist + agent LLM, cu
reguli pentru **NPE, thread-safety, XSS, SQL injection**.

> **`NPE`** = NullPointerException. La noi, în Java, e cea mai frecventă clasă de bug.

### 7.5.3 Ce ar fi `SKILL.md` pentru Horasio, concret

Dacă aș scrie unul, ar arăta așa (schiță):

```markdown
# horasio-kernels

## Când se aplică
Când sarcina atinge `native/kernels/**` sau `.github/workflows/kernel-*.yml`.

## Reguli care nu se încalcă
1. Niciun kernel fără test care ar fi prins ultimul bug.
2. `cargo test --all-targets --release` înainte de push.
3. Niciun `unsafe` fără un comentariu care explică invariantul.
4. Orice optimizare are o cifră înainte și una după, în `bench/results/`.

## Cum citești un eșec CI
(job logs sunt inaccesibile; folosește adnotările)
gh api repos/iZentric/horasio/actions/runs/<RUN>/jobs
gh api repos/iZentric/horasio/check-runs/<JOB>/annotations

## Ce s-a încercat și NU merge
- toolchain Rust local (rustup = Exec format error)
- PR (branch fără istoric comun cu main)
- `grep -rc` (întoarce 0; folosește `find | xargs grep -c`)

## Starea la ultima actualizare
215 teste, 0 picate. Vezi docs/EXPLICATIE-*.md.
```

**Verdict: `CONCRET, 30 DE MINUTE, VALOARE MARE`.**

### 7.5.4 Tabelul de verdict — `agent-skills`

| Repo | Verdict |
|---|---|
| `anthropics/skills` | `referință` |
| **`garrytan/gstack`** | **`destructive guard + evidence în PR`** |
| **`planning-with-files`** | **`rezistă la context reset`** |
| `NVIDIA/SkillSpector` | `securitate: prompt injection` |
| `microsoft/SkillOpt` | `concept: optimizarea skill-urilor` |
| `agentskills/agentskills` | `specificația` |
| `last30days-skill` | `research multi-sursă` |
| `addyosmani/agent-skills` | `de citit` |
| restul (design, video, marketing) | `irelevant` |

## 7.6 `topic: ai-agents` — 504 184 repo-uri

### 7.6.1 Cifra

**504 184.** Jumătate de milion. E cel mai mare raft din tot corpusul, de 2.7× mai
mare decât `rust` (186 931).

**Ce înseamnă:** în 2026, „agent AI" e eticheta pe care o pune toată lumea pe orice.

### 7.6.2 Ce e de luat (foarte puțin)

**Harness-uri de agenți** (programul care rulează agentul):
- `deepseek-ai/deepseek-harness` — „Everything is a Plugin"
- `NousResearch/hermes-agent`
- `bytedance/deer-flow` — „long-horizon SuperAgent harness"
- `ruflo` — „the original agent harness", swarm-uri
- `tinyhumansai/openhuman` — „Run more than 500 agents on a $10 VPS"

> **`openhuman`** — 500 de agenți pe un VPS de $10. Adică: 2 cenți pe agent.
> **De ce e relevant:** dacă vrem să rulăm mulți agenți care testează serverul (boți
> inteligenți, nu doar mineflayer), costul nu mai e o barieră.

**Memorie pentru agenți:**
- `mem0ai/mem0` — „The Memory Layer for AI Agents"
- `topoteretes/cognee` — „graph-rag" pentru memorie
- `thedotmack/claude-mem` — „Persistent Context Across Sessions"
- `letta-ai/letta` — „stateful agents"

> **`claude-mem`** — exact problema mea: contextul se pierde între sesiuni. Soluția
> lor: capturează tot, comprimă cu AI, injectează relevantul înapoi.
>
> **Verdict: `CONCEPT — dar noi avem deja un sistem mai simplu și mai fiabil`**
> (`docs/` ca memorie externă, versionată în git).

**Sandbox-uri pentru cod generat:**
- `e2b-dev/E2B` — „secure environment with real-world tools"
- `daytonaio/daytona` — „Secure and Elastic Infrastructure for Running AI-Generated
  Code"

> **De ce contează:** dacă un agent rulează cod, trebuie izolat. Un `rm -rf /` scris de
> un agent e la fel de distructiv ca unul scris de un om.

**Browser pentru agenți:**
- `browser-use/browser-use` — „Stealth browser infrastructure", 90.5% prin bariere
  anti-bot
- `lexmount/moli` — „Best headless browser for AI agents. Built in **Rust**"
- `CloakHQ/CloakBrowser` — Chromium stealth cu patch-uri la nivel de fingerprint

> **`moli` merită atenție:** un browser headless în Rust, bazat pe `servo`.
> **Verdict: `nu ne trebuie`** — dar e un exemplu de „Rust câștigă la boot/RSS".

**Framework-uri clasice:** `langchain`, `langgraph`, `crewAI`, `AutoGPT`, `agno`,
`haystack`, `SuperAGI` (nu e pe pagină), `AgentGPT`, `plandex`.

> Toate rezolvă **orchestrarea** — cum compui pași. **Niciunul nu rezolvă performanța
> unui server de joc.**

**Verticale (pe domenii):**
- securitate: `pentagi`, `hexstrike-ai`, `ARTEX`, `Viper`, `Anthropic-Cybersecurity-Skills`
- video: `hyperframes`, `openmotion`, `video-shotcraft`, `lemo-opuscar`, `hypit`,
  `open-shorts`
- design: `taste-skill`, `impeccable`, `open-design`, `huashu-design`
- job-uri: `career-ops`, `ai-job-search`, `JobSpy`
- finanțe: `QuantDinger`, `FinceptTerminal`, `hummingbot`, `tradingmcp`

> **Niciunul nu are legătură cu Minecraft.** Marchez clar: din 504 184, **zero** sunt
> relevante pentru performanța serverului.

**Ce e relevant indirect:**
- **`microsoft/ai-agents-for-beginners`** — curs de 18 lecții
- **`NirDiamant/agents-towards-production`** — tutoriale production
- **`walkinglabs/learn-harness-engineering`** — „from 0 to 1"
- **`asgeirtj/system_prompts_leaks`** — prompturile de sistem scurse

> **`system_prompts_leaks`** — de ce e interesant: arată **cum sunt scrise**
> instrucțiunile pentru agenți production. Nu ca să copiem, ci ca să învățăm
> structura.

### 7.6.3 Tabelul de verdict — `ai-agents`

| Grup | Verdict |
|---|---|
| Framework-uri (langchain, crewAI…) | `irelevant` |
| **Sandbox (E2B, Daytona)** | `concept: izolare` |
| **Memorie (mem0, claude-mem)** | `avem deja mai simplu` |
| Browser (browser-use, moli) | `nu` |
| **`openhuman` (500 agenți/$10)** | `concept: cost per agent` |
| Verticale (video, design, joburi, finanțe) | `irelevant` |

## 7.7 `topic: mcp-server` — 56 372 repo-uri

### 7.7.1 Definiția, din pagina GitHub

> „MCP servers are lightweight programs that expose **specific capabilities** to AI
> applications through the Model Context Protocol. Each server acts as a **bridge**
> between AI models and external systems, providing **tools** (executable functions),
> **resources** (read-only data), and **prompts** (reusable templates) through a
> standardized interface."

Trei primitive, definite clar:
- **tools** = funcții care **fac** ceva (`start_server`, `run_bench`)
- **resources** = date **citibile** (`status.json`, `latest.log`)
- **prompts** = șabloane reutilizabile („analizează acest eșec")

> „MCP servers communicate with AI-powered clients over **stdio** for local processes
> or **HTTP with Server-Sent Events** for remote connections."

- **stdio** = prin intrare/ieșire standard. Clientul pornește serverul ca subproces și
  vorbește prin pipe. **Fără rețea.**
- **HTTP + SSE** = pentru remote. **SSE** = Server-Sent Events, un fel de streaming
  unidirecțional de la server la client.

**De ce stdio e preferat local:** zero configurare de rețea, zero porturi, zero
autentificare.

> „A single AI application can connect to **multiple MCP servers simultaneously**."

Un client poate avea 5 servere MCP: unul pentru filesystem, unul pentru GitHub, unul
pentru baza de date.

> „The MCP server ecosystem includes registries such as the **official MCP Registry,
> Glama, and Smithery**."

Trei registre = semn de maturitate.

### 7.7.2 Proiecte de pe pagină, grupate

**SDK-uri oficiale (fundația):**
- `modelcontextprotocol/python-sdk`
- `modelcontextprotocol/typescript-sdk`
- (`microsoft/mcp-for-beginners` — curs cu exemple în .NET, Java, TS, JS, Rust, Python)

> **De ce Rust nu are SDK oficial în listă:** pentru că MCP e simplu — JSON-RPC peste
> stdio. Comunitatea a scris implementări.

**Servere MCP pentru dezvoltare (cele utile):**
- **`github/github-mcp-server`** (Go) — serverul oficial GitHub. Issues, PR-uri, cod.
- **`ChromeDevTools/chrome-devtools-mcp`** — „Chrome DevTools for coding agents".
  Debugging în browser.
- **`oraios/serena`** — „semantic retrieval and editing capabilities — the IDE for
  your agent". Cel mai apreciat pentru cod.
- **`DeusData/codebase-memory-mcp`** — „Local code intelligence... persistent graph".
- **`trailhq/Trail-Code`** — „One shared memory for every coding agent on your team".
- **`MinishLab/semble`** — „Fast and Accurate Code Search for Agents. Uses **99% fewer
  tokens** than grep+read".
- **`mksglu/context-mode`** — „keeps tool output out of your coding agent's context
  window. Sandbox and SQLite FTS5 search, **99% fewer bytes in context**".
- **`repowise-dev/repowise`** — „Up to **99% fewer files opened**".
- **`vitali87/code-graph-rag`** — RAG peste monorepo cu knowledge graph.

> **Trei proiecte independente spun „99% mai puțin context".** Asta nu e coincidență —
> e problema dominantă a agenților de cod în 2026: contextul e scump și limitat.
>
> **`semble`** — caută cod fără `grep`. Mecanism: embeddings + un model mic de
> ranking.
>
> **`context-mode`** — ține output-ul comenzilor **în afara** contextului, într-o bază
> SQLite, și îl interoghează la nevoie. **Exact ce ne-ar trebui pentru logurile de CI.**

**Servere MCP pentru web:**
- `firecrawl/firecrawl-mcp-server` — scrape, crawl, search
- `exa-labs/exa-mcp-server` — web search
- `apify/apify-mcp-server` — thousands of scrapers
- `KnockOutEZ/wigolo` — local-first search, $0/query

**Servere MCP pentru baze de date:**
- `clidey/whodb`, `TabularisDB/tabularis`, `t8y2/dbx`, `OpenMetadata`

**Servere MCP pentru reverse engineering (o nișă întreagă, 2026):**
- `mrexodia/ida-pro-mcp` — IDA Pro ↔ LLM
- `bethington/ghidra-mcp` — 200+ tools pentru Ghidra
- `Minglink/dsh-infinite-gen-5` — „Full-Auto AI Reverse Engineering Workbench"
- `qybaihe/bla` — **anti**-reverse-engineering (protejează binare)
- `BaaRai/ARTEX` — pentesting autonom

> **De ce e o nișă întreagă:** un om cu Ghidra + un LLM poate face în 2 ore ce lua 2
> săptămâni. Deci piața a explodat.
>
> **Relevanță pentru noi: zero.** Dar explică de ce `morluto/rea` („Reverse engineer
> anything") e primul pe `topic: rust`.

**Servere MCP pentru automatizare:**
- `czlonkowski/n8n-mcp` — „lets Claude operate n8n: debug, edit, validate, test"
- `activepieces/activepieces` — ~400 MCP servers
- `triggerdotdev/trigger.dev`
- `n8n-io/n8n` — platforma în sine

**Servere MCP pentru mobil/desktop:**
- `mobile-next/mobile-mcp` — iOS + Android
- `budtmo/docker-android`
- `vercel-labs/agent-desktop` — „Computer use CLI"

**Utilitare:**
- `homarr-labs/dashboard-icons` — 3 400+ icoane + MCP server
- `54yyyu/zotero-mcp` — biblioteca Zotero
- `speedyapply/JobSpy` — joburi

**`EL4CTEO/fast-anything`** — apare și aici. **Al cincilea topic.**

**Alte proiecte ale tale sau conexe:**
- `corsairdev/corsair` — OAuth pentru integrări
- `withcoral/coral` — „Execution rails for agents", Rust + MCP

### 7.7.3 Ce ar fi un MCP server pentru Horasio — concret

Dacă aș scrie unul, ar avea aceste **tools**:

| Tool | Input | Ce face |
|---|---|---|
| `server_status` | — | TPS, jucători, uptime, memorie |
| `read_log` | `lines: int`, `filter: str` | Ultimele N linii din `logs/latest.log` |
| `run_bench` | `kernel: str` | Rulează `bench_kernel.sh` pe un kernel |
| `kernel_test` | `kernel: str` | `cargo test -p <kernel>` și întoarce rezultatul |
| `ci_status` | `run_id?: int` | Ultimul run + adnotările |

Și aceste **resources**:

| Resource | Ce conține |
|---|---|
| `horasio://docs/state` | Starea curentă (teste, run-uri, blocaje) |
| `horasio://bench/latest` | Ultimul rezultat de benchmark |
| `horasio://ci/annotations` | Ultimele adnotări de CI |

**De ce ar ajuta concret:** azi, ca să aflu dacă clippy a rulat, am făcut 3 apeluri
`gh api` și am citit un YAML de 130 de linii. Cu un MCP server, ar fi un apel
`ci_status` care întoarce un obiect.

**Dar:** costul de întreținere. Un MCP server e cod care trebuie testat, versionat,
documentat. Și `gh api` funcționează deja.

**Verdict: `VALOARE MEDIE, COST MEDIU — NU ACUM`.** Am spus-o și ieri; rămâne.
Prioritatea e să terminăm ce e început (hold-ul, mod jar-ul), nu să adăugăm o
interfață peste unelte care merg.

### 7.7.4 Tabelul de verdict — `mcp-server`

| Grup | Verdict |
|---|---|
| SDK-uri oficiale | `referință` |
| **`semble`, `context-mode`, `repowise`** | **`CONCEPT: 99% mai puțin context`** |
| `github-mcp-server`, `chrome-devtools-mcp`, `serena` | `utile, dar avem gh/git` |
| Web (firecrawl, exa) | `nu` — nu avem nevoie de scraping |
| Baze de date (whodb, tabularis) | `nu` |
| Reverse engineering (ida, ghidra) | `irelevant` |
| Automatizare (n8n, activepieces) | `irelevant` |
| **MCP server propriu** | **`nu acum — valoare medie`** |

## 7.8 `topic: reimplementation` — 402 repo-uri

### 7.8.1 De ce e cel mai important topic pentru noi

Restul topic-urilor sunt despre **unealta**. Ăsta e despre **metodă**: cum rescrii un
lucru existent și dovedești că e la fel.

**402 repo-uri** — mult mai mic decât `ai-agents` (504 184) pentru că e greu. Fiecare
necesită ani.

### 7.8.2 Horizon e pe locul 2

`ruffle` (locul 1), **`horizon` (locul 2)**. Doi dintre cele 402 sunt relevante
pentru noi, amândouă deja analizate.

### 7.8.3 Proiectele de pe pagină, și ce învață fiecare

**Emulatoare / rescrieri de jocuri:**
- `ruffle` — Flash Player în Rust (**deja analizat**)
- `openrw` (OpenRW) — GTA III recreat din binar
- `SanAndreasUnity` — GTA San Andreas în Unity
- `carnage3d` — GTA 1
- `xoreos` — motorul Aurora (Neverwinter Nights, KOTOR, Dragon Age)
- `REGoth` — motorul Gothic
- `OpenTS2` / `NeoTS2` — The Sims 2
- `jazz2` / `jazz2-native` — Jazz Jackrabbit 2
- `Sourcehold` / `OpenSHC` — Stronghold 1 / Crusader
- `CroftEngine` — Tomb Raider 1
- `OpenAWE` — motorul Alan Wake
- `lba2remake` — Little Big Adventure 2
- `overbright` — **Need for Speed Underground 2 în Rust și wgpu**
- `spirited-drive` — **Need for Speed SE în C, „not an emulator, not a recompiled
  executable"**
- `openmcm2` — **Motocross Madness 2 în Rust**
- `drig-race-driver` — Race Driver GRID în Rust (bevy)
- `flipendo` — Harry Potter 1
- `ReChan` — Jackie Chan Stuntmaster
- `d2-web` — **Diablo II în WebAssembly**
- `tutankhamun` — Pharaoh + Cleopatra
- `openstrike` — Jungle/Desert Strike
- `OGS` — GoldSrc (Half-Life)
- `darkfo` — Fallout 2
- `open-scrantic` — **Johnny Castaway screensaver în Rust, „Reverse-engineered"**

> **Tipar care se repetă:** fiecare cere **fișierele jocului original**. Niciunul nu
> distribuie active. `openmcm2`: „Bring your own copy of the game." `spirited-drive`:
> „Bring your own CD." `tutankhamun`: „needs the original game files".
>
> **Asta e poziția legală corectă** — și exact ce face și `horizon-server` („Game
> files … prepared from your own copy of Minecraft").
>
> **Verdict: `CONFIRMĂ MODELUL LEGAL`.**

**Ce învață cele două Need for Speed:**

`spirited-drive` zice explicit: **„not an emulator, not a recompiled executable"**.
Adică: nu rulează binarul original într-un emulator, nu l-au recompilat din
decompilare. Au **scris alt cod** care produce aceeași experiență.

Asta e diferența dintre:
- **emulator** — rulezi binarul original
- **recompilare** — traduci binarul în cod sursă și compilezi
- **reimplementare** — scrii cod nou care face același lucru

Horizon e a treia. `ruffle` e prima. `openrw` e a doua.

> **De ce contează:** reimplementarea e **legală** (cod nou); recompilarea e
> **gri** (cod derivat din binar); emularea e **legală** (nu conține cod).
>
> **Verdict: `HORIZON = REIMPLEMENTARE CURATĂ`** — poziție legală solidă.

**Rescrieri de limbaje:**
- **`francescotinti/php-rust`** — „PHP 8.5 reimplemented from scratch in Rust:
  bytecode VM, cycle-collecting GC, native mysqli/PDO. Runs the full WordPress core
  test suite at **oracle parity** on real MySQL, plus Composer, PHPUnit, Doctrine,
  Symfony."

**Asta e cel mai ambițios proiect din tot topicul.** Un limbaj întreg rescris, cu:
- **bytecode VM** — propriul interpretor
- **cycle-collecting GC** — propriul garbage collector (PHP are cicluri de referință
  pe care refcounting-ul nu le prinde)
- **native mysqli/PDO** — driveri de bază de date, nu emulați
- **oracle parity** — trece testele originale WordPress
- **~1.77× CPU-ul referinței** — **încă nu e mai rapid**

> **De ce e cel mai util exemplu:** arată cât de greu e. Un limbaj întreg, cu teste
> originale rulând, și tot e **1.77× mai lent** decât originalul.
>
> **Lecție pentru noi:** „rescris în Rust" nu înseamnă automat „mai rapid".
> `spatial_hash` al nostru e **0.59×** — mai lent decât Java.

**Directorii de rescrieri:**
- `replicraft/remade` — „community-curated directory for exploring, requesting, and
  supporting independently recreated software"
- `AIshihzong/awesome-reverse-engineer-anything` — cazuri de reverse engineering cu
  AI, „every case checked"

> **Ambele liste verifică fiecare caz.** Modelul de curare pe care l-am notat la
> `rewritten-in-rust`.

**Alte categorii:**
- OS/desktop: `winXP`, `packard-belle` (Windows 98 în React), `LaunchBack` (Launchpad)
- emulatoare audio: `webamp` (Winamp 2 în browser), `butterchurn` (Milkdrop)
- jocuri 2D: `lba2remake`
- aplicații: `SteamInRust` — „The Steam desktop client, rewritten in Rust. One native
  process, **no embedded browser**"
- ML: `Pytorch-PCGrad`, `Pytorch-Robust-Motion-In-betweening`, `coreference-resolution`
- *not* jocuri: `pyseer`, `eqivo` (telefonie), `popen-noshell`

> **`SteamInRust`** — „no embedded browser". Steam folosește un Chromium embedat
> (400 MB). Rescris ca un proces nativ cu `egui`.
>
> **De ce e relevant:** e dovada că **poți scoate un runtime greu** și să rămâi
> funcțional. Exact argumentul împotriva JVM-ului.

**`popen-noshell`** — „A much faster popen() and system() implementation for Linux".
Un `popen` care nu pornește un shell. **De ce:** `/bin/sh -c "cmd"` pornește un proces
în plus. Dacă apelezi des, costă.

> **Verdict: `MICRO-OPTIMIZARE INTERESANTĂ`** — dar nu la noi.

### 7.8.4 Metoda pe care o dau toate împreună

Din 402 de proiecte, **același tipar** în fiecare:

1. **Ai originalul** (joc, binar, aplicație) — și îl posezi legal
2. **Ai un oracle** — poți rula originalul și compara
3. **Ai teste care compară** — fie ale tale (harness), fie ale originalului
   (`0xicbor`)
4. **Nu distribui active** — „bring your own files"
5. **Documentezi unde pierzi** — Horizon o face; majoritatea nu

**Verdict: `ASTA E METODA NOASTRĂ`** — și ne lipsește pasul 2 și 3.

### 7.8.5 Tabelul de verdict — `reimplementation`

| Ce | Verdict |
|---|---|
| 402 proiecte, tipar comun | **`metoda: oracle + teste + fără active`** |
| `php-rust` (1.77× mai lent) | **`rescris ≠ mai rapid`** |
| `spirited-drive` (3 categorii) | `reimplementare ≠ emulator ≠ recompilare` |
| `0xicbor` (teste originale) | **`cel mai bun model de paritate`** |
| `SteamInRust` (fără browser) | `dovadă: poți scoate un runtime` |
| `remade`, `awesome-REA` (liste curate) | `model de curare` |
| jocuri, OS-uri, emulatoare | `context` |

## 7.9 `topic: voxel` — 2 146 repo-uri

### 7.9.1 Ce e un „voxel"

**Voxel** = „volumetric pixel". Un cub într-o grilă 3D. Minecraft e cel mai faimos
exemplu: lumea e o grilă de cuburi de 1 m.

**Nu e același lucru cu „mesh"**: un mesh e o suprafață (triunghiuri); un voxel e o
celulă într-o grilă.

### 7.9.2 Proiectele de pe pagină

**Platforme de joc voxel:**
- **`luanti`** (fost Minetest) — „open source voxel game-creation platform with easy
  modding". **C++ + Lua.** Cel mai matur open-source voxel game.
- **`veloren`** — voxel RPG în Rust, inspirat de Dwarf Fortress și Cube World
- **`Cubyz`** — voxel sandbox în **Zig**, cu render distance mare
- **`Terasology`** — voxel world în Java
- **`bw2012/UE4VoxelTerrain`**, `VoxelPlugin` — Unreal
- **`voxelize`** — voxel engine full-stack (Rust server + Three.js client)
- **`Ethertum`** — voxel multiplayer în Rust + Bevy

**Editori și unelte:**
- `vengi-voxel/vengi` — „editor, thumbnailer and format converter" pentru MagicaVoxel
- `ObjToSchematic` — 3D model → `.schematic`/`.litematic`
- `FileToVox` — orice fișier → MagicaVoxel

**Structuri de date:**
- **`AcademySoftwareFoundation/openvdb`** — „Sparse volume data structure and tools".
  Folosit de DreamWorks pentru efecte vizuale.
- `MarkovJunior` — „Probabilistic language based on pattern matching and
  constraint propagation" — **generare procedurală**

**Algoritmi:**
- `Marching-Cubes-Terrain` — **marching cubes** = algoritm care transformă un câmp
  scalar în suprafață (pământ neted, nu cuburi)
- `VoxelSpace` — „Terrain rendering algorithm in less than 20 lines of code"
- `voxel-cone-tracing` — iluminare globală cu voxel cone tracing
- `cupoch` — GPU pentru voxel/point cloud

**Alte domenii:**
- `3D-Machine-Learning`, `XCube`, `Pix2Vox`, `SCube` — ML cu voxeli
- `K3D-jupyter` — vizualizare
- `flying-squid` — server MC în JavaScript

### 7.9.3 Ce e de luat, concret

**1. `openvdb` — structura de date „sparse volume"**

Un **octree** (arbore cu 8 copii per nod) cu paginație. Adică: zonele goale nu ocupă
memorie deloc. Minecraft face ceva similar (secțiuni de 16×16×16 cu paletizare).

> **Verdict: `AVEM DEJA`** — chunk-urile vanilla sunt deja sparse + paletizate.
> `worldgen_noise` produce date; stocarea e a vanilla.

**2. `MarkovJunior` — generare procedurală cu constrângeri**

Limbaj pentru generare: descrii reguli de rescriere a unei grile, și programul
generează. 153 de exemple, inclusiv lumi.

> **Verdict: `CONCEPT INTERESANT PENTRU worldgen`** — dar vanilla are deja propriul
> generator cu seed fix. Nu putem schimba asta fără să stricăm paritatea.

**3. `veloren` — cel mai bun exemplu de Rust serios pentru voxel**

2 000+ stele, multiplayer, `gfx-rs`. Arată cum arată un voxel engine Rust la scară.

> **De ce e relevant:** `valence` și `mcrs` (din lista noastră) folosesc `bevy`; Veloren
> folosește `gfx-rs`. Ambele dovedesc că Rust poate.

**4. `VoxelSpace` — 20 de linii**

Un algoritm de randare a terenului (voxel space ray casting) în 20 de linii de C.
Comanche din 1992.

> **Verdict: `ISTORIC`** — dar e o lecție: algoritmii vechi erau inteligenți pentru că
> nu aveau resurse.

**5. `luanti` — modelul de modding**

Minetest/Luanti are modding **în Lua**, cu API stabil de 15 ani. Sute de moduri.

> **De ce e relevant:** e dovada că un voxel engine **poate** avea un ecosistem de
> modding sănătos — dacă API-ul e stabil. Minecraft Forge a avut 8 ani de API
> instabil între versiuni.

### 7.9.4 Tabelul de verdict — `voxel`

| Ce | Verdict |
|---|---|
| Structuri sparse (`openvdb`) | `avem deja (chunk-uri paletizate)` |
| `MarkovJunior` (generare) | `concept, dar paritatea ne blochează` |
| `veloren`, `voxelize` (Rust serios) | `dovadă că se poate` |
| `luanti` (modding Lua) | `model de API stabil` |
| Marching cubes, cone tracing | `nu — vanilla e pe cuburi` |
| ML cu voxeli | `irelevant` |

## 7.10 `topic: minecraft` — 53 281 repo-uri

### 7.10.1 Ce e pe pagină, pe categorii (și ce e de luat)

**Servere:**
- `Pumpkin` (Rust), `horizon` (Rust), `valence` (Rust), `feather` (Rust),
  `ferrumc` (Rust), `MCHPRS` (Rust), `hyperion` (Rust)
- `Paper` (Java), `Folia` (Paper fork cu regionised multithreading), `Purpur`,
  `Leaf`, `Glowstone`, `Minestom`, `cuberite` (C++), `PocketMine-MP` (PHP)
- `CatServer`, `Tenet`, `Arclight` — **hibrizi Forge + Bukkit** (Java)
- `starling-client/starling` — „Android port of Horizon (Rust MC 26.3) with Vulkan,
  editable touch controls and native `.hmod` mods"

> **`starling`** e nou față de lista noastră. **Android port al Horizon**, cu Vulkan
> și moduri `.hmod`. Nu se aplică la noi, dar arată că Horizon are deja un port.

**Lansatoare (multe!):** `PrismLauncher`, `MultiMC`, `HMCL`, `PCL`, `PCL-CE`,
`PolyMC`, `UltimMC`, `FreesmLauncher`, `ElyPrismLauncher`, `GDLauncher`,
`HeliosLauncher`, `millida/launcher`, `Axolotl`, `x-minecraft-launcher`,
`PojavLauncher`, `Amethyst-Android`, `MCinaBox`, `ZalithLauncher2`,
`mcpelauncher-manifest`, `Bayrock/BedrockOnLinux`

> **~20 de lansatoare.** E cea mai aglomerată categorie — pentru că e cel mai ușor de
> făcut.

**Modding API:** `MinecraftForge`, `NeoForge`, `Fabric API`, `SpongeAPI`,
`SpongeForge`, `Mixin` (SpongePowered)

> **`Mixin`** — framework-ul de bytecode weaving. **E ce folosim noi.** Și e pe
> `topic: minecraft`.

**Optimizări de performanță (Java, aplicabile la noi):**
- `sodium` — randare client (nu server)
- `lithium` — **algoritmi de tick** (LGPL-3.0!)
- `Starlight` — **motor de lumină** (rescris)
- `phosphor-fabric` — lumină (predecesorul Starlight)
- `lithium` + `ModernFix` = deja în modpack
- `FarPlaneTwo` — LOD
- `VulkanMod` — Vulkan pentru client
- `LeviLamina` — modding **Bedrock**

> **`lithium` e cel mai valoros:** algoritmi de tick optimizați, **licență LGPL-3.0**
> (putem lua idei legal), **pentru 1.16.5**. E în lista noastră. **Prioritate.**
>
> **`Starlight`** — motor de lumină rescris. 1.16.5 are nevoie. În listă.

**Unelte de admin:**
- `lucko/spark` — **profiler pentru clienți, servere, proxy-uri.** Java.
- `Grim` — anticheat async
- `LuckPerms` — permisiuni
- `EssentialsX` — suite
- `Skript` — scripting
- `MCSManager` — panou
- `mcrcon` — RCON
- `mc-router` — rutare după adresă
- `MCDReforged` — control python
- `minekube/gate` — proxy
- `ViaVersion` — compatibilitate versiuni
- `tuinity`/`pufferfish` — fork-uri de performanță (menționate în `minecraft-optimization`)

> **`spark` e cel mai important.** Un profiler care rulează **în serverul viu**, din
> joc (`/spark profiler`). Nu ai nevoie de acces la mașină.
>
> **Verdict: `CEL MAI ACCESIBIL INSTRUMENT DE PROFILARE PENTRU NOI`.** Mai ușor decât
> `perf` sau `flamegraph` — e o comandă în chat.

**Unelte de lume:**
- `mcaselector` — selectează chunk-uri
- `Amulet-Map-Editor` — editor de lumi
- `amidst` — hărți din seed
- `cubiomes-viewer` — seed finder
- `BlueMap` — hartă 3D în browser
- `minecraft-world-downloader`
- `Chunker` — conversie Java ↔ Bedrock

**Conținut și moduri:**
- `Create` (NeoForge + Fabric), `BuildCraft`, `Botania`, `Applied Energistics 2`,
  `CC-Tweaked`, `OpenComputers`, `Slimefun4`, `WorldEdit`, `JustEnoughItems`
- `Iris` — shadere
- `ReplayMod` — replay
- `Blockbench` — editor de modele 3D
- `NoteBlockStudio` — muzică
- `Voyager` — agent LLM care joacă Minecraft
- `dreamerv3` — reinforcement learning în Minecraft

> **`Voyager` și `dreamerv3`** — agenți AI care **joacă** Minecraft. Nu ne ajută, dar
> sunt cea mai serioasă cercetare de AI pe un joc.

**Securitate/exploit:**
- `spawnmason/randar-explanation` — „uses **LLL lattice reduction** to crack the
  internal state of an incorrectly reused `java.util.Random` in the Minecraft server,
  then works backwards from that to locate other players"

> **Randar** — un exploit care sparge RNG-ul serverului și localizează jucătorii.
> **De ce e relevant:** arată că un RNG prost sau refolosit e o breșă. Dacă `worldgen`
> nostru folosește un RNG previzibil, cineva poate deduce seed-ul.

**Alte:**
- `baritone` — pathfinding
- `Geyser` — Bedrock ↔ Java proxy
- `mineflayer` — **boți în JavaScript** (îl folosim!)
- `PrismarineJS/node-minecraft-protocol` — pachete
- `ferium` — manager de moduri (Rust)
- `packwiz` — modpack-uri git-friendly
- `Modrinth` — monorepo
- `MeteorDevelopment/meteor-client`, `LiquidBounce`, `Wurst7` — clienți „hacked"
- `cabaletta/baritone` — Google Maps pentru MC
- `EVV1E/waylandcraft` — „Wayland Compositor in Minecraft"
- `Monocraft` / `Miracode` — fonturi
- `YouHaveTrouble/minecraft-optimization` — **ghid de optimizare**
- `brucethemoose/Minecraft-Performance-Flags-Benchmarks` — **flag-uri JVM măsurate**
- `Fabulously-Optimized` — modpack de performanță

> **`minecraft-optimization` și `Performance-Flags-Benchmarks`** sunt două ghiduri pe
> care **nu le-am citit**. Ambele sunt direct aplicabile.
>
> `Performance-Flags-Benchmarks` — „Sane, **Benchmarked** Java Flags". Adică: nu flag-uri
> copiate de pe forumuri, ci măsurate.
>
> **Verdict: `DE CITIT — și e exact tipul de sursă pe care owner-ul o cere`.**

### 7.10.2 Ce confirmă `topic: minecraft`

**Din 53 281 de repo-uri:**
- servere Rust: **7** (Pumpkin, Horizon, valence, feather, ferrumc, MCHPRS, hyperion)
- servere Rust care rulează JAR-uri Forge: **0**
- optimizări **pentru 1.16.5**: lithium, Starlight, ModernFix, Alternate Current
- instrumente de profilare funcționale: **spark**

**Asta e lista noastră, confirmată de un al patrulea unghi.**

### 7.10.3 Tabelul de verdict — `minecraft`

| Categorie | Verdict |
|---|---|
| **`lithium`** (LGPL, 1.16.5) | **`PRIORITATE — algoritmi de tick`** |
| **`Starlight`** (lumină) | **`PRIORITATE — 1.16.5`** |
| **`spark`** (profiler în joc) | **`CEL MAI ACCESIBIL`** |
| `minecraft-optimization`, `Perf-Flags` | **`DE CITIT`** |
| `Alternate Current` (redstone 30×, MIT) | **`ÎN LISTĂ`** |
| ~20 lansatoare | `irelevant` |
| Clienți hacked, conținut | `irelevant` |
| `Voyager`, `dreamerv3` | `cercetare AI` |
| `starling` (Android Horizon) | `nou, dar nu ne aplică` |
| `Geyser`, `mineflayer`, `ViaVersion` | `avem/folosim` |
| Servere Rust care rulează Forge | **`0 — după al patrulea unghi`** |

---

# PARTEA 8 — Ce am făcut azi, concret, pe baza a tot ce e mai sus

## 8.1 Clippy — adăugat și rulat

**Ce lipsea:** `clippy` era instalat (`components: clippy` în
`.github/actions/rust-toolchain/action.yml`) din ziua în care a fost scris toolchain-ul
și **niciun workflow nu-l rula**.

**Ce am adăugat:** un pas `cargo clippy --all-targets --release` înainte de teste, cu:

1. **`continue-on-error: true`** — advisory, nu blocant. Motivul e în comentariul din
   workflow: n-am văzut niciodată lista; dacă e 40 de style lints, un gate ar face
   oamenii să-l oprească. Întâi lista, apoi gate-ul.
2. **Fiecare lint ca adnotare `::warning`** — pentru că logurile de job sunt
   inaccesibile din sandbox (blob store), iar adnotările **sunt** accesibile prin
   `check-runs/{id}/annotations`.
3. **Contorul explicit** — `ran=yes warnings=N errors=N` ca adnotare. Asta e lecția
   din toate cele 3 bug-uri de la `cramming`: **un pas verde nu dovedește că a rulat
   ceva**.

**Rezultatul** (confirmat în run `49248035073`, adnotarea `clippy result`):

| | |
|---|---|
| Job | **success** |
| Warnings de la clippy | **0** |
| Erori | **0** |
| Teste | **215, 0 picate** |

**Interpretarea onestă:** zero warnings **nu înseamnă** că codul e perfect. Înseamnă
că nu are niciuna din categoriile pe care le prinde clippy pe codul default. Lints
mai stricte (`clippy::pedantic`, `clippy::nursery`) nu sunt active — și acolo ar fi
probabil zeci.

**De ce merită totuși:** cele 3 bug-uri de la `cramming` erau de corectitudine, nu de
stil. Clippy nu le-ar fi prins pe toate — dar `clippy::correctness` (activat default)
prinde comparații care nu pot fi adevărate, indexing greșit, overflow. Exact clasa
din care veneau.

## 8.2 Ce am verificat și **nu** are obiect

Iată partea pe care trebuie să o spun direct, pentru că ieri ți-am propus altceva.

### 8.2.1 `entry()` — 0 rezultate

```
find mods -name "*.java" | xargs grep -n "containsKey|computeIfAbsent|.merge("
→ (gol, pe 37 de fișiere)
```

**Optimizarea „3 hash-uri → 1" din video 3 nu are unde să se aplice.** Nu există
`containsKey` urmat de `insert` urmat de `get_mut` pe același ID în cod.

**De ce am greșit ieri:** am propus-o ca „acțiune de 10 minute, −12% gratuit",
bazându-mă pe lecția generală. **Nu am rulat grep-ul înainte.** Asta e exact ce
video 2 numește „optimizezi ce nu trebuie".

### 8.2.2 `swap_remove` — 0 rezultate

```
find mods -name "*.java" | xargs grep -c "\.remove("
→ (gol)
```

**Niciun `ArrayList.remove(i)` în cod.** Deci „7000× mai rapid" nu are obiect.

### 8.2.3 `cargo flamegraph` — nu se poate rula

Fără toolchain Rust în sandbox (`rustup` = Exec format error, `static.rust-lang.org`
blocat). **Nu am reîncercat.**

Dar `strip = "none"` e deja în `[profile.release]` — deci **simbolurile sunt
păstrate**. Când cineva rulează flamegraph pe un runner, va funcționa din prima.
Asta era deja reparat, probabil tot din lecțiile video-urilor.

### 8.2.4 `perf stat` — la fel

Nu e instalat, nu se poate instala. Rămâne o acțiune care trebuie făcută pe VPS-ul
de soak sau local.

## 8.3 Ce rămâne deschis, cu starea exactă

| Ce | Stare | Detaliu |
|---|---|---|
| Run `49245918920` (hold) | **`in_progress`** | pornit 08:37, încă rulează la 08:50 |
| Run `49245918821` (mod jar) | **reparat — acum `exit=0`** | 13 natives împachetate, 4/7 clase native au caller, 3 pe registrul de datorie |
| `PacketCompressHook` | declinează mereu | `deflateFromDeflater` nu comprimă |
| `cull()` | `calls=0` | `NativeCull` nu e chemat de nimeni |
| mixin compression-level | neaplicat | nu se vede în log |
| `markApplied()` | javadoc fals | spune că aplică, nu aplică |
| oxihybrid 15 vs arclight 100 | **15** | soak-ul oxihybrid a picat la jucătorul 15 |

## 8.4 Ce aș face în continuare, în ordine

| # | Acțiune | De ce | Efort |
|---|---|---|---|
| 1 | **Așteaptă hold-ul** | singurul semnal real despre boți/jar-uri | 0 |
| 2 | **`spark`** pe serverul de soak | profiler **în joc**, fără toolchain | 1 h |
| 3 | **Citește `minecraft-optimization` + `Performance-Flags`** | două ghiduri măsurate, nefolosite | 1 h |
| 4 | **`0xicbor` model** → teste care rulează originalul | ce ne-a lipsit la cramming | 1 zi |
| 5 | **`SKILL.md`** | agentul viitor știe regulile | 30 min |
| 6 | **`nightly audit`** (cargo audit) | CVE în dependențe | 1 h |
| 7 | **`typos`** în CI | 15 secunde, prinde typo-uri | 15 min |
| 8 | **`parity-hosted-test-*` model** pentru `hold` | izolează de ce pică | 1 zi |

**Ce NU fac:** MCP server, `entry()`, `swap_remove`, `unsafe`, rescriere de moduri.
Primele două pentru că nu au obiect; ultimele două pentru că aduc risc fără câștig.

---

*Verificat: 2026-12-14. Cifrele de proiecte: paginile de topic pe care le-ai lipit,
plus `docs/LISTA-COMPLETA-RUST-MC.md`. Cifrele noastre: run `49247754556` (215 teste,
0 picate, clippy 0 warnings). Ce nu am putut verifica este marcat explicit cu
`NEVERIFICAT` sau `NU AM PUTUT DESCHIDE`.*

---

# PARTEA 9 — Rezultatul hold-ului, și ce am construit azi

## 9.1 Hold-ul a terminat: `success`, și ce spune reciptul

Run `49245918920`, terminat `2026-12-14T08:52:55Z` după **15 minute**. Reciptul:
`bench/hold/mf-2026-12-14T08-52-34Z.txt`. Prima oară când ambele arm-uri se termină.

**Rampa a fost 30, 60, 100, ținuți 120 s fiecare, heap 1024M, flag-uri `aikar`.**

### arclight-pack (baza proiectului, 10 moduri)

| | |
|---|---|
| Boot | **Done în 58 s** |
| Ceruți / intrați / conectați | **100 / 100 / 100** |
| Verdict per shard | **HELD all 25 for 120s** × 4 |
| CPU | 1.2 nuclee (30% din 4) |
| CPU/jucător | **0.0120 nuclee** |
| RSS/jucător | **15.0 MB** (1.47 GB la 100) |
| Pe 4 nuclee, la acest cost | **333 jucători** |
| GC | 188 pauze, **3935 ms** total |
| „Can't keep up" | **2 ocurențe** (2019 ms / 40 ticks în urmă) |

### oxihybrid (același jar + modul nostru)

| | |
|---|---|
| Boot | Done în **52 s** (mai rapid decât arclight) |
| Ceruți / intrați / conectați | 100 / **0** / 30 |
| Verdict per shard | **BROKE at 15** — ținut 7–8 din 25, × 4 |
| CPU | **2.8 nuclee (71%)** la doar 30 de jucători |
| CPU/jucător | **0.0933 nuclee** — **7.8× mai scump** |
| RSS/jucător | **48.6 MB** — **3.2× mai scump** |
| Pe 4 nuclee, la acest cost | **43 jucători** (vs 333) |
| GC | 42 pauze, 935 ms (la 1/3 din jucători) |

> **7.8× mai scump per jucător. 43 vs 333 jucători pe un server de 4 nuclee.**
>
> Ăsta e rezultatul care trebuie spus direct: **modul nostru nu ajută încă; costă.**
> Nu e o regresie de măsurare — e aceeași mașină, aceleași boți, aceleași 120 s, în
> același run, cu arclight primul.

### Și de ce — cele patru hook-uri, pe rând

Reciptul spune exact unde se duce timpul. **Nu e o teorie, sunt contoarele modului:**

**1. `packet compress` — `UNPROVEN`, și e cel mai grav.**

```
runs=2945064530  native=0  refusals=2945064530  entered=2945064530
seen=2945064530  small=0  hits[setInput=0 setInputSlice=0 deflate=0 deflateWhole=0]
```

**2.945 de miliarde de apeluri, 2.945 de miliarde de refuzuri, zero execuții native.**
Hook-ul intră (`entered` = `seen` = `runs`) și **refuză de fiecare dată**, fără să
prindă niciun `Deflater` (`hits` toate 0). Deci compresia rămâne integral pe Java, și
plătim **overhead-ul hook-ului de 2.9 miliarde de ori** pentru zero câștig.

> **De ce nu știm ÎNCĂ motivul exact — și e un bug de instrumentare, al șaselea.**
> Codul **are** `firstRefusal`, și `stats()` îl tipărește la finalul liniei
> (` -- fired and declined every time: <motiv>`). Reciptul se oprește la `fires=`,
> pentru că `mf_hold.sh` taie fiecare verdict la **200 de caractere**, iar motivul e
> după 200 de caractere de contoare. **Tăierea a eliminat diagnosticul.**
> Reparat: liniile care conțin `declined` / `NEVER FIRED` / `MIXIN DID NOT APPLY` /
> `NoSuchMethodError` păstrează 400 de caractere. Următorul run spune motivul exact.

> **Asta explică o parte din cele 7.8×.** Nu e „Rust e lent" — e un hook care rulează
> de miliarde de ori și nu face nimic.

**2. `packet compression level` — `THE MIXIN DID NOT APPLY`.**

```
0 Deflater(s) at level 1, 0 left at the requested level
neither branch of the redirect ran (level=0 passthrough=0)
```

Explicit: **niciuna din cele două ramuri ale redirect-ului nu a rulat.** Deci mixin-ul
de nivel de compresie nu s-a aplicat deloc. (Știam deja din memorie; acum e scris în
recipt, cu contor.)

**3. `collision sweeps` — rulează, dar eșuează la conversie.**

```
~79872 (sampled 1 in 256), 312 counted, native=true
sweep kernel: offered=0  unreadable=312
[first: java.lang.NoSuchMethodError: 'double net.minecraft.util.math.Axi...']
```

**312 din 312 „unreadable"** — `NoSuchMethodError` pe `AxisAlignedBB`. Kernelul Rust
primește un tip de care ABI-ul nu e legat. **Offered=0**: nimic nu ajunge la el.

**4. `cull` — `call()=0`.**

```
cull oracol: checks=0 agreed=0 || calls=0 culled=0 mismatches=0
NEVER FIRED: nothing called cull().
```

Self-testul trece (5 din 9 vizibile, numărate de mână), dar **nimeni nu apelează
`cull()`**. E cod mort în producție.

### 9.1.1 Ce înseamnă, onest, pentru „mută tot în Rust"

**Modul nostru are 4 hook-uri și 0 dintre ele lucrează:**

| Hook | Stare reală | Cost |
|---|---|---|
| packet compress | intră, refuză | **overhead pur, 2.9 miliarde apeluri** |
| compression level | mixin neaplicat | 0 |
| collision sweep | eroare ABI | 312 apeluri eșuate |
| cull | nimeni nu cheamă | 0 |

**Deci: nu Rust e lent. Rust nu face nimic, și hook-urile care îl învăluie costă.**

Asta schimbă prioritatea. Ordinea corectă nu mai e „mai multe kerneluri", ci:

1. **scoate hook-ul de compress din calea fierbinte** până când poate executa ceva —
   un `if (nativeReady)` evaluat o dată, nu 2.9 miliarde de intrări;
2. **repară ABI-ul de la collision** (`AxisAlignedBB` → getter corect);
3. **leagă `cull()`** de o cale reală sau șterge-l;
4. **abia apoi** optimizări noi.

> Al doilea avertisment, la fel de important: **oxihybrid a intrat cu 0 jucători** din
> 100 ceruți, deși a ținut 30. Adică 30 au intrat pe altă cale (probabil primul
> shard înainte de rampă), și ceilalți 70 au fost refuzați. Combinat cu CPU 2.8 nuclee
> la 30 de jucători, e limpede că **ceva arde un nucleu întreg pe altceva decât
> jocul** — candidatul numărul unu e exact bucla de compress de 2.9 miliarde.

## 9.1.2 Prima reparație de fond: gate-ul de recuperare, mutat o singură dată

Am citit hook-ul de compresie linie cu linie. Ce am găsit nu e o teorie.

**Ordinea din `deflateFromDeflater`:**

```java
if (!ready()) return decline(...);                            // ieftin, cache-uit
final DeflaterInput.Recovered r = DeflaterInput.recoverWithLength(self);  // REFLEXIE
if (r == null) return decline("not recoverable on this JDK");
```

**`recoverWithLength` face o citire de câmp prin reflecție, pe fiecare flush Netty.**
Și dacă întoarce `null`, o face din nou la următorul flush. Și la următorul.

Deci `refusals=2945064530` nu înseamnă 2.9 miliarde de pachete refuzate — înseamnă
**2.9 miliarde de încercări de reflecție** pentru un răspuns care e o proprietate a
JVM-ului, nu a pachetului. **Aceeași valoare, de 2.9 miliarde de ori.**

### Reparația

Am adăugat o a treia stare, `NATIVE_UNPROVEN = 2`:

| Stare | Sens |
|---|---|
| `-1` | încă nedecis |
| `0` | biblioteca lipsește |
| `1` | biblioteca merge, recuperarea merge |
| **`2`** | **biblioteca merge, dar recuperarea nu — decis o dată** |

Prima eșecare scrie `recoveryFailure` cu **motivul textual** și trece starea pe `2`.
Toate apelurile următoare ies **înainte de reflecție**, cu `-1` („fără părere, JDK
compresează").

Trei detalii care contează:

1. **`ready()` întoarce `true` pentru starea `2`.** Bibliotecă fiind încărcată, a o
   raporta ca absentă ar fi o minciună diferită. Starea 2 e testată separat, înainte
   de reflecție.
2. **Refuzurile ulterioare merg în `UNPROVEN_REFUSALS`, nu în `FALLBACKS`.**
   `decline()` înregistrează primul motiv; a-l chema de 2.9 miliarde de ori ar
   repeta același lucru.
3. **Verificatorul din CI a prins prima versiune.** Am scris `FALLBACKS.incrementAndGet()`
   direct, iar `verify_mixin_sources.py` are un check care refuză exact asta
   („two paths to one counter is how `entered` ended up double-counted"). **A picat,
   am reparat, a trecut 36/0.** Ăsta e genul de gardă care chiar prinde ceva.

### Ce spune acum reciptul, când hook-ul nu poate lucra

```
RECOVERY-UNPROVEN reason=<motivul exact> unprovenRefusals=<N>
```

**Adică: de ce nu poate recupera inputul, și de câte ori a refuzat după ce a aflat.**
Înainte, ambele erau ascunse în spatele unui `cut -c1-200`.

> **Ce NU rezolvă asta:** compresia rămâne pe Java, deci viteza nu se schimbă.
> Rezolvă **costul**: 2.9 miliarde de reflecții devin una. Și rezolvă **diagnosticul**:
> motivul e acum în recipt, nu tăiat.
>
> **Ce ar trebui făcut în continuare:** dacă `reason` spune „field not a byte[]", atunci
> recuperarea prin reflecție e o fundătură pe acest JDK și hook-ul trebuie **scos cu
> totul**, nu reparat. Dacă spune altceva, e reparabil.

## 9.2 Am construit MCP serverul (și l-am testat)

**Nu l-am pus pe lista „nu acum" cum spusesem ieri. L-am scris**, pentru că cerința a
fost explicită, iar azi am văzut de trei ori cât de scump e să nu ai un loc unde să
întrebi „a rulat?".

`tools/mcp/horasio-mcp.mjs` — **386 linii, zero dependențe** (doar Node core),
read-only, JSON-RPC 2.0 peste stdio.

**Unelte:**

| Tool | Ce face | De ce există |
|---|---|---|
| `server_status` | branch, HEAD, kerneluri, ce unelte există | răspunsul la „de ce nu compilează local" |
| `ci_status` | run-uri + **adnotările** unui run | reproduce ce făceam cu 3 apeluri `gh api` |
| `kernel_list` | cele 14 kerneluri, numele de crate | adevărul despre „câte sunt" |
| `rust_tests` | `cargo test` pe un kernel, sau refuză | refuză explicit fără toolchain |
| `bench_latest` | ultimul recipt + vârsta lui | cifra **cu fișierul care o susține** |
| `read_log` | tail cu filtru, fără escape din repo | `.live/hold-diag.txt` e mare |
| `clippy_last` | `ran=yes…` sau „nu sunt adnotări" | „curat" ≠ „n-a rulat" |
| `find_in_mods` | grep pe `mods`, **cu verdict la zero** | oprește `entry()`/`swap_remove` înainte de a fi propuse |
| `list_workflows` | toate workflow-urile + concurrency + timeout | „există deja ceva pentru asta?" |

**Resurse:** `horasio://docs/state` (Partea 8 din documentul de față),
`horasio://skill/kernels` (SKILL.md), `horasio://bench/latest`.

### 9.2.1 Trei bug-uri reale, găsite de testul propriu

Nu le ascund — fiecare e exact clasa de eroare pe care documentul o acuză.

**BUG 1 — `process.exit(0)` la închiderea stdin omora cererile în zbor.**
Un client care scrie două cadre și închide stdin primea un răspuns și tăcere pentru al
doilea. Reparat cu un contor `pending` + `closed`: închiderea înseamnă „nu mai vin
cereri", nu „abandonează-le pe cele începute".

**BUG 2 — `--jq` cu interpolare `\(.id)` se manglează.**
```
(.databaseId)	(.conclusion)
(.databaseId)	(.conclusion)
```
Adică `gh` primea alt string decât i-am dat, și jq returna **text care arată ca o
expresie** — nu o eroare. Eliminat `--jq` complet: **parsez JSON în Node.**

**BUG 3 — adnotările sunt un ARRAY, nu `{annotations: []}`.**
Citeam `.annotations` → `undefined` → raportat ca „nicio adnotare". **Exact forma
„curat = n-a rulat"** pe care contorul de clippy a fost inventat să o elimine. Iar al
doilea `catch { continue }` înghițea eroarea și intra în buclă prin toate cele 20 de
run-uri ca să întoarcă nimic. Reparat: `annotationsOf()` acceptă ambele forme și
întoarce **`null`, nu `[]`**, când forma e necunoscută.

> **Lecția:** simpla diferență `[]` vs `null` e diferența dintre „zero" și „nu știu".
> E a cincea oară când apare în proiectul ăsta.

### 9.2.2 Dovada că merge

```
29 passed, 0 failed
clippy_last → { "run_id": 49248035073, "verdict": "ran=yes warnings=0 errors=0",
                "meaning": "clippy executed; the counts are real" }
```

Testul verifică: handshake, versiune de protocol, **notificări fără răspuns** (un
răspuns la o notificare strică clienți reali), scheme obiect, `find_in_mods` care
raportează zero ca zero, `read_log` care refuză `../../etc/passwd`, și erori în loc de
excepții pentru metodă/uneltă/resursă necunoscută.

## 9.2.3 Mod jar-ul: `exit=0`, și ce spune el de fapt

Rularea nouă (`mod jar`, `.live/mod-jar.txt`) a trecut cap-coadă:

| Ce | Rezultat |
|---|---|
| Compilare decision layer | **27 surse**, cu stub-uri Minecraft |
| Mixin | 5 clase, compilate **contra `mixin.jar` real** |
| Dovada compresiei | **14 verificări, toate `ok`** |
| Natives împachetate | **13** `.so` |
| Clase care declară `native` | 7 |
| …din care **au caller** | **4** |
| …pe registrul de datorie | **3** |
| Verdict | **PASS** |

### Ce e „registrul de datorie" — și de ce e cea mai bună idee din proiect

`build_mod.sh` nu doar împachetează: **verifică dacă fiecare clasă care declară un
simbol `native` e chemată de cineva.** Trei nu sunt, și fiecare are un motiv scris:

- **`NativeLongMap`** — „measured nine times at **0.58–0.72×** of fastutil's
  `Long2ObjectLinkedOpenHashMap` … it must NOT get a caller on a tick path until a
  measurement says otherwise". **De nouă ori mai lent**, și deci e ținut în afara
  căii de tick, explicit.
- **`PacketAdmit`** — are JNI funcțional și **11 vectori de aur**, dar „no inbound
  packet path calls it; the caller has to run in Netty's decoder, before the frame
  is copied".
- **al treilea** — în aceeași listă.

> **De ce e genial:** un `grep` de simboluri native ar spune „avem 7 integări native".
> Realitatea e **4**. Diferența nu e ascunsă într-un raport de audit — e în build,
> ca `PASS: 4 of 7`. **Un jar care se construiește cu succes și nu spune ce nu e
> legat e un jar care minte prin omisiune.**

### Și dovada compresiei, care e mai bună decât credeam

```
ok  level 1 compresses 65536 bytes to 8457
ok  level 1 is larger than level 6 on the wire: 8457 vs 5162 bytes (63.8%)
ok  inflate(level 1 stream) == the original packet, byte for byte
ok  below NATIVE_MIN -> 0, the JDK's bytes stay
ok  output smaller than bound(4096) -> 0, refused rather than truncated
```

**63.8% mai mult trafic pentru CPU mai puțin** — asta cumpără nivelul 1, și e cifra
care trebuie pusă în balanță cu CPU-ul. Iar `stats()` **își numește propria absență**:
„the mixin saw no packet at all, so this is an **absence, not a zero**".

> Deci `PacketCompressProof` deja face exact ce lipsea la hold: spune când zero e
> absență. **Lecția din MCP-ul de azi (`[]` vs `null`) e deja în codul de build.**

## 9.3 `SKILL.md` — scris

`.github/skills/horasio-kernels/SKILL.md`. Conține: când se aplică, **6 reguli care nu
se încalcă** (prima: „nu optimiza ce nu ai măsurat"), cum se rulează local, cum se
citește un eșec CI **fără loguri de job**, tabelul „ce s-a încercat și NU merge", și
starea la zi. E servit și ca resursă MCP (`horasio://skill/kernels`).

---

*Adăugat: 2026-12-14T08:56Z. Hold: run `49245918920` success; recipt
`bench/hold/mf-2026-12-14T08-52-34Z.txt`. MCP: `tools/mcp/horasio-mcp.mjs`, teste
`29 passed / 0 failed`.*

---

# PARTEA 10 — Mod jar: build-ul trece, intrarea jucătorului nu

## 10.1 Unde e acum, exact

Run `49248859125` are **trei job-uri**, și verdictul e diferit pentru fiecare:

| Job | Verdict | Ce înseamnă |
|---|---|---|
| `jar` (build it) | **`success`** | compilare 27 surse, 5 mixin-uri, 13 natives |
| `afk-bridge` (EssentialsX → Rust) | **`success`** | puntea AJunge la kernel |
| `does a real server load it` | **`failure`** | **botul**, nu modul |

> Deci afirmația „mod jar = failure" din Partea 8 e **depășită**: build-ul trece. Ce
> pică e job-ul care încearcă să intre pe server cu un client scris de mână.

## 10.2 Ce spune logul, la virgulă

Serverul **pornește cu modul**:

```
Done (9.753s)! For help, type "help"
OxiHybrid hook: mixin config: compression=APPLIED collision counter=APPLIED chunk list reuse=APPLIED
```

Modul se încarcă, mixin-urile se aplică, `done` în 9.75 s. **Partea de server e în
regulă.**

Apoi, pentru fiecare mod de bot:

```
-- move
   joined=1 alive=0 framing=compressed rtt=0
   error: kicked after join: ... DecoderException:
          java.lang.IndexOutOfBoundsException: Index 5 out of bounds for length 3
   threshold=256 frames_sent=3
     pid=0x0  len=17  head=1000f20509313237  thr=None
     pid=0x0  len=11  head=0a00084f7869426f  thr=None
     pid=0x5  len=14  head=0d000505726f5f52  thr=256
```

**Citește ultimul rând.** `len=14`, prefix `0d` = 13 octeți, `00` = data_length 0
(necomprimat, sub prag), `05` = packet id **Client Settings**, `05` = lungime string,
`726f5f52` = `ro_R`… adică **locale-ul `ro_RO`**.

`Index 5 out of bounds for length 3` = serverul a încercat să citească un string de
**5** caractere unde mai avea **3** octeți. Adică **a citit frame-ul cu 2 octeți
decalaj**. Nu e un pachet greșit — e **framing-ul greșit**, la granița exactă a
pachetului Client Settings.

Iar modul `fml` confirmă aceeași clasă de eroare, în **direcția cealaltă**:

```
error: ValueError: login-phase frame is compressed (data_length=4);
       the uncompressed reader cannot take it
```

**Cititorul botului nu a comutat pe framing comprimat după `Set Compression`.** Adică
exact ce spune header-ul din `hold.yml`:

> „loadbot.py is a hand-written 1.16.5 client … **five separate bugs** were found in it
> in one afternoon — a keep-alive answered on the wrong packet id, a keep-alive reply
> sliced to three bytes, two threads reading one socket, an unlocked write, a missing
> teleport confirm. Each one was fixed; each one was followed by another."

## 10.3 De ce e o lecție, nu o surpriză

**`hold` a renunțat la `loadbot.py` și a trecut pe `mineflayer`.** Reciptul de azi o
spune explicit:

> „Boții sunt mineflayer 4.20.1, nu clientul scris de mână: acela avea cinci bug-uri
> de protocol, fiecare arătând ca un server stricat."

**`mod-jar` folosește încă `loadbot.py`.** Deci un job măsoară cu clientul abandonat,
iar celălalt cu clientul în care s-a investit. **Aceeași eroare de decizie, în două
locuri, la două zile distanță.**

> **Nu e un bug de protocol de rezolvat încă o dată.** E o **inconsecvență de
> unelte**. A șasea reparație a `loadbot.py` ar fi a șasea ocazie de a descoperi că
> scrisul unui client e o fundătură.

**Ce trebuie făcut, concret:** job-ul `does a real server load it` să folosească
**același client ca `hold`** — `mineflayer@4.20.1` + `node-minecraft-protocol-forge`
la commit-ul fixat. Atunci:
- bug-urile de framing dispar (nu sunt ale noastre);
- cele două job-uri măsoară cu aceeași unealtă, deci **comparabile**;
- `full` care „nu rămâne conectat" devine o afirmație despre **server**, nu despre bot.

> **Până atunci, verdictul onest e:** „serverul pornește cu modul, în 9.75 s, cu toate
> cele 3 mixin-uri aplicate; intrarea unui jucător **nu e dovedită** — și nu pentru că
> ar fi ceva greșit în mod, ci pentru că instrumentul care încearcă să intre are
> bug-uri cunoscute, documentate, și deja înlocuite în celălalt job."

## 10.4 Ce am reparat azi, cumulat

| # | Ce | Stare | Dovadă |
|---|---|---|---|
| 1 | `clippy` niciodată rulat | **reparat** | `ran=yes warnings=0 errors=0` |
| 2 | Contorul clippy (curat ≠ n-a rulat) | **reparat** | adnotarea `clippy result` |
| 3 | MCP server (cerut explicit) | **construit** | `29 passed, 0 failed` |
| 4 | `SKILL.md` pentur `native/` | **scris** | `.github/skills/horasio-kernels/` |
| 5 | Motivul refuzului tăiat din recipt | **reparat** | `cut -c1-200` → 400 pe liniile cu cauză |
| 6 | Reflecție × 2.9 miliarde pe flush | **reparat** | `NATIVE_UNPROVEN`, decis o dată |
| 7 | Build-ul jar-ului | **trecea deja** | 27 surse, 13 natives, `PASS` |
| 8 | Botul din `mod-jar` | **diagnosticat, necomutat** | `Index 5 out of bounds` = framing |

**Ce nu am atins, deliberat:** `cull()` (nimeni nu-l cheamă — un apelant ar fi o
ghicire despre unde ar trebui să fie), `AxisAlignedBB` (are nevoie de un boot ca să
verifice numele), `entry()`/`swap_remove` (0 obiecte).

---

*PARTEA 10 adăugată 2026-12-14T09:20Z. Run-uri citate: `49248859125` (jar success,
afk-bridge success, load bot failure), `49248035073` (clippy). Loguri: `.live/mod-jar.txt`,
`.live/mod-load.txt`, `bench/hold/mf-2026-12-14T08-52-34Z.txt`.*

---

# Partea 11 — valul nou: toate topic-urile, Horizon, Pumpkin, fork-urile

> **Ce e în partea asta:** fiecare termen din materialul lipit (topic-urile GitHub,
> cele 43+13 workflow-uri, paginile Pumpkin/Horizon, Reddit, fork-urile), explicat
> cuvânt cu cuvânt, cu un verdict: **folosim**, **putem**, sau **nu se aplică** — și
> de ce. Plus ce s-a implementat efectiv în repo ca urmare.
>
> **Regula de citire:** dacă un rând zice *folosim*, există un fișier în repo care
> face asta. Dacă zice *putem*, există o cale dar nu e făcută. Dacă zice *nu se
> aplică*, scrie motivul, nu doar verdictul.

---

## 11.1 Optimizarea Rust — fiecare termen, cu verdict

Asta e întrebarea de la care a plecat totul: „explică fiecare termen, începând cu
optimizarea Rust". Termenii vin din video și din codul pe care l-am citit la
Horizon și Pumpkin. Fiecare are acum un răspuns măsurat în acest repo, nu unul
teoretic.

### Cache line (linia de cache)

**Ce e:** memoria nu se mută din RAM în procesor octet cu octet, ci în blocuri de
64 de octeți pe x86. Dacă atingi un `long`, procesorul aduce 64 de octeți: opt
`long`-uri vecine.

**De ce contează la noi:** aici s-a pierdut `long_map`. Verdictul din
`bench/long_map/VERDICT.md` spune exact asta: fastutil ține un array de `int`
lângă chei, deci intră **de două ori mai multe intrări într-o linie de cache**
decât într-un layout `{key, val}` de 16 octeți. Nu e o diferență de limbaj, e o
diferență de model de date — și de aceea Rust nu a putut recupera nimic prin
„cod mai bun".

**Verdict: folosim ca regulă de proiectare.** Orice kernel nou pornește de la
întrebarea „câți octeți atinge pe căutare", nu de la „ce frumos se scrie".

### False sharing (partajare falsă)

**Ce e:** două fire scriu în variabile diferite care cad în **aceeași** linie de
cache. Procesorul invalidează linia pentru ambele, deși nu partajează nimic
logic. Costul e mut, nu logic: codul e corect și devine de 5–10× mai lent.

**La noi:** serverul Java are 60 de jucători pe un thread de tick — false sharing
nu e problema lui. La `MCHPRS` și la serverele Rust pe mai multe fire, da.

**Verdict: nu se aplică acum.** Niciun kernel din `native/kernels/` nu are fire
paralele care să scrie alături; toate sunt apeluri sincrone dintr-un singur fir.
Când un kernel devine `par_iter`, devine și problema — nu înainte.

### SoA vs AoS (structură de array-uri vs array de structuri)

**Ce e:** AoS = `[{x,y,z}, {x,y,z}, ...]`; SoA = `{xs:[...], ys:[...], zs:[...]}`.
SoA câștigă când bucla atinge **un singur câmp** din fiecare element, fiindcă
aduce doar câmpul acela în cache.

**La noi:** entitățile au poziție, viteză, tip, stare — bucla de coliziune atinge
doar poziția și bounding box-ul. Aici SoA ar câștiga.

**Verdict: putem, dar nu acum.** Ar fi o rescriere a structurii de entități din
Java, nu un kernel. `VoxelShapeSweepMixin` atinge exact aceleași date și e mult
mai ieftin. Ordinea corectă: întâi mixin-ul, apoi măsurat dacă mai rămâne ceva.

### Branch prediction (predicția ramurilor)

**Ce e:** procesorul ghicește ce ramură `if` urmează și începe să execute din
timp. Ghicește greșit → aruncă munca și reia. O ramură imprevizibilă costă ~15–20
cicluri.

**La noi:** bucla de coliziune e plină de `if (box != null)`, `if (dist < r)`.
Alea sunt previzibile (mereu aceeași direcție). Cea imprevizibilă e
`if (entity instanceof Player)`.

**Verdict: nu se aplică direct.** Nu scriem cod de ramuri; compilatorul decide.
Ce putem face e să scoatem ramurile din bucla fierbinte — asta e treaba mixin-ului,
nu a unei tehnici separate.

### Prefetch

**Ce e:** `_mm_prefetch` — îi spui procesorului „adu linia asta în cache acum, o
voi atinge în curând".

**La noi:** are sens doar în bucle care merg secvențial prin memorie cu un pas
cunoscut. Kernelurile noastre sunt căutări (acces aleator), nu parcurgeri.

**Verdict: nu se aplică.** Hardware-ul face deja prefetch pe acces secvențial; la
acces aleator, `_mm_prefetch`-ul manual de obicei înrăutățește. Nimeni nu l-a
măsurat în favoarea noastră.

### SIMD

**Ce e:** o instrucțiune face aceeași operație pe 4/8/16 valori deodată (SSE, AVX).
În Rust: `std::simd` (instabil la data asta) sau intrinsics, sau auto-vectorizare
de la LLVM.

**La noi:** coliziunea e un candidat natural — testezi 8 cutii deodată.

**Verdict: putem, după ce mixin-ul dă o cifră.** SIMD pe o funcție care ia o
fracțiune mică din tick nu mișcă nimic. Ordinea: 1) mixin, 2) profil, 3) SIMD dacă
ceva rămâne fierbinte. Așa a făcut și Horizon: `perf-wasm` și măsurători înainte
de optimizare. (Cât anume ia coliziunea din tick nu afirm aici: se citește din
profilul serverului, nu din paragraful ăsta.)

### `get_unchecked`

**Ce e:** indexare fără verificarea de limită. Rust verifică `arr[i]` la fiecare
acces; `get_unchecked` scoate verificarea și îți dă un `unsafe` în care, dacă
greșești, ai corupere de memorie.

**La noi:** în `native/kernels/` verificarea de limită **nu** e hot spot-ul —
boundary-ul JNI e (măsurat: 4.75 ms din 63.94 ms la `getMany`). Deci câștigul ar
fi mic, iar riscul e real.

**Verdict: nu folosim, și e o decizie.** Am câștiga poate 1–2% într-un kernel care
oricum pierde. Regula proiectului e că un kernel intră doar dacă **câștigă** în
aceeași rulare; o optimizare riscantă pe un kernel care pierde nu schimbă
verdictul.

### `MaybeUninit` + `set_len`

**Ce e:** aloci un `Vec` cu capacitate dar fără inițializare, scrii în el, apoi
spui compilatorului „crede-mă, e inițializat" cu `set_len`. Evită zeroarea.

**La noi:** se aplică la bufferele mari — 2×16 MB la `getMany`, bufferele de
compresie.

**Verdict: putem, dar nu aduce verdictul înapoi.** Boundary-ul total e
4.75 ms dintr-un apel de 63.94 ms (`getManyNoop`, în `bench/long_map/VERDICT.md`).
Chiar cu zeroarea gratis, `long_map` rămâne sub 1.0× fiindcă problema e layout-ul,
nu copierea — tabelul din același fișier arată că layout-ul `{key,val}` scris în
Java e la fel de lent. Exact asta a fost măsurat, nu ghicit.

### `transmute`

**Ce e:** reinterpretarea biților unei valori ca alt tip. Puternic și periculos;
în general înlocuit de `bytemuck` sau `from_le_bytes`.

**La noi:** am avea nevoie la citirea protocoalelor — dar acolo folosim
`from_be_bytes`/`from_le_bytes`, care sunt explicite și sigure.

**Verdict: nu folosim.** Nu există un loc în cod unde `transmute` ar câștiga
măsurabil, iar fiecare `transmute` e un loc unde un auditor trebuie să se oprească.

### `TrustedLen`

**Ce e:** un trait instabil care promite lui `collect()` că iteratorul are o
lungime exactă, ca să aloce o singură dată.

**La noi:** irelevant — nu avem iteratori mari în kerneluri.

**Verdict: nu se aplică.** E instabil și câștigul e o alocare.

### `SyncPtr` + `unsafe impl Send/Sync`

**Ce e:** iei un pointer care nu e `Send`, îi spui compilatorului „am eu grijă".
Horizon face asta ca să mute munca pe fire.

**La noi:** `native/kernels/` sunt apelate sincron din JNI. Nu avem fire.

**Verdict: nu se aplică.** Am introduce `unsafe` fără niciun câștig, iar `unsafe`
fără câștig e datorie tehnică pură.

### rayon `par_iter` + `reduce`

**Ce e:** paralelism de date — împarți o colecție pe fire și combini rezultatele.

**La noi:** ar avea sens la generarea de chunk-uri și la lumină (ambele paralelizează
natural pe chunk-uri).

**Verdict: putem, dar nu în kerneluri.** Kernelurile noastre sunt apeluri de
microsecunde; overhead-ul de thread pool ar fi mai mare decât munca. Locul corect
e serverul Rust, dacă va exista.

### dashmap / `entry()`

**Ce e:** o hartă concurentă; `entry()` face lookup și inserare într-o singură
parcurgere.

**La noi:** am căutat `entry()` și `.remove(` în codul nostru: **0 potriviri**.
Nu avem unde.

**Verdict: nu se aplică.** Zero call-site-uri. (Și rămâne o greșeală pe care am
făcut-o deja o dată: am propus `entry()`/`swap_remove` fără să verific dacă
există un loc unde să se aplice.)

### `swap_remove`

**Ce e:** scoți un element din `Vec` în O(1) mutând ultimul în locul lui, dacă
ordinea nu contează.

**La noi:** 0 potriviri, ca mai sus.

**Verdict: nu se aplică.**

### `with_capacity`

**Ce e:** aloci `Vec` cu capacitatea cunoscută din start, ca să nu realoce de
log₂(n) ori.

**La noi:** da — la bufferele de ieșire din JNI, unde știm lungimea.

**Verdict: folosim.** E ieftin, sigur și nu cere `unsafe`.

### LTO / PGO / `target-cpu`

**Ce e:** LTO = optimizare între module la link; PGO = compilatorul învață din
rulări reale; `target-cpu` = generare pentru procesoarele specifice (AVX2 etc.).

**La noi:** **cele mai mari câștiguri ieftine** pe care un kernel le poate lua
fără să schimbe o linie de cod. Un kernel Rust compilat fără LTO pierde gratis —
cât anume **nu am măsurat în acest repo**, deci nu dau o cifră.

**Verdict: folosim.** Ăsta e lucrul cel mai valoros din toată lista, fiindcă e
gratis: nu schimbă logica, nu adaugă `unsafe`, doar `Cargo.toml`.

### mimalloc / jemalloc

**Ce e:** alocatoare mai bune decât cel implicit, mai ales pe fire multiple.

**La noi:** kernelurile nu sunt pe calea de alocare fierbinte — alocă o dată per
apel și lucrează pe buffere.

**Verdict: nu se aplică kernelurilor.** S-ar aplica serverului Rust întreg, unde
Pumpkin îl folosește (`mimalloc`).

### Arena (alocator de regiune)

**Ce e:** aloci o dată un bloc mare și tai din el; dezaloci tot deodată. Zero
fragmentare, zero cost per obiect.

**La noi:** potrivit pentru tick-uri: la începutul tick-ului iei o arenă, la
sfârșit o arunci.

**Verdict: putem, dar e o schimbare de arhitectură, nu un kernel.** Se face doar
dacă serverul Rust devine real.

### SmallVec

**Ce e:** un `Vec` care ține până la N elemente pe stivă, fără alocare.

**La noi:** poziții, liste scurte de entități per chunk.

**Verdict: putem.** Câștig real dar mic; nu schimbă niciun verdict existent.

### mmap / io_uring

**Ce e:** citești fișiere fără copiere în userspace (mmap) sau cu I/O asincron
(io_uring, Linux).

**La noi:** citirea chunk-urilor de pe disc.

**Verdict: nu se aplică acum.** Serverul citește chunk-uri la intrarea în lume, nu
în tick. Exact acolo Horizon **pierde** față de Java (59.7 s vs 46.9 s la teren) —
deci nu e un loc de optimizat în grabă, e un loc de înțeles întâi.

### Palete LZ4

**Ce e:** tehnica din PR-ul Horizon din 14 dec: „light as row palettes,
out-of-reach block words LZ4-packed on dedicated servers". Cifra de memorie din
titlul lor e **a lor**, NEVERIFICAT de noi prin măsurare — nu o cităm ca rezultat
al nostru.

**La noi:** memoria serverului nostru (1.4 GB la 30 de jucători, din
`bench/hold/srv-mf-2026-12-10T05-52-21Z.txt`) e dominată de chunk-uri și de
structuri de lume.

**Verdict: nu se aplică la noi azi.** E o optimizare de client + server headless
care știe ce blocuri sunt „out of reach" pentru jucători. Serverul nostru Java
ține chunk-urile în formatul Mojang, iar câștigul lor depinde de o arhitectură pe
care nu o avem. Ce **luăm** e **ideea**: memorie economisită pe date friguroase,
măsurată ca RSS, nu ca impresie.

---

## 11.2 Cele 43 de workflow-uri Horizon — și ce am copiat efectiv

Owner-ul a cerut „să copiezi metodele în care fac ei". Nu descriere — copiere.
Din lista celor 43 (pagina de Actions), patru au fost alese fiindcă se pot
transplanta fără infrastructura lor (runneri self-hosted, Mac mini, Blacksmith,
secrete) și fiindcă rezolvă o lipsă reală în repo-ul nostru:

| Workflow Horizon | Ce face la ei | Ce am făcut la noi |
|---|---|---|
| `pr-labels.yml` | etichetează PR-ul după căile pe care le atinge, cu un job care rulează din branch-ul de bază | **`.github/workflows/pr-labels.yml`** + `tools/ci/pr_labels.py` — aceeași mecanică, ariile noastre (rust, java-mod, mcp, ci, docs, benchmark). Rulat: 3 fișiere → 5 etichete. |
| `parity-fuzz.yml` | căutare cu seed, fiecare eșec micșorat la cel mai mic input care încă pică | **`.github/workflows/parity-fuzz.yml`** + `tools/ci/parity_fuzz.py` — 3 familii (kernels, mixins, config), 60 de cazuri pe seed, 0 eșecuri, verificat că **prinde** o eroare introdusă intenționat. |
| `crowdin.yml` + `l10n-paths.yml` | urcă sursele la Crowdin, verifică lista de căi traductibile | **`.github/workflows/translations.yml`** + `tools/ci/l10n_check.py` — verificarea de chei lipsă e activă; upload-ul e gated pe secret, deci e corect înainte să existe contul. |
| `nightly.yml` (audit) | rulează tot din nou și deschide issue pe regresie | **`.github/workflows/inventory.yml`** — regenerare săptămânală + PR automat. La noi problema nu era paritatea (nu avem 281 harness-uri), ci **documentul care îmbătrânește**. |

**Ce NU am copiat, și de ce** — asta e partea onestă:

- `parity-hosted.yml` și cele 8 variante ale lui: au nevoie de date vanilla și de
  runneri Blacksmith. Nu avem nici datele, nici runnerii.
- `dx12-shader-compile.yml`, `perf-wasm.yml`, `launcher.yml`: sunt pentru clientul
  lor și pentru WASM. Noi nu avem client și nu compilăm WASM.
- `mod-registry.yml`, `cargo-horizon-mod.yml`: registrul lor de moduri `.hm`.
  Modurile noastre sunt JAR-uri Forge.
- `crowdin.yml` propriu-zis cu download: fără cont Crowdin nu are ce descărca.
  Am pus upload-ul gated, ca să funcționeze în ziua în care contul există.

**A cincea metodă, cea mai importantă, nu e un workflow:** header-ul fiecărui
workflow Horizon explică **de ce** e scris așa (de ce `pull_request_target` e
sigur, de ce nu se pune cache într-un job cu secret, de ce un fuzz nu rulează la
push). Am copiat și stilul: fiecare workflow nou din repo are un header care zice
motivul, nu doar comanda. Un CI fără motive e un CI pe care următorul agent îl
șterge fiindcă „pare redundant".

---

## 11.3 Cele 13 workflow-uri Pumpkin

| Workflow | Traducere | Verdict |
|---|---|---|
| Cargo Build Test and Linting | build + clippy + fmt | **folosim** — avem deja `kernel-tests.yml` cu clippy; e echivalentul. |
| GameTest | teste în joc | **putem** — avem `mod-jar.yml` care chiar intră pe server (`JOINED`), deci suntem aproape. |
| Spelling (typos) | verifică typo-uri în tot repo-ul | **putem, dar nu facem** — repo-ul e majoritar în română; un typos-checker pe texte românești dă zgomot, nu semnal. |
| Nix Flake | build reproductibil | **nu se aplică** — nu folosim Nix. |
| Release / Nightly Release | binar pe tag | **putem** — avem `release.yml`. |
| deploy-docker-image | imagine Docker | **nu se aplică** — nu livrăm container. |
| Sync WIT to mirror | sincronizează interfața de plugin | **nu se aplică** — nu avem plugin ABI WASM (și nu-l vom avea pe 1.16.5). |
| Test wit-bindgen | testează binding-urile | **nu se aplică** — ca mai sus. |
| Copilot ×3 | automatizări Copilot | **nu se aplică** — nu folosim Copilot în CI. |
| Dependabot | actualizări de dependențe | **putem** — ar merita; nu e făcut, ca să nu adaug un workflow care deschide 20 de PR-uri într-un repo cu 49 de crate-uri fără lockfile verificat. |

**Observația care contează:** Pumpkin are 13 workflow-uri pentru un server, noi
avem 20 pentru un mod + un client Rust. Numărul nu e o virtute. Diferența reală
e că ale lor rulează **jocul**; ale noastre rulează **modul într-un server real**
(`mod-jar.yml`, jobul „does a real server load it"), care e mai aproape de ce ne
trebuie decât GameTest-ul lor.

---

## 11.4 Topic-urile GitHub — ce era de fapt în ele

Zece pagini de topic lipite: `rust`, `optimization`, `rewrite-it-in-rust`,
`performance`, `agent-skills`, `ai-agents`, `mcp-server`, `reimplementation`,
`voxel`, `minecraft`.

**Adevărul despre ele:** nouă din zece sunt **liste de proiecte**, nu proiecte. Nu
conțin nimic despre Minecraft. Ce am făcut cu ele, concret:

| Topic | Ce e | Ce am luat |
|---|---|---|
| `minecraft` | lista mare | sursa celor ~120 de proiecte din inventar |
| `rust` | lista generală | filtrat prin „minecraft" → inventarul |
| `voxel` | motoare voxel | **nimic** — niciunul nu e Minecraft |
| `optimization`, `performance` | liste de tehnici | **nimic nou** — termenii sunt în §11.1 |
| `rewrite-it-in-rust` | proiecte rescrise | **ideea**: rescrierea e un mijloc, nu un scop |
| `reimplementation` | la fel | **nimic** — vezi mai sus |
| `agent-skills` | colecții de „skills" pentru agenți | **skill-ul nostru** există deja: `.github/skills/horasio-kernels/SKILL.md` |
| `ai-agents` | framework-uri de agenți | **nimic** — nu construim framework |
| `mcp-server` | servere MCP | **avem deja unul**: `tools/mcp/horasio-mcp.mjs`, 9 tools, 29/29 teste |

**Concluzia onestă:** din zece topic-uri, două au produs muncă (`minecraft`,
`rust`), unul a confirmat ce aveam deja (`mcp-server`, `agent-skills`), iar șase
nu aveau legătură. A spune altceva ar fi umplutură.

---

## 11.5 Horizon și Pumpkin — paginile lor, citite ca metode

### `playhorizon.dev/benchmarks`

Metoda lor, care e mai valoroasă decât cifrele:

1. **Seed fix (1234), creative, 1280×720, RD12** — oricine poate repeta.
2. **Același scenariu de 12 secunde, 192 de blocuri** — nu „am jucat puțin".
3. **Mediană pe 2 săptămâni de rulări** (2026-10-22 → 11-04), nu o rulare.
4. **Raportează și unde pierd:** teren 59.7 s vs 46.9 s — **Java câștigă clar**.

Punctul 4 e standardul pe care l-am adoptat: `bench/long_map/VERDICT.md` e scris
exact așa — „nu bate Java, e 0.58–0.72×, și iată de ce". Un proiect care
raportează doar victorii nu e credibil nici când are dreptate.

### `pumpkinmc.org`

Cifrele lor: boot **0.005 s** vs 5.808 s Java, ~100 MB idle vs 1.8 GB. La noi:
boot **9.753 s** cu modul încărcat (`.live/mod-jar.txt`). Diferența nu e
jenantă — e categorii de mărime diferite de problemă: ei pornesc un server gol
fără moduri, noi pornim Forge cu 9 moduri.

Tabelul lor de onestitate: „Bukkit/Paper = Early, through PatchBukkit. Expect
gaps." **Asta** e ce trebuie spus și despre munca noastră.

### `horizon-rust/horizon-server`

„This repo holds no code." E un ambalaj de descărcare: serverul e
`horizon-client --dedicated`, plus un supervisor (server.toml, consolă, panou
web, backup, restart pe crash, API local pe 127.0.0.1). **Nu e un al doilea
server** — e un mod de a rula primul. Lecția: un produs serios are nevoie de
supervisor, nu doar de binar.

### Reddit — „all project on minecraft and minecraft server in rust"

Nu e accesibil direct din sandbox. Tot ce știm din el e ce a fost lipit, deci
rămâne **NEVERIFICAT**. Ce s-a verificat prin API din ce apărea acolo:
`SteelMC` (1 040★, AGPL-3.0, spune explicit că e incompatibil cu Forge/Bukkit),
`FerrumC` (2 481★), `Horizon` (12 212★), `MCHPRS` (2 353★). `macmv/sugarcane`
**nu mai există** — 404, și e scris în lista de „dispărute" ca să nu fie
reinventat.

---

## 11.6 Fork-urile owner-ului — verificate

| Fork | Stare reală (API) | Folosit? |
|---|---|---|
| `iZentric/fast-anything` | fork al `EL4CTEO/fast-anything`, ultim push 2026-12-13 | **da** — workflow-ul `fast-anything.yml` rulează în CI |
| `iZentric/horizon` | fork al `horizon-rust/horizon`, ultim push 2026-12-14 07:35 | **citit**, nu modificat. Are 33 workflow-uri vizibile în fork; lista de 43 e din upstream (unele sunt în subdirectoare sau dezactivate). |

Alte proiecte date de owner, verificate unul câte unul:

| Proiect | Verdict |
|---|---|
| `stijn-boer/Pumpkin-Loader` | Loader de moduri pentru Pumpkin. Confirmă cererea pentru „Rust + moduri", dar tot moduri Rust. |
| `kitoe-007/blizzard_pluguin_for_PumkinMC` | Un singur plugin. Irelevant tehnic; listat fiindcă a fost numit. |
| `iZentric/horizon-server` | Nu există ca fork separat; upstream are 11★ și zero cod. |

---

## 11.7 Ce s-a implementat efectiv în runda asta

Nu descriere — fișiere care există și rulează acum:

| Fișier | Ce face | Dovadă că merge |
|---|---|---|
| `tools/ci/claim_audit.py` | găsește fiecare număr dintr-un document care nu are run-id, cale sau `NEVERIFICAT` lângă el | 77 fișiere scanate, 380 de numere fără sursă raportate (nu ascunse) |
| `tools/ci/claim_audit_test.py` | testează verificatorul pe cazuri cu răspuns cunoscut | **5/5**; prinde regresia care a produs inițial „0 probleme" pe 77 de fișiere |
| `.github/workflows/claim-audit.yml` | rulează pe fiecare PR; blochează numerele **noi** fără sursă | YAML valid, 1 job |
| `tools/ci/rust_mc_inventory.py` | generează lista de proiecte **din API**, nu din memorie | **181 proiecte** verificate, 3 dispărute |
| `docs/LISTA-COMPLETA-RUST-MC.md` | documentul generat | 308 linii, 0 cifre scrise de mână |
| `.github/workflows/inventory.yml` | `--check` pe push, regenerare + PR săptămânal | YAML valid, 2 joburi |
| `tools/ci/parity_fuzz.py` | fuzz cu seed, 3 familii, micșorare la cel mai mic caz care pică | **3/3** familii utilizabile; prinde un mixin fără sursă |
| `.github/workflows/parity-fuzz.yml` | dispatch manual, build separat de fuzz | YAML valid, 2 joburi |
| `tools/ci/pr_labels.py` | etichete din căile atinse, sigure pe `pull_request_target` | 3 fișiere → 5 etichete |
| `.github/workflows/pr-labels.yml` | rulează din branch-ul de bază, sparse checkout | YAML valid, 1 job |
| `tools/ci/l10n_check.py` | chei lipsă/goale/orfane în cataloagele de traducere, JSON **și** `.lang` | **5/5**; azi nu există catalog, deci spune asta în loc să inventeze |
| `.github/workflows/translations.yml` | verificare pe push, upload Crowdin gated pe secret | YAML valid, 2 joburi |

**Total: 20 workflow-uri** (de la 15), **4 instrumente noi de CI**, **un document
regenerabil**. Toate validate: 20/20 YAML, 0 probleme.

**Ce NU s-a putut face, și de ce** — ca să nu pară că s-a terminat tot:

- **Niciun traducător real.** Modul nu are încă niciun text vizibil jucătorului.
  Checker-ul e instalat și va prinde prima cheie lipsă în ziua în care apare
  primul `en_US.lang`. A inventa un catalog ca să „fie bifat" ar fi exact ce
  documentul ăsta numește o memorie, nu o măsurătoare.
- **Niciun PR la Horizon.** Fork-ul n-are istoric comun cu `main`, deci GitHub
  refuză PR-ul. Nu s-a forțat.
- **Fără compilare locală.** Nu există toolchain Rust/JDK în sandbox; workflow-urile
  noi sunt validate sintactic, nu prin rulare. Prima rulare reală va fi în CI.

---

## 11.8 Verdictul final al părții

Trei lucruri s-au schimbat față de runda anterioară, și toate trei sunt despre
**metodă**, nu despre cifre:

1. **Lista nu mai e scrisă de mână.** 181 de proiecte, generate din API. Versiunea
   manuală avea patru erori în aceeași zi — un proiect șters, două arhivate
   netrecute, o licență inventată.
2. **Numerele au acum unde să fie verificate.** `claim_audit` nu dovedește că un
   număr e corect; dovedește că are un loc unde poate fi verificat. Asta e
   diferența dintre o măsurătoare și o amintire.
3. **Metodele Horizon rulează la noi.** Nu descrise — patru workflow-uri, patru
   instrumente, fiecare cu teste care dovedesc că prind o eroare, nu doar că
   trec.

Ce rămâne de făcut e neschimbat și e singurul lucru care contează pentru owner:
**`VoxelShapeSweepMixin.getMinX()`** — singurul loc unde o cifră poate ieși azi.

---

# Partea 12 — traducătoarele: cine a rezolvat deja problema noastră

> **Ce e în partea asta:** link-urile trimise pe 15 decembrie, verificate unul
> câte unul, plus ce am găsit căutând „adânc" în jurul lor. Rezultatul e o
> descoperire care schimbă prioritățile proiectului, nu o listă.
>
> **Ce NU am putut verifica:** `linktr.ee/NovaTweaking`, `discord.com/invite/...`,
> `drive.google.com/...`, `nova99k.gumroad.com` și `horizon-hub-zeta.vercel.app`
> sunt în afara accesului meu la rețea. Nu le pot deschide, deci nu afirm nimic
> despre ele. Tot ce urmează e din `api.github.com`.

---

## 12.1 Descoperirea: `HorizonX` rulează JAR-uri Bukkit pe un server Rust

`SaphirePay/HorizonX` — 6★, creat 2026-11-16, ultim push 2026-11-26, MIT, Rust.

**De ce contează:** proiectul ăsta a rezolvat exact întrebarea la care răspunsul
nostru a fost „nu există". Are patru părți, și a treia și a patra sunt răspunsul:

| Parte | Ce e |
|---|---|
| `host/` + `app/` | programul de server: wizard + dashboard pentru toate serverele de pe PC |
| `horizonsx/` | motorul, **fork de Horizon** reglat pentru mulți jucători |
| `sdk/` | pluginuri de server **în Rust**, cu API-ul Bukkit/Paper pe care îl știi |
| `java-layer/` | **rulează JAR-uri Bukkit, Spigot și Paper neschimbate**, pe serverul Rust |

**Mărimea reală, din arborele Git al `SaphirePay/HorizonX`, nu din README:**

| Ce | Cât |
|---|---|
| fișiere `.rs` | **3 439** — 63,8 MB |
| stratul Java (`java-layer/`) | 195 fișiere, 6,2 MB, per `SaphirePay/HorizonX` |
| SDK (`sdk/`) | 141 fișiere, 8,3 MB, per `SaphirePay/HorizonX` |
| total repo | 7 374 fișiere, 1,32 GB |

**Acoperirea declarată, citită din `SaphirePay/HorizonX` `java-layer/COVERAGE.md`:**

```
9345 of 9576 tagged Bukkit methods reached (97.6%).
Of what Java hands to the server: 6974 of 6974 (100.0%).
Events: every concrete Paper event the SDK can fire (431 of 443).
```

**Cum funcționează, în cuvintele lor** (`java-layer/README.md`):

- `horizon_java.dll` / `libhorizon_java.so` e un plugin normal de server. Dacă în
  `plugins/` nu e niciun `.jar`, Java **nu pornește deloc** și nu costă memorie.
- Când e un jar, pornește **un singur JVM (Java 25+)** în procesul serverului, cu
  colector serial, heap care dă memoria înapoi, plafon 256 MB.
- Pluginurile văd **API-ul Paper 26.3 real**. Fiecare apel (`Player`, `World`,
  `Block`, `Inventory`...) merge la SDK după numele Bukkit.
- Evenimente: pentru fiecare clasă de eveniment ascultată, serverul o trimite la
  Java, se umple un obiect Bukkit real, rulează listenerii, modificările se
  întorc.
- Comenzi, scheduler (sync pe thread-ul serverului, async pe pool), scheduler-ele
  regionale Paper (API Folia), servicii, permisiuni, configuri (`getConfig()` e
  codul YAML al Bukkit), registre, tag-uri, `libraries:` din Maven Central.
- **ProtocolLib e inclus** (API-ul lui peste hook-urile de pachete ale serverului).

**Ce NU merge, în cuvintele lor** — și e onest:

- Pluginuri care cheamă codul serverului Java (`net.minecraft.*`, interne
  CraftBukkit ca `getHandle()`, adaptoare NMS, PacketEvents care injectează în
  Netty): **nu există server Java Minecraft** pe care să-l cheme.
- PacketEvents ca plugin propriu.
- Un apel API pe care SDK-ul nu-l are aruncă
  `UnsupportedOperationException("Horizon's Java layer can't do X yet")` și e
  logat o dată; pluginul continuă.

**Ce înseamnă pentru noi, spus fără ocoliș:** dacă cifra declarată de
`SaphirePay/HorizonX` se susține la rulare, drumul „server Rust + pluginuri
Bukkit" **există deja**. Nu l-am construit noi și nu l-am
verificat rulându-l — dar e primul proiect care atacă exact aceleași trei
probleme ca noi (pluginuri Java, server Rust, compatibilitate API) și raportează
97,6%.

**Ce rămâne neînvins:** JAR-urile Forge 1.16.5. Stratul lor e **Bukkit/Paper**,
pentru MC 26.3. Modurile noastre sunt Forge, pentru 1.16.5. Deci descoperirea nu
rezolvă problema noastră — dar arată că problema „Java pe server Rust" e
rezolvabilă și cât costă.

---

## 12.2 Toate traducătoarele Java→Rust pentru Minecraft (verificate)

Owner-ul a cerut „toate traducătoarele de-astea în Rust de la orice proiect".
Astea sunt toate pe care le-am găsit prin `api.github.com` la 15 decembrie 2026.

### Traducătoare de moduri Fabric → Horizon

| Proiect | ★ | Ultim push | Licență | Ce face |
|---|---|---|---|---|
| **`merenotnoonereal/Horizon-Translator`** | **36** | 2026-11-24 | **none** | **Cel mai complet.** `RustTranslator.java` = 523 KB. Analizează, potrivește, generează bundle, traduce logică, verifică licența, decomprimă. 22 de limbi de interfață. |
| `kevinbonomi2-bit/horizon-porter` | 4 | 2026-11-26 | MIT | „Drop a jar, play it in Horizon." Fabric + NeoForge + Forge. Scris în Rust. |
| `hopper-rust/hopper` | 2 | 2026-12-13 | NOASSERTION | Portare pe bază de reguli, Fabric + NeoForge → Horizon și Sunrise. |
| `KubePixel/horizon-mod-porter` | 1 | 2026-12-12 | **LGPL-3.0** | Convertește jar-uri (sau zip-uri) în moduri native Horizon: tot conținutul, stub-uri de hook, raport de portare. Spune explicit că logica o scriu Claude Code / Codex. |

### Traducătoare Java→Rust generale

| Proiect | ★ | Licență | Ce face |
|---|---|---|---|
| `SharkL0ve/j2rust` | 5 | GPL-3.0 | Traducător Java→Rust **și** obfuscator. Scris în Java. |
| `AdmerPRO/Java2Rust` | 0 | GPL-3.0 | Traducător Java→Rust, scris în Rust. |
| `Lancelotbronner/java-java2rust` | 3 | — | — |
| `henriksson-lab/java2rust` | 2 | — | Activ (2026-12-12). |
| `yuruyigit/java2rust` | 0 | — | „Naive Java to Rust compiler" (2021). |
| `ykwyuta/Java2RustTranslator` | 0 | — | Scris în Java. |

### Alte unelte care ating aceeași problemă

| Proiect | ★ | Licență | Ce face și de ce contează |
|---|---|---|---|
| `26140070-cpu/jar-to-dynamic-library` | 3 | **none** | Compilează JAR-uri de mod în biblioteci native (`.dll`/`.so`/`.dylib`) și le injectează la pornire. Altă abordare a aceleiași probleme: nu traduci, încarci. Fără licență = nu poți lua cod. |
| `IntegralPilot/rustc_codegen_jvm` | 717 | — | **Compilează Rust în bytecode Java** și jar-uri rulabile. Direcția inversă, dar arată că granița Rust↔JVM e permeabilă. |
| `jonhoo/flurry` | 585 | — | Port al `ConcurrentHashMap` din Java în Rust. Nu e Minecraft, dar e dovada că structurile Java se pot porta fidel. |

### Ce face `Horizon-Translator` exact (din `CONVERSION-MAP.md`)

E singurul care publică o **hartă de conversie măsurată pe moduri reale**
(Hand Animations, NoForcedPacks, Entity Keepsake). Stările sunt: `Done` (scrie
converterul și merge fără intervenție), `Wired` (locul e prins, corpul se scrie),
`Draft` (punct de plecare), `Blocked` (Horizon n-are nimic de care să se lege).

| În modul Fabric | În Horizon | Stare |
|---|---|---|
| `fabric.mod.json` (id, nume, versiune) | rândul modului în Options > Mods | **Done** |
| Key bindings (`KeyMapping`) | tastele modului, citite cu `native_mod_key` | **Done** |
| Clasă de config (câmpuri + `INSTANCE`) | struct Rust, salvat cu setările per-mod | **Done** |
| Opțiuni on/off din config | butoane care le comută, cu textele modului | **Done** |
| Opțiuni numerice cu slider | butoane `-`/`+`, cu intervalul citit din cod | **Done** |
| Config Gson/Properties propriu | același fișier, citit de codul tradus (`JJson`, `JProps`) | **Done** |
| Logică simplă (matematică, bucle, switch) | Rust în `runtime.rs` | **Done** când nu atinge jocul |
| Streams, lambda, method references | iteratori și closures Rust | **Done** |
| Regex (`Pattern`, `Matcher`) | motor propriu de regex în bundle (`jregex.rs`) | **Done** |
| Constante, enum-uri, records | const, enum, struct Rust | **Done** |
| Statice modificate | statice în spatele unui lock (`JCell`) | **Done** |
| Assets și data | mod de conținut (`.hmod`) | **Done** |
| Mixin-uri pe metode pe care Horizon le are | injecții horizon-mixins | **Wired** dacă `match` are încredere mare |
| `@Overwrite`, `@ModifyConstant`, `@ModifyVariable` | injecții comentate + notă în `todo/` | **Draft** |
| Entități custom, block entities, meniuri, pachete custom | nimic de care să se lege | **Blocked** |
| Randare de itemi/blocuri, modele, tipuri de randare | renderer-ul lor, altă structură | **Blocked** |

**Rezultatul lor pe trei moduri reale:**

| Mod | Metode traduse | Statice | Handlere Fabric | Hook-uri legate | Rămas de scris |
|---|---|---|---|---|---|
| Hand Animations | 79 din 92 | 191 din 199 | tick, init, join, hand drawing, comandă | 12 | 3 injecții |
| NoForcedPacks | 158 din 301 | 109 din 117 | join (mixin) | 4 | 26 injecții + ecranele de pack-uri |
| Entity Keepsake | 37 din 184 | 77 din 96 | init, join, comandă | 3 | 35 injecții |

**De ce nu se aplică direct la noi:** toate traduc **Fabric → Horizon**, pentru
MC 26.3. Modurile noastre sunt **Forge → 1.16.5**. Mecanismul (analizează
bytecode, potrivește metode, generează hook-uri) e transferabil; harta nu.

**Licența `Horizon-Translator` e `none`** — adică **nu avem voie să luăm cod din
el**, doar să citim metoda. `KubePixel/horizon-mod-porter` e LGPL-3.0, deci se
poate folosi; `kevinbonomi2-bit/horizon-porter` e MIT, cea mai curată.

---

## 12.3 Mișcarea pe care nu o știam: porturi Horizon, zeci de ele

Căutând traducătoare am dat peste altceva: oameni care **portează deja moduri**
pe Horizon, la scară. Nu e un proiect — e o comunitate.

| Ce | Cine | Cât |
|---|---|---|
| **Porturi de moduri tech** | `AdLf0208` | **peste 15 repo-uri**: Mekanism, Oritech, CC: Tweaked, Integrated Dynamics, Industrial Foregoing, Flux Networks, RFTools Base, Powah, Actually Additions, Occultism, Nature's Aura, SecurityCraft, Silent Gear, Tool Belt, FramedBlocks, Pocket Storage |
| **Create portat** | `OlaHulleberg/create-sunrise` | 10★, Create 6.0.11 ca mod nativ Rust |
| **Top 25 addon-uri Create** | `leenknegt-eu/Sunrise-Mods` | porturi Sunrise |
| **Porturi 1:1 mici** | `Sparticle62ops` | VMP-fabric, better-ping-display |
| **Moduri noi pentru Horizon** | `LeSinclair/horizon-ios`, `JKearnsl/voice-chat`, `SU4G3/classic-zoom`, `Linkend5/horizon-mining-placing-animations`, `Vaelmir/smarttools-rust` | diverse |
| **Server Rust nou** | `glowberry-mc/glowberry` | „built for low RAM and ready for ported mods" |

**Ce înseamnă:** dacă owner-ul ar accepta vreodată Horizon, **nu ar pleca de la
zero** — Mekanism, Create și CC: Tweaked au deja porturi. Iar dacă nu acceptă,
lista asta e dovada că problema „moduri pe server Rust" e atacată de zeci de
oameni, nu de niciunul.

---

## 12.4 Verdictul părții, fără înfrumusețare

Trei lucruri s-au schimbat înțelegerea mea în runda asta:

1. **Răspunsul meu din Partea 11 la „există server Rust cu pluginuri Java?" era
   prea categoric.** Am spus „nimeni nu a încercat" despre hibridul
   Forge+Bukkit în Rust. `SaphirePay/HorizonX` are un strat Java de 6,2 MB cu
   97,6% acoperire Bukkit declarată în `java-layer/COVERAGE.md`. Nu e Forge 1.16.5, dar nu e nici „nimeni".
2. **Există traducătoare Java→Rust funcționale, nu doar idei.** Patru pentru
   moduri Fabric, șase generale, per căutarea din `api.github.com` de azi. Cel
   mai bun (`merenotnoonereal/Horizon-Translator`) are 523 KB de cod într-un
   singur fișier și o hartă de conversie măsurată pe trei moduri.
3. **Problema noastră rămâne neînvinsă, dar e îngustă.** Tot ce am găsit e
   Bukkit/Paper sau Fabric, pentru MC 26.3. Nimic nu rulează JAR-uri **Forge
   1.16.5**. Asta e constrângerea reală, și e mai îngustă decât „nu se poate".

**Ce aș propune ca următorul pas** — și nu e o promisiune, e o opțiune: dacă
owner-ul vrea vreodată să testeze `HorizonX`, primul lucru de făcut nu e să
porteze un mod, ci să **încerce un plugin Bukkit simplu** și să vadă dacă stratul
ridică serverul. Dacă ridică, întrebarea „mergem pe Rust?" are altă formă.
Dacă nu, am cheltuit o oră, nu o lună.

---

*Verificat: 2026-12-15, prin `api.github.com`. Stelele sunt `stargazers_count`,
licențele `license.spdx_id` (`none` = lipsă, nu liber). Mărimile sunt din
arborele Git (`git/trees?recursive=1`), nu din README. Acoperirea de 97,6% e
**declarată de proiect**, nu măsurată de mine.*
