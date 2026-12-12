# Cum facem totul într-o zi, și cum trecem mai mult pe Rust

Două întrebări, un singur plan. Cercetare făcută în decembrie 2026 pe ce fac
alții, nu pe ce mi se pare mie.

---

# PARTEA 1 — Cum testezi o zi într-o zi

## Ce fac ceilalți, și ce au măsurat

### 1. Nu măsura TPS. Măsoară varful de tick.

Cea mai importantă descoperire a cercetării, dintr-un test public pe Paper:

| Boți | tick mediu | **cel mai rău tick** | TPS | CPU |
|---|---|---|---|---|
| 0 | 0.2 ms | 0.4 ms | 20.0 | <4% |
| 10 | 5.3 ms | 14.5 ms | 20.0 | 10–21% |
| 20 | 10.4 ms | **53.7 ms** | **20.0** | 30–56% |
| 30 | 16.5 ms | **73.5 ms** | **20.0** | 59–61% |
| 40 | 23.0 ms | **81.5 ms** | **20.0** | 64–82% |

> „De la 20 de boți în sus, tick-uri izolate treceau de bugetul de 50 ms, și
> jucătorii simt asta ca rubber-banding **chiar dacă TPS citește 20.0**."

**Ce înseamnă pentru noi:** testul nostru a raportat „Can't keep up: 0" și
„100/100 HELD". Dar boții noștri **stăteau pe loc**. Serverul din testul de mai
sus avea 40 de boți care **aleargă și sar**, și la 20 deja avea varfuri de 53 ms.

**Cifra noastră de 100 de jucători nu e comparabilă cu a lor, și e mai
favorabilă decât realitatea.** Asta e prima corecție care trebuie făcută.

### 2. Boții trebuie să facă ceva.

