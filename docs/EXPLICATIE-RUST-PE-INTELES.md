# Fiecare termen din video-uri — explicat, și dacă îl folosim

> Owner: „vreau să-mi zici de fiecare cuvânt de mai sus și dacă așa
> fiecare chestie la început despre optimizare Rust".
>
> Deci: **fiecare noțiune**, în ordinea din video, spusă pe românește,
> cu verdictul nostru: **FOLOSIM / PUTEM / NU SE APLICĂ**.

---

# PARTEA 1 — Cache-ul (de ce „mai multă muncă" poate fi mai rapid)

## 1.1 Ierarhia de memorie — cifrele

Astea sunt **latențe reale** de hardware. Un „nanosecond" (ns) e cam cât
durează o operație simplă de CPU. Deci dacă memoria răspunde în 100 ns,
CPU stă degeaba cât ar fi putut face 100 de calcule.

| Nivel | Mărime | Latență | Altfel spus |
|---|---|---|---|
| **L1** | ~32 KB | **1 ns** | datele sunt „în mână" |
| **L2** | ~1 MB | **3–4 ns** | încă aproape |
| **L3** | ~16 MB (partajat) | **10–15 ns** | încă acceptabil |
| **DRAM** (RAM) | 16–128 GB | **50–100 ns** | „o excursie" |

**Regula:** dacă datele încap în cache, ești rapid. Dacă nu încap, CPU
așteaptă. Și așteptarea nu se vede în cod — se vede doar în `perf stat`.

## 1.2 „Cache miss"

Un **cache miss** = CPU a cerut o bucată de date care nu era în cache,
deci trebuie să meargă până în RAM. Fiecare miss e o „excursie" de 50–100 ns.

În video: **76 de milioane de excursii** pentru 99 de milioane de rânduri.
Aproape fiecare rând = o excursie. De asta jumătate din timpul CPU era
pierdut pe așteptare.

## 1.3 Partiționarea (ideea centrală a video-ului)

**Problema:** ai 99M rânduri, 17M utilizatori diferiți. Tabelul de numărare
devine uriaș → nu încape în cache → fiecare incrementare e un miss.

**Soluția:** împarte rândurile în **4096 de găleți** după hash-ul ID-ului.

```
hash(user_id) → primii 12 biți → găleata 0..4095
```

Același ID ajunge **mereu** în aceeași găleată. Apoi numeri **o găleată
o dată** — și tabela aceea e mică, încape în L1/L2.

**Rezultatul, care e contraintuitiv:**

| | Înainte | După |
|---|---|---|
| Timp | 3.6 s | **2.7 s** (−25%) |
| CPU blocat pe memorie | ~50% | **23%** |
| Operații făcute de CPU | 11 miliarde | **19 miliarde** (+70%!) |
| Accesări de RAM | 76 M | **26 M** |

**Deci a făcut MAI MULTE operații și a fost mai rapid.** Pentru că a
înlocuit 50 de milioane de așteptări de 100 ns cu operații de 1 ns.

## 1.4 Verdictul nostru: `NU SE APLICĂ (încă)`

Asta e pentru **procesare de date în batch** (99M rânduri o dată).
Un server de Minecraft nu numără 99M rânduri — face tick-uri de 50 ms
cu câteva mii de entități.

**DAR** — principiul **se aplică** la `spatial_hash` (kernelul nostru de
coliziuni). Acolo chiar avem „care entitate e lângă care", și dacă tabela
devine prea mare, începe să iasă din cache. **Nu am măsurat asta niciodată.**

**Ce ar trebui făcut:** un `perf stat` pe kernelul `spatial_hash` cu 1000
de entități, ca să vedem dacă avem cache misses. Dacă da — partiționare.
**Nu am făcut-o.** E o acțiune reală, nu teorie.

## 1.5 `perf stat` — unealta

Comandă Linux care îți spune **ce a făcut CPU-ul**, nu doar cât a durat:

