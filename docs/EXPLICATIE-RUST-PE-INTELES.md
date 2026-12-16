# Fiecare termen, în ordine — și verdictul nostru

> Owner: „vreau să-mi zici de fiecare cuvânt de mai sus și dacă așa,
> fiecare chestie la început despre optimizarea Rust, după și tot așa."
>
> Deci: **fiecare noțiune**, în ordinea din material, spusă pe românește,
> cu verdictul: **FOLOSIM / PUTEM / NU SE APLICĂ**.
>
> Partea A = optimizarea Rust (prioritatea ta).
> Partea B = fiecare topic GitHub, proiect cu proiect.
> Partea C = site-urile Horizon și Pumpkin, pagină cu pagină.
> Partea D = Reddit.
> Partea E = ce facem, în ordine.

---

# PARTEA A — OPTIMIZAREA RUST, TERMEN CU TERMEN

## A.1 Video 1: „poți face mai multă muncă și totuși mai rapid"

### A.1.1 Contraintuitivul care e adevărat

Teza video-ului: poți scrie un program care **face mai multe operații** și
totuși **termină mai repede**.

De ce e posibil: pentru că „operații" nu e ce te costă. Te costă
**așteptarea după memorie**. Dacă adaugi operații de 1 ns ca să elimini
așteptări de 100 ns, câștigi.

**Verdict: `DE REȚINUT CA PRINCIPIU`.** E exact ce am aplicat azi la
`cramming`: am adăugat o sortare (muncă în plus) ca să înlocuim o buclă
O(n²) de verificări (mult mai multă muncă).

### A.1.2 Cache — ce e

CPU-ul e mult mai rapid decât RAM-ul. Ca să nu stea degeaba, ține datele
aproape, în memorii mici și rapide numite **cache**.

**Verdict: `NOȚIUNE DE BAZĂ`.** Tot ce urmează se sprijină pe ea.

### A.1.3 L1 — 32.000 bytes, ~1 nanosecond

Cel mai apropiat de procesor. Fiecare nucleu are al lui. ~32 KB.

1 ns ≈ o operație simplă de CPU. Deci din L1 citești „instant".

### A.1.4 L2 — ~1 megabyte, 3–4 ns

Mai mult spațiu, puțin mai lent. Fiecare nucleu are al lui.

### A.1.5 L3 — ~16 MB, partajat, 10–15 ns

Mai mare, împărțit între nuclee. Încă de ~10× mai rapid decât RAM.

### A.1.6 DRAM / „main memory" — 16–128 GB, 50–100 ns

RAM-ul propriu-zis. Uriaș, dar **de 50–100 de ori mai lent decât L1**.

**Tabelul care contează:**

| Nivel | Mărime | Latență | Echivalent |
|---|---|---|---|
| L1 | ~32 KB | **1 ns** | 1 operație |
| L2 | ~1 MB | 3–4 ns | 3 operații |
| L3 | ~16 MB | 10–15 ns | 15 operații |
| DRAM | 16–128 GB | **50–100 ns** | **100 operații** |

**Verdict: `CIFRE REALE`.** Sunt cifre de hardware, nu de algoritm. Le-am
pus în `docs/` ca referință.

### A.1.7 „CPU is busy but some time is spent waiting"

CPU-ul poate fi 100% ocupat **și** inutil: ocupat să aștepte.

Se vede doar cu unelte care măsoară **stall-uri**, nu durata totală.

### A.1.8 Exemplul: numără aparițiile fiecărui user ID

```rust
// counts: HashMap<u64, u64>
for id in batch {
    if !counts.contains_key(&id) { counts.insert(id, 0); }
    *counts.get_mut(&id).unwrap() += 1;
}
```

Simplu. Corect. **Și încet la scară** — pentru un motiv care nu se vede
în cod.

### A.1.9 De ce devine încet: mapa nu încape în cache

3 rânduri → mapa e minusculă, stă în L1, merge instant.
**99 de milioane de rânduri, 17 milioane de useri** → mapa are 17M intrări
→ **nu încape în niciun cache** → fiecare incrementare e o excursie în RAM.

### A.1.10 3.9 s prima rulare vs 3.6 s a doua

Prima rulare include citirea de pe disc în RAM (**page cache cold**).
A doua e „caldă" — deci **3.6 s e baseline-ul corect**.

**Lecție de metodă:** dacă măsori prima rulare, măsori discul, nu codul.

**Verdict: `FOLOSIM`.** Bench-urile noastre fac warmup din motivul ăsta.

### A.1.11 `perf stat` — unealta care spune CE face CPU-ul

```bash
perf stat -e cache-misses,cache-references,instructions ./program
```

Nu-ți spune doar „a durat 3.6 s". Îți spune **în ce s-a dus timpul**.

**Verdict: `PUTEM — DAR NU AM FĂCUT-O NICIODATĂ`.**
Nu e instalat în sandbox. Pe VPS-ul de soak ar merge.
**E cea mai mare lipsă de rigoare din proiectul nostru.**

### A.1.12 Rezultatul lui `perf stat`: ~50% așteptare, 16% lucru

- **~50%** din timpul CPU: blocat așteptând date din memorie
- **~16%**: operații efective
- restul: alte stall-uri

Deci codul „rulează" 3.6 s dar **muncește** ~0.6 s.

### A.1.13 76 de milioane de „fetches from main memory"

De 76M ori CPU-ul a trebuit să meargă până în RAM. Pentru 99M rânduri.

Aproape fiecare rând = o excursie de 100 ns = **7.6 secunde de așteptare
cumulată**, împărțită pe nuclee.

### A.1.14 Ideea: împarte rândurile în grupuri mici

Dacă mapa mare nu încape în cache, **fă 4096 de mape mici** care încap.

Numeri o mapă o dată, o arunci, treci la următoarea.

### A.1.15 Funcția de hash — „același ID → același număr"

```rust
let h = hash(user_id);      // determinist
let partition = h & 0xFFF;  // primii 12 biți → 0..4095
```

Proprietatea care face totul să meargă: **determinism**. `hash(7)` e
mereu același număr, deci userul 7 ajunge mereu în aceeași partiție.

### A.1.16 „First 12 bits" → 4096 de grupuri

2^12 = 4096. De ce 12: destule găleți cât să încapă fiecare în cache
(17M / 4096 ≈ 4150 useri per găleată → tabelă de ~64 KB → **încape în L2**).

### A.1.17 „Partitions" — cuvântul pentru găleți

„Partition" = un grup de rânduri care sigur aparțin acelorași useri.

### A.1.18 `consume` / `finish` — cele două faze

- `consume(batch)` — primește rânduri, le pune în partiții (streaming)
- `finish()` — procesează fiecare partiție și dă rezultatul

Deci **nu ții tot în memorie**: acumulezi în găleți, procesezi la final.

### A.1.19 Tabela mică per partiție + „saved hash"

În interiorul unei partiții, tabela e mică. Dar tot trebuie să gestionezi
**coliziuni de hash**: doi useri diferiți pot avea același hash.

Soluția: păstrezi **hash-ul** ca să găsești slotul rapid, apoi **compari
ID-ul real** ca să confirmi. Hash = „unde mă uit", ID = „e chiar el?".

**Verdict: `CONCEPT IMPORTANT`.** E diferența dintre o tabelă de hash
corectă și una care amestecă useri.

### A.1.20 `iterator` / `map` / `extend` — combinația rezultatelor

```rust
groups.extend(partition_counts.into_iter().map(|(id, n)| (id, n)));
```

Aduni rezultatele parțiale în lista finală. **Fără** să ții 17M intrări
vii simultan.

### A.1.21 Rezultatele, exact

