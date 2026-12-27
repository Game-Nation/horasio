# Unde e maximul Rust, și de ce nu e unde pare

Scris 2026-12-12, după ce întrebarea „până unde e maximul" a fost pusă de trei
ori. Documentul ăsta nu e o promisiune: e ce s-a **măsurat**, ce s-a **legat**,
ce s-a **refuzat**, și ce urmează. Fiecare cifră are un fișier de unde vine.

---

## 1. Regula, măsurată o dată, valabilă pentru toate

`bench/results/kernel-java-vs-rust.txt` și `bench/live/spark-2026-12-10.md`:

| caz | java | rust | rust vs java |
|---|---|---|---|
| apel scalar (un obiect, un rezultat) | 33.10 ms | 56.38 ms | **0.59× — pierde** |
| apel pe lot mic (batch, dar sub prag) | 33.10 ms | 38.13 ms | **0.87× — pierde** |
| packet de 1 KiB | — | — | **5.24×** |
| chunk de 64 KiB | — | — | **3.62×** |

**Deci:** Rust nu e mai rapid. Rust **pe loturi mari și contigue** e mai rapid.
Diferența nu vine din limbaj, vine din faptul că JNI costă ~50–70 ns pe apel, iar
un lot amortizează costul ăla la nesfârșit și permite vectorizare.

Consecința practică e o regulă de triaj: un candidat intră în Rust **numai** dacă
(a) are un lot, (b) elementele stau în tablouri primitive pe care Java le deține
deja, (c) rezultatul e un tablou sau un număr mic, nu obiecte de-ale Javei.

**CORECȚIE (2026-12-13), cu cifre de pe serverul real.** Regula spunea „lot de cel
puțin câteva zeci de elemente", pe baza pragului 0.87× măsurat pe un lot mic.
Măsurătoarea de pe serverul cu pack-ul complet dă altceva:

```
traversare JNI  28.62 ns      operație Java  21.46 ns
native           0.04 ns/elem Java           16.11 ns/elem
28.62 + 0.04n < 21.46 + 16.11n  =>  n > 0.45
```

Adică native câștigă de la **primul element**, dacă operația costă ~16 ns. Pragul
nu e o constantă: e `(cost_JNI − cost_apel_Java) / (cost_Java_pe_elem −
cost_native_pe_elem)`, și devine mare doar când operația per element e ieftină.
Un kernel care face 2 ns/elem are nevoie de ~50 de elemente; unul care face 16 ns
are nevoie de unul.

Lesson: „loturi de zeci" era derivat dintr-un singur punct de măsurătoare, iar
punctul acela era un apel scalar de control, nu un lot real. Regula a fost
prea strictă și a costat candidati refuzați degeaba.

---

## 2. Ce s-a legat efectiv pe calea de server

Un singur kernel, și abia acum: **`entity_cull`** — frustum culling pe lot, un apel
per jucător per tick.

Are toate trei proprietățile: lot de entități (zeci–sute), șase `double` per
entitate într-un `double[]` care există deja, ieșire un `byte[]` de 0/1. Plus un
lucru pe care niciun alt candidat nu îl avea: **un oracol Java** care calculează
aceeași funcție, ca să poată fi comparat pe date reale, nu doar pe cele de test.

Starea, exact:

- `NativeCull.java` — legătura JNI, buffere refolosite, `poison()` la primul
  dezacord, `selfTest()` cu nouă boxe și un răspuns numărat de mână (5 din 9).
- `CullHook.java` — oracolul Java, scris după **aceeași** convenție ca Rust:
  strict `< 0` (vanilla culează doar strict negativ) și `>= 0` pe normală (nu
  `> 0`, care ar fi un dezacord de un bit pe planuri axiale).
- Rust: `cross_language_case::nine_boxes_five_visible` — același caz, același
  număr, în cealaltă limbă. **Trece pe runner** (`test ... ok`).
- `NativeCull.selfTest()` se rulează la shutdown; dacă diferă, kernelul e
  otrăvit și eroarea e tipărită.