```bash
perf stat -e cache-misses,cache-references,instructions ./program
```

Îți dă: `cache-misses` (câte excursii), `instructions` (câte operații).
Raportul dintre ele = cât de bine folosești cache-ul.

**Verdict: `PUTEM`.** Nu e instalat în sandbox-ul nostru, dar pe VPS-ul
unde rulăm soak-ul ar merge. Nu l-am folosit niciodată. Ar fi prima
măsurătoare cinstită pe kernelurile Rust.

---

# PARTEA 2 — Profilarea (măsoară înainte să optimizezi)

## 2.1 Citatul lui Knuth, complet

> „Premature optimization is the root of all evil."

Citatul e **tăiat** de obicei. Originalul:

> „Ar trebui să uităm de ineficiențele mici, cam 97% din timp. **Dar nu
> trebuie să ratăm celelalte oportunități din acel 3% critic.**"

**Traducere:** problema nu e optimizarea. Problema e să optimizezi
**lucrul greșit**. De aceea primul pas e **măsurătoarea**.

**Verdict: `FOLOSIM`.** Regula asta e deja în proiect: „măsoară întâi".
Dar am încălcat-o de câteva ori (vezi `NativeCull` — scris înainte să
știm dacă cineva îl cheamă; răspunsul: **nimeni**, `calls=0`).

## 2.2 Hyperfine — cronometru pentru comenzi

```bash
hyperfine './program'        # rulează de 10 ori, dă mediană + deviație
```

De ce nu `time`: Hyperfine rulează **de mai multe ori**, scoate outlierii,
îți dă **mediană** și **deviație standard**. Ca să știi dacă diferența e
reală sau zgomot.

**Verdict: `PUTEM`, dar avem deja.** `bench/results/` are propriul
cronometru. Problema noastră nu a fost lipsa de măsurători — a fost că
**măsurătorile erau stricate** (contorul `ENTERED` numărat de două ori).
Hyperfine nu te salvează de un contor greșit.

## 2.3 `cargo flamegraph` — unde se duce timpul

![cum arată](despre: un SVG cu bare late = funcții lente)

Îți arată **procentul de timp per funcție**. Bara lată = acolo stai.

**Capcană:** by default build-ul `release` **nu are simboluri** → graficul
e plin de `???`. Trebuie adăugat în `Cargo.toml`:

```toml
[profile.release]
debug = true   # simboluri pentru profilare, nu încetinește codul
```

**Verdict: `NU AM FOLOSIT NICIODATĂ`.** Toate optimizările noastre au
fost ghicite din citit de cod, nu din profilare. **Asta e o lipsă reală.**
Dacă owner-ul vrea „ca la companie mare", asta e primul lucru lipsă.

## 2.4 dhat — profilare de memorie (heap)

Îți spune **câte alocări** faci și **de unde vin**.

În video: aplicația aloca **546 MB** pentru o singură rulare.
**82% venea din `collect()`** — o singură linie.

**Verdict: `PUTEM`.** Nu l-am folosit. La noi, `no_alloc` testele
verifică deja că unele kerneluri nu alocă — dar e o **asercare**, nu o
măsurătoare. dhat ar arăta **cât** alocă de fapt.

## 2.5 `collect()` — dușmanul #1

```rust
// RĂU: alocă un Vec nou pentru fiecare linie = 1M alocări
for line in lines {
    let parts: Vec<&str> = line.split(',').collect();  // ← 1M Vec
    use parts[1];
}

// BUN: iterezi direct, zero alocări
for line in lines {
    let mut it = line.split(',');
    it.next();
    let user = it.next().unwrap();                     // ← 0 alocări
}
```

**Rezultat:** 460 ms → 300 ms (**−35%**) și 546 MB → **100 MB** (−80%).

**Verdict: `FOLOSIM` (parțial).** Verificatorul nostru are
`check_every_kernel_proves_no_allocation`. Dar în codul Java (mixin-uri)
încă facem `new` în locuri fierbinți. Nu am măsurat.