Din issue-ul de load-testing al unui plugin real (Wormhole-X-Treme #523), cinci
scenarii care izolează costuri diferite:

1. **Lume goală** — N porți deschise, zero jucători → costul ticker-elor
2. **Privitori nemișcați** — boți în fața oglinzilor → desenare + proximitate
3. **Rătăcitori** — boți care merg pe căi aleatorii → costul listener-ului de
   mișcare, pe care **fiecare** server îl plătește
4. **Navetiști** — boți în buclă între puncte → tranzit + încărcare chunk-uri
5. **Dezordine** — itemi aruncați, mobi, săgeți → sweep de entități

**Lecția:** „N boți conectați" nu e un test. „N boți care fac X" e un test, și
fiecare X măsoară altceva.

### 3. A/B în aceeași sesiune, nu între rulări.

> „În fiecare scenariu, rulează aceeași lume de două ori în aceeași sesiune: o
> dată **fără** plugin ca martor, o dată cu el. Raportează diferența, nu cifre
> absolute."

**De ce contează:** rulările pe `ubuntu-latest` au puține nuclee și zgomot mare.
Cifrele absolute oscilează. **Doar comparația cu martorul e de încredere.** Exact
ce face `soak_compare.py` — dar el compară între rulări, nu în aceeași sesiune.

### 4. Uneltele care există deja

| Unealtă | Ce face | Limita |
|---|---|---|
| **Sorvia BotSwarm** | până la **1000 de boți**, pathfinding real, până la **1440 min (24h)** per test | cere confirmare de proprietar |
| **StressTest-MC** | scenarii YAML, multi-threading | fără pathfinding |
| **mineflayer** (al nostru) | 100 de boți în 4 procese, merge deja | fără pathfinding |

**Sorvia e exact ce ne trebuie pentru „o zi într-o zi"**: 1000 de boți, 24h,
pathfinding real, și un raport de optimizare cu `/spark`.

---

## Metoda: o zi într-o zi, în 4 ore

Ideea centrală: **nu ai nevoie de 24 de ore ca să afli dacă rezistă 24 de ore.**
Ai nevoie de un **test accelerat** care crește presiunea până cedează, plus un
test de 24h care confirmă.

### Faza A — găsește limita (90 minute)

Rulează scenarii **cu boți care se mișcă**, crescând populația până crapă:

```
20 boți care merg    → tick mediu, tick maxim, RSS
40 boți care merg    → idem
60 boți care merg    → idem
80 boți care sapă    → idem
100 boți care sapă   → idem
```

**Răspunsul căutat:** la ce număr apare primul tick peste 50 ms. Acolo e
capacitatea reală, nu la 100/100 nemișcați.

### Faza B — accelerarea timpului (60 minute)

Degradarea în timp vine din trei surse, și două se pot accelera:

| Sursă | Cum o accelerezi |
|---|---|
| **GC / presiune de heap** | scazi `-Xmx` la jumătate → GC-ul apare de 4× mai repede |
| **Leak de memorie** | rulezi 20 de cicluri de încărcare/descărcare de chunk-uri |
| **Fragmentare** | aceleași 20 de cicluri, măsurând RSS după fiecare |

**Dacă un leak există, apare în 20 de cicluri, nu în 24 de ore.** Un ciclu de
încărcare/descărcare de 2000 de chunk-uri e echivalentul a ore de mers de jucători.

### Faza C — confirmarea (24h, în paralel)

Pornești testul real de 24h **pe orice mașină ai**, în paralel cu A și B. Nu
aștepți rezultatul ca să începi; îl lași să ruleze.

**Așa ai „o zi într-o zi":** A și B îți dau răspunsul în 2.5 ore, C îl confirmă
a doua zi.

---

# PARTEA 2 — Cum trecem mai mult pe Rust

## Ce face Google, și e cea mai bună dovadă că se poate

**Project Skymetal** — portarea Bazel din Java în Rust, anunțată în noiembrie
2026. Cinci reguli care rezolvă exact problema noastră:

### Regula 1: „Fiecare pas trebuie să se plătească singur"

> „Ordonăm migrarea după două reguli: fiecare pas trebuie să se plătească singur
> în RAM, CPU sau mentenanță."

**Traducere pentru noi:** nu portăm un kernel pentru că sună bine. Îl portăm
dacă **măsurătoarea arată** că economisește. Din 13 kerneluri, `long_map` s-a
dovedit **mai lent** decât `fastutil` (0.70×). Ală e corect: nu i se dă caller.

### Regula 2: „Mută felii coerente, nu bucăți mici"

> „Trebuie să mutăm felii coerente împreună, ca să evităm ping-pong-ul costisitor
> peste granița FFI pe căi fierbinți."

**Traducere:** un apel JNI costă ~14–17 ns. Dacă muți o funcție care durează
20 ns, ai câștigat 3 ns. Dacă muți **tot pasul** (1000 ns de calcul), plătești
17 ns o dată. **Felia coerentă e tot ce contează.**

### Regula 3: „Zero-copy, nu serializare"

> „Serializarea sau copierea datelor peste JNI/FFI la fiecare traversare ar
> anula câștigurile de memorie... Folosim un singur layout off-heap pe care
> ambele limbi îl citesc pe loc."

**Traducere:** problema noastră cea mai mare. Matricea de collision sweeps e un
`double[]` — dacă o copiem la fiecare apel, am pierdut. Trebuie `GetPrimitiveArrayCritical`
sau `MemorySegment`, nu `NewDoubleArray`.

### Regula 4: „Implementarea Java rămâne oracolul de adevăr"

> „Un port incremental lasă implementarea Java să acționeze ca oracol continuu
> de adevăr."

**Avem deja asta:** `ParityOracle.java` + `PairSeam.java`. Exact modelul lor.

### Regula 5: „Feature flags pe trepte, nu big-bang"

> „Fiecare piesă portată intră în spatele unor flag-uri pe trepte și poate fi
> lansată incremental, ca să livrăm câștiguri devreme fără să așteptăm 100%."

**Avem:** `BackendSelector.java`. Ne lipsește disciplina de a-l folosi per kernel.

## Avertismentul dur, din cercetare

Benchmark real Pebble/Java vs Rust (tweedegolf):

```
doubleToString, Java pur:      29.9M ops/s
doubleToString, Rust prin JNI:  5.4M ops/s   ← de 5.5× MAI LENT
```

> „Funcția Java pură e de aproape 6 ori mai rapidă decât cea Rust prin JNI.
> Diferența vine aproape sigur din overhead-ul de interacțiune cu librăria
> nativă."

**Și dacă mărești munca per apel:**

```
un double per apel:  Rust mai lent de 5.5×
un array de doubles:  Rust mai rapid de 2×
```

**Asta e tot secretul.** Nu contează că e Rust. Contează **cât de mult faci într-un
singur apel**.

## Planul concret de migrare, în ordinea asta

| Pas | Ce | De ce acum |
|---|---|---|
| 1 | **Profil real pe serverul tău cu 36 moduri** (`/spark`, 50+ jucători) | fără profil, „ce să mutăm" e ghicit |
| 2 | **Mută primul hot spot ca felie coerentă** — tot pasul, nu o funcție | regula 2 |
| 3 | **Zero-copy**: `GetPrimitiveArrayCritical`, nu copiere | regula 3 |
| 4 | **A/B în aceeași sesiune** — martor Java, apoi Rust | doar diferența e de încredere |
| 5 | **Doar dacă e câștig**, următorul kernel | regula 1 |

**Ce NU facem:** nu mai adăugăm kerneluri. 13 e destul. Unul singur legat corect
și dovedit bate treisprezece care numără.

---

# Ce trebuie să existe ca să se poată face

1. **Cele 14 jar-uri `local` din manifestul tău.** Fără ele, profilul e pe un
   server care nu e al tău.
2. **`/spark` pe server** — e ce folosește toată lumea pentru asta, și dă
   metodele fierbinți sortate după timp propriu.
3. **Un martor Java pe același server** — `BackendSelector` poate rula modul în
   mod pur Java (`OXI_NATIVE=0`).

Toate trei sunt disponibile. Ce lipsește e doar decizia de a le face în ordinea
asta.