| | Înainte | După | Diferență |
|---|---|---|---|
| Prima rulare | 3.9 s | 3.3 s | — |
| **Rerun (baseline)** | **3.6 s** | **2.7 s** | **−25%** |
| Timp blocat pe memorie | ~50% | **23%** | −27 pp |
| Timp lucrând efectiv | 16% | **32%** | **×2** |
| Operații CPU | 11 miliarde | **19 miliarde** | **+70%** |
| Fetches din RAM | 76 M | **26 M** | **−66%** |

### A.1.22 Concluzia care se aplică la noi

> „Sometimes the performance bottleneck isn't the number of operations,
> but rather memory latency."

**Verdict: `NU SE APLICĂ ÎNCĂ` — dar principiul da.**

Un server de MC nu numără 99M rânduri. Face tick-uri de 50 ms cu câteva
mii de entități.

**DAR** `spatial_hash` (kernelul de coliziuni) e exact problema asta:
„care entitate e lângă care". Dacă tabela crește peste 16 MB, iese din L3.
**Nu am măsurat niciodată.** E acțiunea #1 din Partea E.

---

## A.2 Video 2: „Measure, Isolate, Optimize"

### A.2.1 Citatul lui Knuth, complet

> „We should forget about the small inefficiencies, say about 97% of the
> time. **Yet we should not pass up the other opportunities in that
> critical 3%.**"