## 2.6 `tracing` / `tokio-console` / `oha`

| Unealtă | Ce face | Verdict |
|---|---|---|
| **tracing** | loguri structurate pentru cod async | `NU SE APLICĂ` — nu avem cod async în kerneluri |
| **tokio-console** | vezi task-urile async în timp real | `NU SE APLICĂ` — idem |
| **oha** | load testing HTTP | `NU SE APLICĂ` — nu avem HTTP |

Transcrierea zice „Ohio" — e **`oha`**, o unealtă de load testing.
Nu are legătură cu noi: serverul nostru nu vorbește HTTP.

---

# PARTEA 3 — Optimizări de cod (cele 4 din video)

## 3.1 `&str` în loc de `String` ca cheie de tabel

```rust
// RĂU: 20M linii = 20M String-uri pe heap + 20M clone
let mut counts: HashMap<String, u64> = HashMap::new();
let user = parts[1].to_string();       // ← alocare
counts.insert(user.clone(), 0);        // ← încă o alocare

// BUN: cheia e o "fereastră" în textul deja existent
let mut counts: HashMap<&str, u64> = HashMap::new();
let user = parts[1];                   // ← zero alocări
```

**De ce merge:** `&str` e doar `(pointer, lungime)` — 16 bytes pe stack.
`String` e un heap allocation. 20M × 2 alocări = 40M alocări evitate.

**Rezultat:** 1.5 s → **1 s** (−30%). **10 alocări** la final, în loc de 20M.

**Verdict: `NU SE APLICĂ` la noi.** Kernelurile noastre primesc
`byte[]`/`double[]` prin JNI, nu string-uri. Nu avem `HashMap<String, _>`
în calea fierbinte. (Am verificat: `long_map` folosește chei `long`.)

## 3.2 `.entry()` — un lookup în loc de trei

```rust
// RĂU: 3 hash-uri pentru același ID
if !map.contains_key(&id) { map.insert(id, 0); }
*map.get_mut(&id).unwrap() += 1;
//   ^ hash 1        ^ hash 2      ^ hash 3

// BUN: un singur hash
*map.entry(id).or_insert(0) += 1;
```

**De ce:** HashMap nu ține cheile într-o listă — le pune într-un tabel
după hash. Deci **fiecare** `get`/`contains`/`insert` recalculează hash-ul.
Trei apeluri = trei calcule.

**Rezultat:** −12%.

**Verdict: `DE VERIFICAT`.** Nu am căutat `contains_key` + `insert` +
`get_mut` pe același ID în codul nostru Java. **Acțiune de 10 minute.**

## 3.3 Rayon — `par_iter` (folosește toate nucleele)

```rust
use rayon::prelude::*;

let total: HashMap<&str, u64> = lines
    .par_iter()                                    // ← paralel!
    .fold(HashMap::new, |mut m, line| { /* numără */ m })
    .reduce(HashMap::new, |mut a, b| { /* combină */ a });
```

**Cum funcționează:** Rayon taie lista în bucăți, dă fiecare bucată unui
nucleu. **Fiecare nucleu are propriul tabel** (fără lock-uri, fără așteptare).
La final, `reduce` le combină.

**Rezultat:** 1.5 s → **0.9 s**. **7× mai rapid** decât originalul.

**Verdict: `NU SE APLICĂ` (dar e o idee bună).** Nu avem cod Rust care să
proceseze liste mari. **DAR** — `spatial_hash` ar putea: coliziunile pe
1000 de entități s-ar putea împărți pe nuclee. Nu am încercat.

## 3.4 `swap_remove` vs `remove` — de 7000 de ori

```rust
// RĂU: șterge elementul 0 din 1M → 999.999 de elemente se mută cu o poziție
sessions.remove(i);

// BUN: pune ultimul element în locul celui șters, apoi trunchiază
sessions.swap_remove(i);
```