**Ce încă NU e dovedit:** că `cullEntities` a fost chemat pe un server real. Am
repetat greșeala de la `SweepKernelHook` — hook scris, kernel nechemat, contor
care spune „NEVER FIRED". Verdictul onest e în `CullHook.stats()`, și abia
rularea care îl arată diferit de zero închide întrebarea.

---

## 3. Ce e refuzat, și de ce (ca să nu se mai încerce)

| candidat | de ce NU | dovada |
|---|---|---|
| `AbstractBlockState` (rang 1, 4.07%) | obiectele sunt ale Javei; JNI ar trebui să le citească prin reflection pe cea mai fierbinte cale | `docs/HOTSPOTS.csv` |
| `long_map` | 0.70× — pierde clar | `bench/results/` |
| apeluri scalare (orice kernel apelat per obiect) | 0.59× | măsurat |
| compresia de pachete (5.24× — **cel mai bun candidat rămas**) | `NettyCompressionEncoder.encode` are două supraîncărcări și `Deflater` e câmpul `field_179300_b`; până nu se citește bytecode-ul nu se poate lega fără ghicit | `docs/COMPRESIE.md` |
| sweep-ul de coliziuni (`VoxelShapeSpliterator`, 1.38%) | AABB-ul e unul din opt câmpuri obfuscate; ghicit = ClassCastException sau jucător care cade prin podea | comentariul din `VoxelShapeSweepMixin` |

---

## 4. De unde vin câștigurile de azi (și nu e Rust)

Ca să nu existe confuzie: câștigul mare de azi **nu e din Rust**. E din GC.
Run `49019676046`, 11 moduri + 14 pluginuri, ambele brațe rc=0:

| | G1 | Shenandoah |
|---|---|---|
| tick 0h0m → 0h7m | 9.34 → 1.42 ms | 15.35 → 1.55 ms |
| pauze GC (8 min) | 68 | 321 |
| **timp oprit total** | 1334 ms (2.8%) | **321 ms (0.67%)** |
| RSS | 3184 MB | 4939 MB |

Shenandoah oprește serverul **de 4× mai puțin timp**, cu pauze **de 20× mai
scurte**, la costul a +1.7 GB RAM. Asta e „GC invizibil", și se simte în joc; un
kernel Rust de 2% nu se simte.

---

## 5. Cât mai e de mutat, concret

Ordinea, după (câștig estimat) × (probabilitate să fie corect din prima):

1. **Compresia de pachete** — 5.24×, cel mai mare câștig măsurat. Blocată pe
   citirea bytecode-ului, nu pe cod. Primul pas nu e scris de Rust: e un probe
   care tipărește semnăturile reale ale `encode`.
2. **`entity_cull` chemat efectiv** — nu aduce un procent singur, dar e singurul
   kernel cu oracol complet, deci e cel care dovedește că lanțul funcționează.
3. **Sweep-ul de coliziuni** — 1.38%, doar după ce un probe spune care câmp e
   AABB-ul (sau spune că nu există niciunul, ceea ce închide discuția).

Tot ce nu e în lista asta a fost evaluat și refuzat mai sus. „Maximul" nu e o
cantitate de cod Rust; e **suma câștigurilor care se pot dovedi**. Din top 10
hot spots, Rust atinge două, și unul dintre ele abia după ce trece de un blocaj
de bytecode.

---

## 6. Ce ar schimba verdictul

Verdictul de azi — **nu e gata de comunitate** — nu se schimbă cu un kernel.
Se schimbă cu:

- o zi întreagă de soak cu pack-ul real, fără restart (metoda din
  `docs/PLAN-O-ZI.md`);
- profilul `/spark` real de pe serverul ownerului, care încă nu există
  (`bench/live/spark-2026-12-10.md` e template);
- cei 30+ jucători, care nu au fost niciodată pe server în același timp cu
  modurile și pluginurile.

Niciuna dintre cele trei nu e o problemă de Rust.