Citatul tăiat („premature optimization is the root of all evil") e folosit
ca scuză pentru a nu măsura. Originalul spune opusul: **găsește 3%** care
contează și optimizează-l.

**Verdict: `FOLOSIM`** — dar l-am încălcat. `NativeCull` a fost scris
înainte să știm dacă e chemat. Răspuns: **`calls=0`, nimeni nu-l cheamă.**

### A.2.2 Ciclul: Measure → Isolate → Optimize

1. **Measure** — cât durează, unde se duce timpul
2. **Isolate** — care e *cauza*, nu doar simptomul
3. **Optimize** — schimbi **un** lucru
4. **Re-measure** — altfel nu știi dacă ai câștigat sau ai pierdut

**Verdict: `FOLOSIM`** — dar pasul 4 ne-a lipsit la cramming.

### A.2.3 Cele 5 metrici runtime

1. **Latență** (cât durează o operație)
2. **Throughput** (câte pe secundă)
3. **Memorie** (cât ocupă)
4. **CPU** (cât consumă)
5. **Alocări** (câte obiecte creezi — dușmanul GC-ului)

**Verdict: `TOATE 5 NE INTERESEAZĂ`.** La noi, #5 e cel mai important:
fiecare alocare în tick e gunoi pentru GC.

### A.2.4 „Compile time performance"

Dacă scrii o **librărie**, te interesează și cât durează compilarea pentru
utilizatorii tăi.

**Verdict: `NU SE APLICĂ`.** Suntem binar + mod, nu librărie publicată.

### A.2.5 Hyperfine — cronometru cu mediană

```bash
hyperfine './program'
```

Rulează de N ori, dă **mediană** și **deviație standard**, elimină outlieri.

De ce nu `time`: o singură rulare poate fi norocoasă. Mediana nu.

**Verdict: `ECHIVALENT EXISTĂ`.** `bench/results/` are cronometrul lui.
Problema noastră nu a fost lipsa de măsurători — a fost că **măsurătorile
erau stricate** (`ENTERED` numărat de 2×). Hyperfine nu te salvează de un
contor greșit.

### A.2.6 `cargo flamegraph`

```bash
cargo flamegraph -- ./target/release/app
```

Produce un SVG: bare late = funcții care consumă timp. **Vezi unde stai.**

### A.2.7 Capcana: release nu are simboluri

By default `--release` scoate debug info → graficul e plin de `???`.

Fix în `Cargo.toml`:

```toml
[profile.release]
debug = true    # simboluri pentru profilare; NU încetinește codul
```

**Verdict: `NU AM FOLOSIT NICIODATĂ`.** Toate optimizările noastre au fost
ghicite din citit de cod. **Asta e cea mai mare lipsă.**

### A.2.8 Rezultatul flamegraph-ului: 99% în `main`, ~50% în `collect`

- 99% în `main` — normal, `main` conține tot programul
- **~50% în `.collect()`** — asta e informația: o singură linie mănâncă
  jumătate din timp

### A.2.9 dhat — profilare de heap

Îți spune **câte alocări** faci și **de unde vin**, nu doar cât ocupă.

Setup: adaugi `dhat` ca dependență, un feature `dhat-heap`, și un
`#[global_allocator]`. Rulezi → JSON → îl încarci pe dhat.dev.

**Verdict: `PUTEM`.** Nu l-am folosit. Testele noastre `no_alloc` verifică
că **unele** kerneluri nu alocă — dar e o **asercare scrisă de mână**, nu o
măsurătoare. dhat ar arăta **cât** alocă de fapt.

### A.2.10 546 MB alocați, 82% din `collect`

```
Total: 546,000,000 bytes  (~0.5 GB)
  82%  ← .collect()           (~448 MB)
```

**O singură linie = 82% din memorie.**

### A.2.11 `collect()` — dușmanul #1

```rust
// RĂU: 1M linii → 1M Vec-uri
for line in lines {
    let parts: Vec<&str> = line.split(',').collect();  // ← alocare!
    use parts[1];
}

// BUN: iterezi direct, zero alocări
for line in lines {
    let mut it = line.split(',');
    it.next();
    let user = it.next().unwrap();                     // ← 0 alocări
}
```

**De ce e rău:** `Vec` alocă pe heap. 1M linii = 1M alocări + 1M
dezalocări. Fiecare alocare e o căutare de spațiu liber + bookkeeping.

**Verdict: `FOLOSIM` (parțial).** Verificatorul are
`check_every_kernel_proves_no_allocation`, dar în Java (mixin-uri) încă
facem `new` în locuri fierbinți. **Nu am măsurat.**

### A.2.12 460 ms → 300 ms (−35%), 546 MB → 100 MB (−80%)

Scoți `collect`, nimic altceva. **−35% timp, −80% memorie, o linie.**

### A.2.13 „Dev machines / CI pipelines" — muncă inutilă

Dacă știi că unele IP-uri vin din CI/dev, **nu le parsa deloc**.

```
300 ms → 250 ms  (−16%)
```

**Lecția:** cea mai rapidă operație e cea pe care nu o faci.

**Verdict: `PUTEM`.** În serverul nostru: entitățile din chunk-uri
neîncărcate, playerii în spectator, mobii `NoAI` — toate pot fi sărite.
**Nu am implementat filtrele astea.**

### A.2.14 Generics vs dynamic dispatch

```rust
// Static (generics) — compilatorul știe tipul, poate inlina
fn process<T: Read>(r: T) { ... }

// Dynamic (trait object) — lookup în vtable la fiecare apel
fn process(r: &mut dyn Read) { ... }
```

Generics = zero cost. `dyn` = un indirect jump per apel.

**Verdict: `NU SE APLICĂ` direct.** Kernelurile noastre sunt funcții
simple peste slice-uri, fără trait objects.

### A.2.15 Inlining funcțiilor critice

`#[inline]` sau `#[inline(always)]` — sugestie compilatorului să bage
corpul funcției la locul apelului (fără call overhead).

**Verdict: `FOLOSIM DEJA`.** `pack_cell`, `x_bits`, `cell_of`,
`push_delta` au toate `#[inline]`.

### A.2.16 `Cow` (copy-on-write)

```rust
fn normalize(s: &str) -> Cow<str> {
    if s.contains(' ') { Cow::Owned(s.replace(' ', "_")) }
    else { Cow::Borrowed(s) }   // zero copiere dacă nu e nevoie
}
```

„Împrumută dacă poți, copiază doar dacă trebuie."

**Verdict: `NU SE APLICĂ`.** Nu procesăm string-uri în calea fierbinte.

### A.2.17 Rayon — paralelism de date

```rust
use rayon::prelude::*;
lines.par_iter().map(process).sum()
```

Transformă un iterator secvențial în unul paralel **fără să schimbi
logica**. Împarte automat în chunk-uri pe nuclee.

### A.2.18 Dashmap — HashMap concurrent

Un `HashMap` care poate fi scris din mai multe thread-uri simultan
(partiționat intern, lock-uri granulare).

**Verdict Rayon+Dashmap: `IDEA SE APLICĂ`.** La noi: coliziunile pe 1000+
entități s-ar putea împărți pe nuclee. **Nu am încercat.** Dar la tick-uri
de 50 ms, overhead-ul de thread pool poate mânca câștigul — **trebuie
măsurat, nu presupus.**

### A.2.19 `AtomicU64` — contoare fără lock

```rust
static REQUESTS: AtomicU64 = AtomicU64::new(0);
REQUESTS.fetch_add(1, Ordering::Relaxed);   // thread-safe, fără mutex
```

**Verdict: `FOLOSIM DEJA`.** `PacketCompressHook` are `ENTERED`,
`SHADOW_MISMATCH`, `THROWN` ca atomice.

### A.2.20 Rezultatul final al video-ului 2

| Etapă | Timp | Δ | Memorie |
|---|---|---|---|
| Baseline | 460 ms | — | 546 MB |
| Fără `collect` | 300 ms | −35% | 100 MB (−80%) |
| Fără IP-uri dev | 250 ms | −16% | 100 MB |
| + Rayon/Dashmap | **200 ms** | **−20%** | 100 MB |
| **Total** | | **−56.5%** | **−80%** |

### A.2.21 Uneltele async (și de ce nu ne trebuie)

| Unealtă | Ce face | Verdict |
|---|---|---|
| **tracing** | loguri structurate, ierarhice | `NU SE APLICĂ` — kernelurile noastre sunt sincrone |
| **tracing-chrome** | export în Chrome DevTools | `NU SE APLICĂ` |
| **tokio-console** | vezi task-urile async în timp real | `NU SE APLICĂ` — nu avem Tokio |
| **`oha`** (transcris „Ohio") | load testing HTTP | `NU SE APLICĂ` — serverul nu vorbește HTTP |

**Notă de transcriere:** „Ohio" din video e **`oha`**, unealtă de load
testing HTTP scrisă în Rust. Nu are legătură cu statul american.

---

## A.3 Video 3: cele 4 optimizări

### A.3.1 Warm-up-ul: `collect` inutil → 3× mai rapid

```rust
// RĂU: creezi un Vec pe care îl folosești o dată
let sum: f64 = values.iter().map(|v| v*v).collect::<Vec<_>>().iter().sum();

// BUN: nu creezi nimic
let sum: f64 = values.iter().map(|v| v*v).sum();
```

**3× mai rapid** doar ștergând `collect`.

**Lecția:** `collect()` când nu ai nevoie de colecție = memorie + timp
aruncate.

### A.3.2 Exemplul principal: `top_users`

Citește 20M linii de log, găsește **top 10 useri** după numărul de
apariții.

```rust
for line in lines {
    let parts: Vec<&str> = line.split(',').collect();
    let user = parts[1].to_string();       // ← alocare #1
    *counts.entry(user.clone()).or_insert(0) += 1;  // ← alocare #2
}
```

**Baseline: 1.5 s.**

### A.3.3 Optimizarea 1: `String` → `&str`

```rust
// RĂU: HashMap<String, u64>
let user = parts[1].to_string();        // heap allocation per linie
counts.insert(user.clone(), 0);         // încă una (clone)

// BUN: HashMap<&str, u64>
let user = parts[1];                    // doar (pointer, lungime) — 16 bytes pe stack
counts.entry(user).or_insert(0);
```

**De ce merge:** `&str` e o **fereastră** în string-ul deja existent în
memorie. Nu copiază nimic.

**Detaliu care contează:** `&`-urile din fața lui `contains_key`/`get_mut`
dispar — cheia **e deja** o referință.

**Rezultat:** 1.5 s → **1 s** (−30%). **10 alocări** la final (doar cele 10
returnate), în loc de 20M.

```rust
// La final, doar 10 conversii:
ranked.into_iter().map(|(id, n)| (id.to_string(), n)).collect()
```

**Verdict: `NU SE APLICĂ` la noi.** Kernelurile primesc `double[]`/`byte[]`
prin JNI. Nu avem `HashMap<String, _>` în calea fierbinte. (`long_map`
folosește chei `long` — deja optim.)

### A.3.4 Optimizarea 2: `entry()` — un lookup în loc de trei

```rust
// RĂU: 3 hash-uri pentru același ID
if !map.contains_key(&id) { map.insert(id, 0); }  // hash #1
*map.get_mut(&id).unwrap() += 1;                  // hash #2
// (dacă ai verificat și .get() înainte: hash #3)

// BUN: un singur hash
*map.entry(id).or_insert(0) += 1;
```

**De ce:** un `HashMap` **nu ține cheile într-o listă**. Le pune într-un
**tabel de hash**. Fiecare `get`/`contains`/`insert` **recalculează hash-ul**
ca să găsească slotul. Trei apeluri = trei calcule + trei căutări.

`entry()` găsește slotul **o dată**, inserează 0 dacă e gol, și întoarce o
referință mutabilă.

**Rezultat:** −12%.

**Verdict: `DE VERIFICAT`.** Nu am căutat pattern-ul ăsta în codul nostru
Java. **Acțiune de 10 minute** — dar Java nu are `entry()` identic; are
`computeIfAbsent` / `merge`, care fac același lucru.

### A.3.5 Optimizarea 3: `par_iter` — folosește toate nucleele

```rust
use rayon::prelude::*;

let total = lines
    .par_iter()                                    // ← paralel
    .fold(HashMap::new, |mut m, line| {
        *m.entry(user_of(line)).or_insert(0) += 1;
        m
    })
    .reduce(HashMap::new, |mut a, b| {
        for (k, v) in b { *a.entry(k).or_insert(0) += v; }
        a
    });
```

**Cum funcționează, pas cu pas:**

1. `par_iter()` — Rayon împarte lista în chunk-uri
2. `fold` — **fiecare nucleu are propriul HashMap** → zero lock-uri, zero
   așteptare
3. `reduce` — la final, combină mapele (aduni contoarele)

**Punctul cheie:** nu împarți o mapă între thread-uri (ar cere lock-uri).
Dai **fiecărui thread mapa lui** și le unești la sfârșit.

**Rezultat:** 100 ms → **90 ms** pe bucata respectivă. Total: 1.5 s → **sub
200 ms**, adică **>7×**.

*Notă: video zice „drops us from 100 to 90 milliseconds" apoi „1.5 s to
under 200 ms, more than seven times" — cele două se referă la etape diferite
ale măsurării.*

**Verdict: `IDEA SE APLICĂ, IMPLEMENTAREA NU`.** Nu avem cod Rust care să
proceseze liste mari. **DAR** `spatial_hash` ar putea — coliziunile pe 1000
de entități se împart natural pe nuclee.

### A.3.6 Optimizarea 4: `swap_remove` — de 7000 de ori

```rust
// RĂU: păstrează ordinea → mută tot ce e după
sessions.remove(i);

// BUN: pune ultimul element în locul celui șters
sessions.swap_remove(i);
```

**De ce 7000×:**

`Vec` e o zonă **contiguă** în memorie. Dacă ștergi elementul 0 din 1M,
**toate cele 999.999 se mută cu o poziție** — asta e `memmove` de ~8 MB.

`swap_remove` face **o singură interschimbare** de 8 bytes.

**Condiția:** ordinea nu contează. Pentru sesiuni — sigur nu contează.

**Rezultat:** >**7000×**.

**Verdict: `DE VERIFICAT`.** Codul nostru Java folosește `ArrayList.remove()`.
Echivalentul lui `swap_remove`:
```java
list.set(i, list.remove(list.size() - 1));
```
Nu am căutat. **Acțiune reală de 30 min.**

---

## A.4 Video 4: `unsafe` în Polars

**Avertisment înainte de toate:** cele 5 tehnici sunt `unsafe`. Adică
compilatorul **nu te mai protejează**. Dacă greșești, nu primești eroare —
primești **corupție silențioasă** sau **crash aleatoriu**.

### A.4.1 Polars — ce e

Bibliotecă de **dataframe** (tabele cu miliarde de rânduri), alternativa
modernă la pandas. `30×` mai rapid decât pandas în benchmark-uri publicate.

### A.4.2 `unsafe` — ce înseamnă exact

Rust normal verifică la compilare: bounds, lifetimes, ownership, thread
safety. `unsafe` **oprește aceste verificări** pentru un bloc.

Nu înseamnă „cod periculos" — înseamnă **„eu promit, compilatorul crede"**.

**Verdict: `NU FOLOSIM`.** Toate cele 5 tehnici sunt pentru bucle de 100M
elemente. La un tick de 50 ms, o verificare de bounds costă ~1 ns =
0.000002% din buget. **Risc fără câștig.**

### A.4.3 `get_unchecked` — sari peste bounds check

```rust
// Normal: la fiecare iterație verifică i < len
let v = values[i];

// Unsafe: "garantez eu că i < len"
let v = unsafe { *values.get_unchecked(i) };
```

**De ce Polars o face:** 100M rânduri = 100M verificări. Fiecare e un
`cmp` + un `jae` (branch). Branch-urile neprevizibile costă.

**~1000 de utilizări** în Polars.

**Verdict: `NU SE APLICĂ`.** Nu avem bucle de 100M.

### A.4.4 `Vec::with_capacity` + `spare_capacity_mut` + `set_len`

```rust
// RĂU: scrie 100M de zerouri, apoi le suprascrie pe toate
let mut v = vec![0u64; 100_000_000];

// BUN: alocă spațiu, scrie o singură dată, declară lungimea
let mut v = Vec::with_capacity(n);
let spare = v.spare_capacity_mut();      // &mut [MaybeUninit<u64>]
for i in 0..n { spare[i].write(compute(i)); }
unsafe { v.set_len(n); }                 // "garantez că toate n sunt scrise"
```

**Ce economisești:** `vec![0; n]` face **memset** de 800 MB. Apoi îl
suprascrii. Deci ai scris de două ori.

**Pericolul:** dacă **un singur** slot rămâne neinițializat și îl citești →
**undefined behavior**. Nu „eroare" — comportament nedefinit.

**Verdict: `NU SE APLICĂ`.** Nu avem vectori de 100M.

### A.4.5 `MaybeUninit` — ce e

Un tip care spune compilatorului: „memoria asta e alocată dar **nu e
inițializată**". Îți permite să scrii în ea fără ca Rust să presupună că
are o valoare validă.

### A.4.6 `SyncPointer` — partajezi un pointer între thread-uri

```rust
struct SyncPtr<T>(*mut T);
unsafe impl<T> Send for SyncPtr<T> {}
unsafe impl<T> Sync for SyncPtr<T> {}
```

**Contextul:** Polars creează **un singur vector**, apoi dă acces la el din
mai multe thread-uri prin **același pointer brut**. Economisește memorie și
copii (fiecare worker ar trebui altfel să aibă vectorul lui, apoi unite).

**De ce e nevoie de `unsafe`:** `*mut T` e **deliberat** `!Send` și `!Sync`
în Rust — pentru că poate produce **data race**. Polars o forțează pentru
că **știe** că fiecare thread scrie într-o zonă **diferită**.

**Pericolul, în cuvintele video-ului:**
> „if two threads accidentally write to the same memory location at the
> same time, the result is undefined behavior"

**Verdict: `NU SE APLICĂ`.** Kernelurile noastre sunt **stateless** — date
intră, date ies, fără stare partajată. **Asta e o alegere bună de design:**
nu poți avea data race dacă nu ai ce partaja.

### A.4.7 `TrustedLen` — „știm EXACT câți itemi sunt"

```rust
unsafe impl TrustedLen for MyIter {}
```

**Problema:** Rust nu știe exact câți itemi produce un iterator — doar o
**estimare** (`size_hint`). Deci `Vec` **crește incremental** (realocare =
copiere = lent).

`TrustedLen` promite: **lungimea e exactă**. Compilatorul alocă o dată.

**Pericolul:** dacă promiți greșit → UB.

**Verdict: `NU SE APLICĂ`.** Nu avem iteratori proprii.

### A.4.8 `transmute` — reinterpretezi bytes fără copiere

```rust
let ffi_array: FFIArrowArray = unsafe { transmute(rust_array) };
```

**Ce face:** ia aceiași bytes și le **etichetează** cu alt tip. Zero
copiere.

**Cazul real:** Polars ↔ pandas / DuckDB. Trimite o coloană prin FFI
(interfața C). Nu vrea să copieze GB de date — vrea să paseze pointerul.

**Pericolul, în cuvintele video-ului:**
> „transmute validates nothing on its own. It does not check alignment for
> you and it does not check that the bit pattern is valid either. If the
> layout is wrong, you get **silent corruption**."

**Verdict: `NU SE APLICĂ`.** Trecem date prin JNI ca `double[]`/`byte[]`
— JNI face conversia, nu noi prin `transmute`.

### A.4.9 Regula care face totul acceptabil

> „as a consumer of polars, you never have to write unsafe yourself because
> the library is carefully designed to keep all that complexity inside."

**`unsafe` izolat în librărie. Consumatorul nu scrie `unsafe`.**

**Verdict: `PRINCIPIU BUN`.** Dacă vreodată folosim `unsafe`, îl izolăm
într-un singur modul cu teste. Nu îl împrăștiem.

---

## A.5 Tabelul de verdict — toată Partea A

| # | Concept | Verdict | Acțiune |
|---|---|---|---|
| 1 | Cache L1/L2/L3/DRAM | `CIFRE REALE` | referință |
| 2 | Partiționare | `NU SE APLICĂ` (dar `spatial_hash` da) | **măsoară** |
| 3 | `perf stat` | `PUTEM` | **#2 din plan** |
| 4 | Knuth complet | `FOLOSIM` | — |
| 5 | Hyperfine | `AVEM ECHIVALENT` | — |
| 6 | `cargo flamegraph` | `NU AM FOLOSIT` | **#1 din plan** |
| 7 | dhat | `PUTEM` | **#5 din plan** |
| 8 | `collect()` | `FOLOSIM PARȚIAL` | grep în Java |
| 9 | `&str` vs `String` | `NU SE APLICĂ` | — |
| 10 | `entry()` | `DE VERIFICAT` | **#3 din plan** |
| 11 | Rayon `par_iter` | `IDEA DA` | `spatial_hash` |
| 12 | `swap_remove` | `DE VERIFICAT` | **#4 din plan** |
| 13 | `get_unchecked` | `NU SE APLICĂ` | — |
| 14 | `MaybeUninit` | `NU SE APLICĂ` | — |
| 15 | `SyncPointer` | `NU SE APLICĂ` | — |
| 16 | `TrustedLen` | `NU SE APLICĂ` | — |
| 17 | `transmute` | `NU SE APLICĂ` | — |
| 18 | `Cow` / inlining / generics | `FOLOSIM`/`N/A` | — |
| 19 | tracing / tokio-console / oha | `NU SE APLICĂ` | — |
| 20 | Filtre de muncă inutilă (IP-uri dev) | `PUTEM` | filtre entități |

---

## A.6 Ce am găsit aplicând Partea A (măsurat azi, nu teorie)

Aplicând lecția de **partiționare** la `cramming`, am găsit **trei bug-uri
reale** în kernel — toate invizibile pentru că **niciun workflow nu rula
`cargo test` pe `cramming`**.

### Bug 1 — ferestre greșite

Bucla de imperechere parcurgea entități în ordinea id-urilor, dar lista era
sortată pe celule. Două entități în aceeași celulă stau pe poziții
consecutive; pentru `i=2` bucla pornea de la `j=3` și **nu se uita înapoi**.
Mobii suprapuși nu se împingeau deloc.

### Bug 2 — `pack_cell` nu era monoton (cel mai grav)

```rust
cx = 0  ->  0x7FFF_FFFF << 32  =  +9.22e18
cx = 1  ->  0x8000_0000 << 32  =  -9.22e18   ← bitul de semn
```

Sortarea punea **tot estul înaintea vestului**. Și marginile ferestrei
foloseau *aceeași* aritmetică stricată, deci cele două jumătăți ale bug-ului
se validau reciproc.

Fix: cheie construită în `u64` (unde offset-ul e monoton), apoi flip pe
bitul de semn — exact ce transformă ordinea unsigned în ordine signed.

### Bug 3 — `push_delta` nu era vanilla

| separare | vanilla | codul vechi | eroare |
|---|---|---|---|
| 1.0 | 0.05 | 0.05 | — |
| 0.5 | 0.05 | **0.0354** | 29% prea mic |
| 0.1 | 0.05 | **0.0158** | 68% prea mic |

Clampam o **reciprocă** (`1/d2`) în loc de o **distanță** (`max(d, 1.0)`).
Cele două coincid doar la ≥1 bloc — **și orice pereche crammed e sub 1 bloc**.

### Plus: două teste care nu testau ce ziceau

- `a_wrong_slice_length_is_refused`: trimitea o intrare **validă** și
  aștepta eroare. Nu putea trece niciodată.
- `a_batch_of_many_is_decided_correctly`: aștepta `n=100` de la o funcție
  care documentează că întoarce **vizibilele** (33).

### Rezultatul

**215 teste, 0 picate** (run `49245918859` — succes).
Am adăugat `kernel-tests.yml` — `cargo test` pe fiecare kernel, la fiecare
push care atinge `native/`. Fără el, cele trei bug-uri ajungeau în
producție.

---

# PARTEA B — TOPIC-URILE GITHUB, UNUL CÂTE UNUL

Ai lipit **10 pagini de topic** de pe GitHub. Un „topic" nu e un proiect —
e o **etichetă**. Orice repo își poate pune eticheta `minecraft` sau
`optimization`, și GitHub afișează toate repo-urile cu eticheta aia, sortate
după stele.

Deci ce ai lipit nu sunt 10 proiecte, ci **10 rafturi de bibliotecă**. Pe
fiecare raft stau sute de proiecte. Eu trebuie să spun, pentru fiecare raft:
**ce e acolo, și ce e de luat**.

## B.1 `topic: rust`

**Ce înseamnă:** toate repo-urile etichetate „scris în Rust". E cel mai mare
raft — zeci de mii de proiecte.

**Ce e pe pagină:** proiecte generale (tokio, ripgrep, alacritty, deno...),
nu neapărat Minecraft.

**Ce e de luat pentru noi:** **nimic direct.** Raftul ăsta nu spune nimic
despre problema noastră. E ca și cum ai căuta „mașini" și ai primi toate
mașinile din lume.

**Verdict: `RAFT GENERAL — fără acțiune`.**

## B.2 `topic: optimization`

**Ce înseamnă:** repo-uri despre optimizare — fie unelte de profilare, fie
proiecte care se laudă că sunt optimizate.

**Ce e pe pagină:** unelte de benchmark, profilere, colecții de „tips &
tricks", proiecte care au în nume cuvântul „fast".

**Ce e de luat:** **metodologia.** Nu cod. Raftul ăsta e plin de oameni care
au scris „am optimizat X cu 40%" — și jumătate nu au măsurat corect.

**Verdict: `RAFT DE METODĂ — de citit, nu de copiat`.**

## B.3 `topic: rewrite-it-in-rust`

**Ce înseamnă:** mișcarea (și gluma) din comunitate: „rescrie totul în Rust".
A început ca o glumă pe Reddit, a devenit o mișcare reală. Pe raft sunt
**rescrieri** ale unor proiecte existente: `ripgrep` (grep), `bat` (cat),
`fd` (find), `exa` (ls), `zoxide` (cd), `ruff` (flake8), `uv` (pip).

**Ce e de luat:** **dovada că modelul funcționează.** Toate proiectele astea
au înlocuit un instrument vechi pentru că erau **măsurabil mai rapide**.

**Dar și avertismentul:** fiecare a reușit pentru că **avea o interfață
clară** (un CLI, un protocol). Minecraft **nu** are o interfață clară —
are mii de clase Java obfuscate pe care le apelează modurile.

**Verdict: `MODEL CONFIRMAT, dar nu pentru JAR-uri Forge`.**

## B.4 `topic: performance`

**Ce înseamnă:** repo-uri despre performanță — benchmark-uri, profilere,
articole, liste de „awesome performance".

**Ce e pe pagină:** unelte (`hyperfine`, `criterion`, `divan`), colecții de
cunoștințe, proiecte care publică cifre.

**Ce e de luat:** **cultura de a publica cifre.** Raftul ăsta e plin de
proiecte care au în README un tabel „înainte / după". Exact ce ne lipsește
nouă: avem 215 teste verzi, dar **niciun tabel de performanță publicat**.

**Verdict: `CULTURĂ DE LUAT — tabelul înainte/după`.**

## B.5 `topic: agent-skills`

**Ce înseamnă:** „skill-uri pentru agenți AI" — pachete de instrucțiuni și
unelte pe care un agent (ca mine) le poate încărca ca să facă o sarcină
specializată. E un concept nou (2025–2026): în loc să dai agentului tot
contextul, îi dai un „skill" — un folder cu un `SKILL.md` și scripturi.

**Ce e pe pagină:** colecții de skill-uri, framework-uri de agenți, exemple.

**Ce e de luat:** **conceptul de `SKILL.md`.** Un fișier care spune agentului:
„pentru sarcina X, fă pașii ăștia, cu uneltele astea".

**Aplicat la noi:** proiectul are deja `docs/` foarte structurat. Un
`SKILL.md` la rădăcină ar face ca orice agent viitor să știe imediat:
„rulează `kernel-tests.yml`, nu atinge `native/**` fără test, citește
`EXPLICATIE-RUST-PE-INTELES.md` înainte să optimizezi".

**Verdict: `APLICABIL — un fișier, valoare mare pentru agenți viitori`.**

## B.6 `topic: ai-agents`

**Ce înseamnă:** framework-uri și proiecte pentru agenți autonomi — LangChain,
AutoGPT, CrewAI, tool-uri de orchestrare.

**Ce e pe pagină:** framework-uri mari, demo-uri, agenti care scriu cod.

**Ce e de luat:** **nimic pentru serverul de Minecraft.** Raftul ăsta e
despre construirea de agenți, nu despre MC.

**Verdict: `NU SE APLICĂ la produs`.**

## B.7 `topic: mcp-server`

**Ce înseamnă:** **MCP = Model Context Protocol**. Un standard deschis
(inventat de Anthropic, adoptat larg în 2025) prin care un program își
expune funcțiile **unui model AI**. Un „MCP server" e un program care spune:
„am uneltele astea: citește fișier, rulează query, trimite mesaj".

**Ce e pe pagină:** servere MCP pentru tot felul de servicii — GitHub, Slack,
baze de date, sisteme de fișiere.

**Ce e de luat:** **ideea, nu codul.** Un `MCP server` pentru Horasio ar
însemna: agentul poate porni serverul, poate citi TPS-ul, poate rula un
bench, poate opri — fără să atingă shell-ul.

**Verdict: `APLICABIL, dar nu acum`.** Ar fi unelte pentru **noi**, nu
pentru jucători. Nu aduce nicio cifră de performanță. E pe lista lungă.

## B.8 `topic: reimplementation`

**Ce înseamnă:** proiecte care **rescriu un lucru existent** — fie pentru
performanță, fie pentru curățenie, fie pentru învățare. (OpenMW rescrie
Morrowind, OpenTTD rescrie Transport Tycoon, OpenRA rescrie C&C.)

**Ce e de luat:** **metoda de paritate.** Toate proiectele serioase de
reimplementare au un **oracle**: rulează originalul și rescrierea pe același
input și compară. OpenMW are „OpenMW vs Morrowind" tests. Noi avem
`no mismatch / 10.8M` de la Ferrite ca model.

**Verdict: `METODĂ CONFIRMATĂ — oracle-ul e standardul`.**

## B.9 `topic: voxel`

**Ce înseamnă:** motoare de **voxel** — lumi făcute din cuburi mici.
Minecraft e cel mai faimos, dar raftul are zeci: `veloren`, `bevy_voxel`,
`voxel-rs`, editori de voxel.

**Ce e de luat:** **structuri de date pentru lumi.** Cum stochezi 1 km³ de
cuburi fără să explodeze memoria: chunk-uri, paletizare, RLE, octree.

**Aplicat la noi:** generarea de chunk-uri (`worldgen_noise` kernel) și
`spatial_hash` (care e practic un voxel grid pentru entități).

**Verdict: `STRUCTURI DE LUAT — dar avem deja chunk-uri vanilla`.**

## B.10 `topic: minecraft`

**Ce înseamnă:** toate repo-urile MC. Sute de mii.

**Ce e pe pagină:** moduri, plugin-uri, servere, clienți, seed-uri, hărți.

**Ce e de luat:** **nimic direct** — dar e raftul din care am extras
`docs/LISTA-COMPLETA-RUST-MC.md` (194 linii, ~120 proiecte verificate prin
API).

**Verdict: `SURSĂ, nu concluzie`.**

## B.11 Tabelul de verdict — Partea B

| Topic | Ce e | Verdict |
|---|---|---|
| `rust` | tot Rust | `raft general` |
| `optimization` | unelte + laude | `metodă` |
| `rewrite-it-in-rust` | rescrieri celebre | `model confirmat, nu pentru JAR` |
| `performance` | unelte + cifre | `cultura tabelului înainte/după` |
| `agent-skills` | pachete pentru agenți | **`APLICABIL: SKILL.md`** |
| `ai-agents` | framework-uri agenți | `nu` |
| `mcp-server` | protocoale de unelte AI | `aplicabil, dar nu acum` |
| `reimplementation` | rescrieri fidele | **`metodă: oracle`** |
| `voxel` | motoare de cuburi | `structuri, avem deja` |
| `minecraft` | tot MC | `sursă` |

**Concluzia Părții B:** din 10 rafturi, **3** au ceva de luat
(`agent-skills` → `SKILL.md`, `reimplementation` → oracle-ul,
`performance` → tabelul). Restul sunt context.

---

# PARTEA C — SITE-URILE ȘI REPO-URILE, PAGINĂ CU PAGINĂ

## C.1 `playhorizon.dev` — site-ul

### C.1.1 Ce e Horizon

Un **client și server Minecraft rescris în Rust**, pentru MC 26.3 (versiune
modernă). 12 209 stele. LGPL-3.0.

Nu e un mod. E un **înlocuitor complet** — nu pornește JVM-ul, nu încarcă
clase Java.

### C.1.2 `/benchmarks` — pagina de cifre

Asta e pagina care contează pentru noi. Ce publică:

| Metrică | Horizon | Vanilla | Ce înseamnă |
|---|---|---|---|
| **hitches/min** | **242** | **470** | un „hitch" = un frame peste 16.6 ms (60 Hz) |
| **1% lows** | 39 | 29 | FPS-ul din cele mai rele 1% momente — **ce simți de fapt** |
| **FPS mediu** | 209 | 126 | media (mai puțin importantă) |
| **memorie** | 0.8 GB | 2.0 GB | |
| **încărcat teren** | 59.7 s | **46.9 s** | **aici Horizon PIERDE** |

**De ce pagina asta e importantă pentru noi:** e singura sursă publică din
tot corpusul care **publică unde pierde**. Nimeni nu face asta. Toate
celelalte proiecte arată doar cifrele bune.

**Ce luăm, concret:**

1. **Pragul de hitches**, nu media de FPS. Media ascunde problemele. Dacă
   1 frame din 100 are 100 ms, media zice „bine", jucătorul zice „lag".
2. **1% lows** — același motiv, măsurat altfel.
3. **Secțiunea „unde pierdem"** în raportul nostru.

**Verdict: `LUĂM METODA — e cel mai valoros lucru din tot corpusul`.**

### C.1.3 `/docs` — documentația

**`docs/benchmark.md`** — exact cum au măsurat: hardware, seed, durată,
ce au rulat, cum au numărat hitches. **Fără asta, cifrele sunt povești.**

**`docs/telemetry.md`** — ce date trimit acasă și **cum le ștergi**.

**De ce contează telemetry-ul:** un server care trimite date fără să spună
e o problemă de încredere. Horizon documentează explicit. Dacă vreodată
adăugăm telemetrie la Horasio, **trebuie** o pagină echivalentă.

**Verdict: `MODEL DE DOCUMENTAȚIE`.**

### C.1.4 `horizon-rust/horizon-server` — repo-ul de server

**11 stele, 29 octombrie 2026, MIT.** README-ul zice: **„This repo holds
no code."**

Adică: nu există un server separat. Serverul e `horizon-client
--dedicated` + un supervisor. Repo-ul e doar un loc de descărcare.

**Verdict: `NU E UN PROIECT — e o pagină de download`.**

## C.2 `horizon-rust/horizon` — repo-ul, și ce e în Actions

### C.2.1 Ce e în repo, pe scurt

Client + server MC 26.3 în Rust. LGPL-3.0. Ultim push azi.

### C.2.2 Cele **281+ harness-uri de paritate**

Un **harness de paritate** e un test care: ia o intrare, o dă **și**
vanilla-ului **și** rescrierii, și compară rezultatele **bit cu bit**.

281 de harness-uri = 281 de scenarii unde Horizon dovedește că face exact
ce face Minecraft.

**De ce e greu:** Minecraft nu e documentat. Comportamentul e „orice face
codul". Deci paritatea nu se poate citi din specificație — trebuie
**descoperită prin rulare**.

**Ce luăm:** modelul. Noi avem 215 teste care verifică că kernelul face ce
**credem** noi că trebuie. Nu avem **niciun** test care compară cu vanilla
real.

**Verdict: `CEL MAI IMPORTANT LUCRU DE LUAT DIN TOT CORPUSUL`** — dar și
cel mai scump. Un harness real cere să rulezi vanilla și să compari. Noi
nu avem vanilla în CI.

### C.2.3 Workflow-ul `parity` din Actions

Pe pagina de Actions a Horizon ai văzut un workflow numit `parity`. Ce face:

1. Pornește serverul vanilla
2. Pornește serverul Horizon
3. Rulează același scenariu pe amândouă
4. Compară starea lumii / pachetele trimise

**De ce e în Actions și nu local:** pentru că are nevoie de **ambele**
binare, de un seed fix, de un mediu controlat. Dacă îl rulezi local, obții
alt rezultat decât în CI.

**Ce luăm:** ideea de a rula **ambele** în același job. La noi ar însemna:
pornește serverul cu modul, pornește serverul fără, compară.

**Verdict: `DE COPIAT STRUCTURAL — dar cere infrastructură`.**

### C.2.4 Workflow-ul `GameTest`

**`GameTest`** e un framework **din vanilla Minecraft** (introdus de Mojang
în 1.16) pentru teste automate în joc: pui o structură, pui un mob, rulezi
o acțiune, verifici rezultatul.

Horizon îl folosește ca să ruleze **aceleași** teste pe care le rulează
Mojang — deci paritate pe comportament, nu pe cifre.

**Ce luăm:** **avem deja `GameTest` în modpack** (1.16.5 are framework-ul).
Nu l-am folosit pentru teste de performanță. Ar fi calea corectă pentru
„cramming se comportă ca vanilla".

**Verdict: `AVEM UNEALTA, NU O FOLOSIM`.**

## C.3 `pumpkinmc.org` — site-ul

### C.3.1 Ce e Pumpkin

Server Minecraft **scris în Rust**, 13 278 stele, GPL-3.0. MC 26.3.
Alternativa serioasă la Paper/Vanilla, dar fără JVM.

### C.3.2 Cifrele lor de pe site

| Cifră | Pumpkin | Vanilla | De ce |
|---|---|---|---|
| **boot** | **5 ms** | 5.8 s | Rust pornește un binar; Java încarcă JVM + mii de clase |
| **memorie idle** | **~100 MB** | 1.8 GB | fără heap JVM, fără GC |

**5 ms vs 5.8 s = de peste 1000 de ori.** Nu e o optimizare — e
**altă categorie**. Nu poți optimiza un JVM până la 5 ms.

**Verdict: `DOVADĂ, nu țintă`.** Noi rulăm JVM. Nu putem ajunge la 5 ms.
Dar putem afla **cât** din boot-ul nostru e JVM și cât e cod.

### C.3.3 `/tracker` — tracker-ul de paritate

O pagină care numără **ce lipsește** din Pumpkin față de vanilla: câte
blocuri, câte entități, câte mecanici.

**De ce e valoros:** e o **recunoaștere publică a incompletitudinii**. În
loc să zică „suntem gata", zic „ne lipsesc 340 de lucruri, uite lista".

**Ce luăm:** dacă vreodată spunem „kernelurile noastre sunt complete",
ar trebui să avem o pagină echivalentă: **câte funcții vanilla am acoperit
din câte**.

**Verdict: `MODEL DE ONESTITATE`.**

### C.3.4 `/stats` — statistici publice

Câți servere rulează Pumpkin, câți jucători. **Marketing prin dovezi.**

**Verdict: `NU SE APLICĂ`** — nu avem încă utilizatori.

### C.3.5 Tabelul lor de compatibilitate (de pe site)

Site-ul lor spune explicit:

> **Bukkit/Paper** — „Early, through PatchBukkit. **Expect gaps.**"

Adică: **propriul lor site recunoaște** că suportul e incomplet. Asta
confirmă ce am spus: nici Pumpkin nu rezolvă problema plugin-urilor.

**Verdict: `CONFIRMĂ concluzia noastră`.**

## C.4 `Pumpkin-MC/Pumpkin` — repo-ul, și ce e în Actions

### C.4.1 Cele **9 limbaje** de plugin

API-ul lor de plugin trece prin **WASM** (WebAssembly). Un plugin scris în
orice limbaj care compilează în WASM merge: Rust, C, C++, Go, Zig, Python
(prin Pyodide), JavaScript, TypeScript, C#.

**De ce e inteligent:** un API, nouă limbaje. Nu menții 9 SDK-uri — menții
**unul** (WASM) și fiecare limbaj are propriul binding.

**De ce nu ne ajută:** plugin-urile noastre sunt **JAR-uri Java** compilate
pentru Forge. Nu compilează în WASM. Nu se pot rula.

**Verdict: `ARHITECTURĂ BUNĂ, INCOMPATIBILĂ CU NOI`.**

### C.4.2 „Parallel by design"

Scris de la primul commit pentru **mai multe nuclee**. Nu e „am adăugat
thread-uri după" — e „fiecare sistem știe că rulează în paralel".

**Ce luăm:** la noi, kernelurile native sunt deja stateless (perfect
paralele). **Dar** serverul Java care le cheamă e single-thread pe tick.
Asta e limita noastră reală.

**Verdict: `CONFIRMĂ unde e blocajul nostru: în Java, nu în Rust`.**

### C.4.3 `Pumpkin-MC/BotMark` — stress test cu boți

**86 stele, MIT.** Un tool care pornește **N boți** care intră pe server,
se plimbă, și măsoară.

**De ce e exact ce ne trebuie:** avem `azalea` (boți) dar îi folosim doar
pentru soak cu **1** jucător. „Jucători mulți care se plimbă" e scenariul
real și **nu l-am testat niciodată**.

**Verdict: `DE FOLOSIT — acțiunea #2 din plan`.**

### C.4.4 Ce e în Actions la Pumpkin

Pe pagina de Actions ai văzut workflow-uri de test. Structura lor:

- **teste unitare** pe fiecare crate
- **teste de integrare** (pornesc serverul, conectează un client)
- **clippy + fmt** (linting)
- **paritate** — compară cu vanilla

**Ce luăm:** **clippy**. Noi rulăm `cargo test` (din `kernel-tests.yml`)
dar **nu rulăm `cargo clippy`**. Clippy prinde bug-uri care compilează dar
sunt greșite — exact categoria din care am găsit 3 azi.

**Verdict: `ACȚIUNE REALĂ — adaugă clippy în kernel-tests.yml`.**

## C.5 `stijn-boer/Pumpkin-Loader` și `kitoe-007/blizzard_pluguin_for_PumkinMC`

**Pumpkin-Loader:** cineva a scris un **loader de moduri** pentru Pumpkin.
Semn că lumea **vrea** moduri pe servere Rust. Dar tot moduri **Rust**,
nu JAR-uri.

**blizzard_pluguin:** **0 stele**, un plugin. Irelevant — nu e un semnal,
e un om care a încercat ceva.

**Verdict: `CONTEXT — arată cererea, nu rezolvă problema`.**

## C.6 Ferrite, moddedMC-rust, ruffle — restul corpusului

### C.6.1 Ferrite (`ferrumc` sau fratele lui) — proiectul care ne-a dat kernelurile

| Cifră | Ce înseamnă |
|---|---|
| cramming **14 ms → 0.03 ms** | 466× pe un singur hot path |
| entity tick **60 → 21 ms** | la 1000+ mobi |
| **20 TPS @ 31 ms** vs 15.5 @ 64 ms | serverul rămâne la 20 TPS cu de două ori mai mulți mobi |
| redstone **~15×** | pe cascade |
| **0 mismatch / 10.8 M** | oracle: 10.8 milioane de comparații, zero diferențe |

**Ce am luat deja:** modelul JNI (un apel per tick, buffere refolosite) și
**ideea de oracle**. Kernelul de cramming e scris după ei.

**Eșecul lor documentat, care ne privește direct:**
`adjustMovementForCollisions` a fost **abandonat** pentru că „snapshot
materialization cost exceeded the sweep savings" — adică au cheltuit mai
mult ca să pregătească datele decât au economisit din sărituri.

**Exact ce încearcă `VoxelShapeSweepMixin` al nostru.** Merită citit
înainte să insistăm pe el.

**Verdict: `SURSĂ PRINCIPALĂ — și un avertisment scris de ei`.**

### C.6.2 `devmogged/moddedMC-rust` — singurul care rezolvă „Rust + moduri"

**14 stele** (moddedMC), **8** (mmc-engine), creat **2026-11-17**, activ azi.
GPL-3.0. E un **fork Pumpkin**, ramura `moddedmc`.

**Ce face:** server Rust pentru MC 26.3 care rulează **moduri scrise de ei**
(format `.mmc`, cod nativ). Are și un convertor Fabric pentru „un subset
limitat de JAR-uri".

**Cifra lor:** **97 ms vs 10.05 s** la pornire, cu moduri.

**De ce nu rezolvă problema noastră:**

- modurile noastre sunt **JAR-uri Forge 1.16.5**, nu `.mmc` pentru ABI-ul lor
- convertorul acceptă explicit doar „un subset limitat"
- e MC **26.3**, nu 1.16.5: `Create` ar merge, `OptiFine`/`JEI`/`Thermal` nu
- nu are Bukkit/Paper → **niciun plugin**

**Ce ne spune:** „server Rust + moduri" e posibil **doar dacă rescrii
modurile**. E exact ce spuneam, acum cu dovadă publică.

**Verdict: `DOVADĂ PENTRU CONCLUZIE — nu o soluție`.**

### C.6.3 `ruffle-rs/ruffle` — de ce e în listă

**19 084 stele.** Emulator Flash în Rust (înlocuiește Adobe Flash Player).

**Nu e Minecraft.** E în listă pentru că e **etalonul de maturitate** al
unui proiect Rust care rescrie ceva mort: 19k stele, milioane de utilizatori,
implementare completă a unui format proprietar.

**Ce ne învață:** un proiect de rescriere reușește când **formatul e
înghețat** (Flash nu se mai schimbă). Minecraft **se schimbă** la fiecare
versiune — deci rescrierea aleargă după o țintă care fuge.

**Verdict: `CONTEXT — arată de ce Flash a fost rescris și MC nu poate fi`.**

## C.7 Tabelul Părții C

| Sursă | Ce am luat | Verdict |
|---|---|---|
| `playhorizon.dev/benchmarks` | **prag hitches + 1% lows + unde pierdem** | `LUĂM` |
| `playhorizon.dev/docs` | `benchmark.md`, `telemetry.md` | `MODEL` |
| `horizon-server` | nimic (nu are cod) | `nu e proiect` |
| Horizon 281 harness-uri | **modelul de paritate** | `LUĂM (scump)` |
| Horizon `parity` workflow | rulat ambele servere | `structural` |
| Horizon `GameTest` | avem framework-ul, nu-l folosim | `ACȚIUNE` |
| Pumpkin boot 5 ms | dovadă că JVM e costul | `dovadă` |
| Pumpkin `/tracker` | model de onestitate | `MODEL` |
| Pumpkin 9 limbaje WASM | arhitectură bună, inutilă nouă | `nu` |
| Pumpkin BotMark | **N boți care se plimbă** | **`ACȚIUNE #2`** |
| Pumpkin clippy în CI | prinde bug-uri care compilează | **`ACȚIUNE`** |
| Pumpkin-Loader | cerere de moduri pe Rust | `context` |
| **Ferrite** | **modelul JNI + oracle + avertismentul sweep** | `SURSĂ PRINCIPALĂ` |
| **moddedMC-rust** | dovadă: Rust+moduri doar cu moduri rescrise | `dovadă` |
| **ruffle** | etalon de maturitate; format înghețat vs MC care se schimbă | `context` |

---

# PARTEA D — REDDIT

## D.1 „all project on minecraft server in rust"

Un thread unde cineva a întrebat „ce proiecte de server MC în Rust există?"
și oamenii au răspuns.

**Ce apare în thread:** FerrumC, Horizon, MCHPRS, Pumpkin, și **Sugarcane**
(server 1.8–1.18, găzduit pe GitLab, **mort**).

**Ce ne spune:** lista noastră (`LISTA-COMPLETA-RUST-MC.md`, 194 linii)
**coincide** cu ce știe comunitatea. Nu am ratat nimic major.

**Ce NU ne spune:** nimeni nu zice „am rulat moduri Forge pe el". Pentru
că nimeni nu a făcut-o.

**Verdict: `CONFIRMARE EXTERNĂ — lista e completă`.**

## D.2 Mențiunea SteelMC în r/rust

Cineva a postat SteelMC (1 040 stele, AGPL-3.0, generare de chunk-uri).
README-ul lor zice **explicit**:

> „Paper, Bukkit, Fabric, Forge, NeoForge — **incompatible**"

**De ce e important:** nu e o presupunere a noastră. E **declarația
autorilor** unui server Rust matur. Confirmă concluzia din §6 a listei:
un server Rust **nu poate** rula JAR-uri Forge, și autorii o știu.

**Verdict: `DOVADĂ EXTERNĂ PENTRU CONCLUZIA NOASTRĂ`.**

## D.3 Ce nu am putut verifica din Reddit

Thread-urile Reddit **nu se pot citi integral** din sandbox (blocat).
Am folosit doar ce ai lipit tu în mesaj.

**Marcat explicit: `NEVERIFICAT — sursă: textul lipit de owner`.**

---

# PARTEA E — CE FACEM, ÎN ORDINE

## E.1 Acțiuni de 30 de minute (câștig imediat)

| # | Acțiune | De ce | Rezultat așteptat |
|---|---|---|---|
| 1 | `cargo clippy` în `kernel-tests.yml` | prinde bug-uri care compilează | posibil alte bug-uri ca cele 3 |
| 2 | grep `contains_key` + `insert` + `get_mut` pe același ID în Java | `entry()` = −12% gratuit | 0 sau câteva locuri |
| 3 | grep `ArrayList.remove(i)` în bucle | `swap_remove` = până la 7000× | 0 sau câteva locuri |
| 4 | `SKILL.md` la rădăcină | agentul viitor știe regulile | un fișier |

## E.2 Acțiuni de o oră (rigoare)

| # | Acțiune | De ce |
|---|---|---|
| 5 | `cargo flamegraph` pe `spatial_hash` | **nu am făcut-o niciodată**; optimizăm pe ghicit |
| 6 | `perf stat` pe `spatial_hash` | cache misses? dacă da → partiționare |
| 7 | `dhat` pe un kernel | măsoară alocările, nu le asumă |

## E.3 Acțiuni de o zi (infrastructură)

| # | Acțiune | De ce |
|---|---|---|
| 8 | **BotMark-style**: N boți care se plimbă | scenariul real; avem doar 1 jucător |
| 9 | **GameTest** pentru cramming | paritate pe comportament, nu pe cifre |
| 10 | **Prag de hitches + 1% lows** în raport | metoda Horizon, nu a noastră |
| 11 | **Tabel înainte/după** publicat | cultura `performance` |

## E.4 Ce NU facem — și de ce

| Ce | De ce nu |
|---|---|
| **`unsafe` (get_unchecked, MaybeUninit, transmute, TrustedLen, SyncPointer)** | toate pentru bucle de 100M; la 50 ms/tick, bounds check = 0.000002% din buget. Risc de corupție silențioasă fără câștig |
| **Rayon/Dashmap în producție** | tick-ul e single-thread în Java; thread pool-ul ar adăuga overhead fără să poată paralela ce nu e paralel |
| **Rescriere în Rust a gameplay-ului** | ar pierde toate modurile 1.16.5; dovada e SteelMC + Pumpkin, care o spun explicit |
| **MCP server acum** | unelte pentru noi, nu pentru jucători; zero cifră de performanță |
| **`&str` / `Cow` / generics** | nu avem string-uri în calea fierbinte |

## E.5 Ordinea pe care o propun

1. **clippy** (30 min) — poate găsi alte bug-uri ca cele 3 de azi
2. **flamegraph + perf stat** (2 h) — prima dată când **măsurăm** unde se duce timpul
3. **BotMark-style** (1 zi) — scenariul real: mulți jucători
4. **grep-urile** (40 min) — `entry()`, `swap_remove`
5. **GameTest + hitches** (2 zile) — paritate și raportare

**Regula care nu se încalcă:** nicio optimizare fără **o cifră înainte și
una după**. Azi am văzut ce se întâmplă când încalci regula: trei bug-uri
în kernel, invizibile pentru că nimeni nu rula testele.

---

*Verificat: 2026-12-14. Cifrele de proiecte: `docs/LISTA-COMPLETA-RUST-MC.md`
(API GitHub, aceeași zi). Cifrele noastre: `bench/results/`, run
`49245918859`. Ce nu am putut verifica e marcat explicit.*