**De ce 7000×:** `remove` mută tot ce e după index. Dacă ștergi primul
element din 1M, mută 999.999. `swap_remove` face **o singură interschimbare**.

**Condiție:** ordinea nu contează. Dacă contează — nu poți folosi asta.

**Verdict: `DE VERIFICAT`.** Codul nostru Java folosește `ArrayList.remove()`.
Unde ștergem entități din liste, `swap_remove` echivalent ar fi
`list.set(i, list.remove(list.size()-1))`. Nu am căutat. **Acțiune reală.**

---

# PARTEA 4 — `unsafe` în Rust (ce face Polars)

Aici trebuie o avertizare: **toate cele 5 sunt `unsafe`.** Adică
compilatorul nu te mai protejează. Dacă greșești, nu primești eroare —
primești **corupție silențioasă** sau **crash aleatoriu**.

## 4.1 `get_unchecked` — sare peste verificarea de bounds

```rust
// Normal: verifică la fiecare iterație dacă i < len
let v = values[i];

// Unsafe: "garantez eu că i < len"
let v = unsafe { *values.get_unchecked(i) };
```

100M rânduri = 100M verificări inutile. Polars are ~1000 de astfel de
locuri.

**Verdict: `NU SE APLICĂ`.** Nu avem bucle de 100M. Iar la noi, o
verificare de bounds costă 1 ns — nimic față de un tick de 50 ms.

## 4.2 `MaybeUninit` — alocă fără să inițializezi cu zero

```rust
// RĂU: scrie 100M de zerouri, apoi le suprascrie pe toate
let mut v = vec![0u64; 100_000_000];

// BUN: alocă, scrie o singură dată, apoi declară lungimea
let mut v = Vec::with_capacity(n);
let spare = v.spare_capacity_mut();      // &mut [MaybeUninit<u64>]
for i in 0..n { spare[i].write(compute(i)); }
unsafe { v.set_len(n); }                 // "garantez că toate n sunt scrise"
```

**Pericolul:** dacă **un singur** slot rămâne neinițializat și îl citești
→ **undefined behavior**. Nu „eroare" — comportament nedefinit.

**Verdict: `NU SE APLICĂ`.** Nu avem vectori de 100M în kerneluri.

## 4.3 `SyncPointer` — partajezi un pointer între thread-uri

```rust
struct SyncPtr<T>(*mut T);
unsafe impl<T> Send for SyncPtr<T> {}   // "garantez eu că e sigur"
unsafe impl<T> Sync for SyncPtr<T> {}   // "garantez eu că e sigur"
```

**De ce:** Rust interzice by default trimiterea de pointeri raw între
thread-uri (poți face data race). Polars o forțează pentru că **știe** că
fiecare thread scrie într-o zonă diferită.

**Pericolul:** „un loc foarte comun de bug-uri". Doi thread-uri scriu în
aceeași memorie → UB.

**Verdict: `NU SE APLICĂ`.** Kernelurile noastre sunt **stateless** —
date intră, date ies, fără stare partajată. Asta e o alegere bună de
design: nu putem avea data race pentru că nu avem ce partaja.

## 4.4 `TrustedLen` — „știm exact câți items sunt"

```rust
unsafe impl TrustedLen for MyIter {}
// promisiune: size_hint() e EXACT, nu o estimare
```

Permite `Vec` să aloce exact o dată, în loc să crească incremental
(realocare = copiere = lent).

**Verdict: `NU SE APLICĂ`.** Nu avem iteratori proprii.

## 4.5 `transmute` — reinterpretezi bytes fără copiere

```rust
let ffi_array: FFIArray = unsafe { transmute(rust_array) };
```

**Ce face:** ia aceiași bytes și le pune alt tip. Zero copiere.

**Pericolul:** `transmute` **nu verifică nimic** — nici aliniere, nici
dacă bit pattern-ul e valid. Layout greșit → **corupție silențioasă**.

**Verdict: `NU SE APLICĂ`.** Trecem date prin JNI ca `double[]`/`byte[]`,
nu prin struct-uri reinterpretate.

---

# PARTEA 5 — Ce au făcut proiectele reale (și ce am luat)

## 5.1 Pumpkin (13 278 ★, GPL-3.0)

| Cifră | Ce înseamnă |
|---|---|
| **boot 5 ms vs 5.8 s** | vanilla încarcă JVM-ul + mii de clase; Rust pornește un binar |
| **~100 MB idle vs 1.8 GB** | fără JVM heap, fără GC |
| **plugin API în 9 limbaje** | prin WASM — un API, nouă limbaje |
| **„parallel by design"** | scris pentru mai multe nuclee de la primul commit |

**Ce am luat:** metoda de raportare (cifre pe hardware real, nu promisiuni)
și dovada că „fără JVM" e cu 2000× mai rapid la boot.

**Ce NU putem lua:** serverul. Nu rulează moduri Forge.

## 5.2 Horizon (12 209 ★, LGPL-3.0)

| Cifră | Ce înseamnă |
|---|---|
| **242 vs 470 hitches/min** | un „hitch" = un frame mai lent de 16.6 ms (60 Hz) |
| **1% lows: 39 vs 29** | FPS-ul în cele mai rele momente — ce simți de fapt |
| **209 vs 126 FPS** | media |
| **0.8 GB vs 2.0 GB** | memorie |
| **281–300+ harness-uri de paritate** | teste care compară cu vanilla |

**Ce am luat:** **metoda**. Cifre pe hardware real, cu metodă scrisă
(`docs/benchmark.md`), **inclusiv unde pierd** (59.7 s vs 46.9 s la
încărcat teren). Asta e onestitatea pe care o cerem de la noi.

**Ce NU putem lua:** clientul/serverul. MC 26.3, nu 1.16.5.

## 5.3 Ferrite (deja aplicat)

| Cifră | Ce înseamnă |
|---|---|
| cramming **14 ms → 0.03 ms** | 466× pe un singur hot path |
| entity tick **60 → 21 ms** | la 1000+ mobi |
| **20 TPS @ 31 ms** vs 15.5 @ 64 ms | serverul rămâne la 20 TPS cu de două ori mai mulți mobi |
| **redstone ~15×** pe cascade | |
| **0 mismatch / 10.8M** | oracle: la 10.8 milioane de comparații, zero diferențe față de vanilla |

**Ce am luat:** **oracle-ul** și modelul JNI (un apel per tick, buffere
refolosite). Am scris deja kernelul de cramming.

**Eșecul lor documentat:** `adjustMovementForCollisions` abandonat —
„snapshot materialization cost exceeded the sweep savings". **Exact ce
încearcă `VoxelShapeSweepMixin` al nostru.** Merită citit înainte să
insistăm.

## 5.4 moddedMC-rust (14 ★, creat 2026-11-17)

**97 ms vs 10.05 s** la pornire, cu moduri. Dar modurile sunt `.mmc`
(cod nativ scris de ei), nu JAR-uri Forge.

**Ce ne spune:** „server Rust + moduri" e posibil **doar dacă rescrii
modurile**. Exact ce spuneam.

---

# PARTEA 5.5 — Ce a ieșit din lecțiile astea, azi (măsurat, nu teorie)

Aplicând lecția de partiționare la `cramming`, am găsit **trei bug-uri reale**
în kernel — și ambele erau invizibile pentru că *niciun workflow nu rula
`cargo test` pe `cramming`*.

## Bug 1 — ferestre greșite (corectitudine)

Bucla de imperechere parcurgea entități în ordinea id-urilor, dar lista era
sortată pe celule. Două entități din aceeași celulă stau pe poziții sortate
consecutive; pentru `i=2` bucla pornea de la `j=3` și **nu se uita înapoi**.
Mobii suprapuși nu se împingeau deloc.

## Bug 2 — `pack_cell` nu era monoton (cel mai grav)

```rust
// vechi: (cx + 2^31) & 0xFFFFFFFF, shiftat sus 32
cx = 0  ->  0x7FFF_FFFF << 32  =  +9.22e18
cx = 1  ->  0x8000_0000 << 32  =  -9.22e18   ← bitul de semn
```

Deci sortarea punea **tot estul înaintea vestului**. Fereastra de imperechere
conținea entități greșite. Și marginile ferestrei erau construite cu *aceeași*
aritmetică stricată, deci cele două jumătăți ale bug-ului se validau reciproc.

**Fix:** cheia se construiește în `u64` (unde offset-ul e monoton), apoi se
flipează bitul de semn — exact ce transformă ordinea unsigned în ordine signed.

## Bug 3 — `push_delta` nu era vanilla

| separare | vanilla | codul vechi | eroare |
|---|---|---|---|
| 1.0 | 0.05 | 0.05 | — |
| 0.5 | 0.05 | **0.0354** | 29% prea mic |
| 0.1 | 0.05 | **0.0158** | 68% prea mic |

Vanilla: `d2 = dx²+dz²`, `sqrt`, `max(distanță, 1.0)`, `0.05/distanță`.
Codul vechi: `max(|dx|,|dz|)`, `sqrt`, **clampa reciproca** `1/d2` la 1.0.

Clamparea unei reciproce nu e clamparea unei distanțe. Cele două coincid doar
la ≥1 bloc — și **orice pereche crammed e sub 1 bloc**. Mobii înghesuiți
primeau o treime din push-ul vanilla și drifteau unul în altul.

## Plus: două teste care nu testau ce ziceau

- `a_wrong_slice_length_is_refused`: trimitea o intrare **validă** și aștepta
  eroare. Nu putea trece niciodată.
- `a_batch_of_many_is_decided_correctly`: aștepta `n=100` de la o funcție care
  documentează că întoarce **vizibilele** (33). Aștepta exact regresia pe care
  valoarea de retur fusese schimbată să o prevină.

## Cifra care contează

**14 teste în cramming, 0 picate. Toate kernelurile, 0 picate.**

Înainte: 6 picate în cramming, 1 în entity_cull, iar cramming **nu rula deloc
în CI**. Am adăugat `kernel-tests.yml` — `cargo test` pe fiecare kernel, la
fiecare push care atinge `native/`. Fără el, cele trei bug-uri ar fi ajuns în
producție.

---

# PARTEA 6 — Ce trebuie făcut, în ordine

| # | Acțiune | De ce | Efort |
|---|---|---|---|
| 1 | **`cargo flamegraph`** pe kernelul cel mai fierbinte | Niciodată făcut. Optimizăm pe ghicit. | 1 h |
| 2 | **`perf stat`** pe `spatial_hash` | Vedem dacă avem cache misses. Dacă da → partiționare. | 1 h |
| 3 | **Caută `contains_key` + `insert` + `get_mut`** pe același ID | −12% gratuit dacă există | 10 min |
| 4 | **Caută `ArrayList.remove(i)`** în bucle | `swap_remove` = până la 7000× | 30 min |
| 5 | **dhat** pe un kernel | Măsoară alocările, nu doar le asumă | 1 h |

**Ce NU facem:** `unsafe`. Toate cele 5 tehnici din Polars sunt pentru
bucle de 100M elemente. La un tick de 50 ms, o verificare de bounds
costă 1 ns — adică 0.000002% din buget. Risc (corupție silențioasă)
fără câștig.

---

*Sursa cifrelor: transcrierea video-urilor (Get Rusty / „Let's Get Rusty"),
plus `playhorizon.dev/benchmarks`, `pumpkinmc.org`, și README-ul Ferrite.
Cifrele noastre: `bench/results/`.*
