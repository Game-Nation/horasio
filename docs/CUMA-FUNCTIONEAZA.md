# Cum funcționează, și de ce așa

Scris pentru cine nu vrea jargon. Fiecare decizie are un motiv, iar motivul e scris lângă ea.

---

## 1. De ce Forge + Bukkit (CatServer), și nu altceva

Serverul tău e **hibrid**: Forge (moduri) + Bukkit (pluginuri). Nu e o preferință, e o constrângere de la ce ai instalat.

| Ce am putea alege | Modurile tale merg? | Pluginurile tale merg? | Verdict |
|---|---|---|---|
| **Forge pur** | da | **nu** | pierzi EssentialsX și restul |
| **Paper/Spigot pur** | **nu** | da | pierzi cele 29 de moduri |
| **Fabric** | **nu** (modurile sunt scrise pentru Forge 1.16.5) | nu | pierzi tot |
| **Server scris în Rust** (Pumpkin, Valence) | **nu** | **nu** | pierzi tot |
| **CatServer / Arclight (hibrid)** | da | da | **singura variantă** |

Deci hibridul nu e o alegere — e **singurul** care ține amândouă. Întrebarea reală nu era „care hibrid", ci „ce punem lângă el".

## 2. De ce Rust stă LÂNGĂ JVM, nu în locul lui

Asta e partea care trebuie înțeleasă bine, pentru că e diferența dintre un proiect care merge și unul care nu se termină niciodată.

**Ce nu se poate:** să rescrii serverul în Rust și să păstrezi modurile. Modurile Forge sunt fișiere `.jar` cu cod Java care cheamă API-ul Forge. Un server scris în Rust nu are acel API. Nu există traducător Java→Rust care să meargă (cel mai apropiat, j2rs, e experimental și nu produce cod care compilează).

**Ce se poate:** JVM-ul rămâne. Modurile și pluginurile rulează **neschimbate**. Rust preia **calcule** — bucăți de matematică pe numere, fără obiecte Java.

```
┌─────────────────────────────────────────────┐
│  JVM (Java 8–17)                            │
│                                             │
│  Forge  ──►  29 moduri (neschimbate)        │
│  Bukkit ──►  14 pluginuri (neschimbate)     │
│                                             │
│  ┌───────────────────────────────────────┐  │
│  │  Mixin (cârlig mic, 1 apel per tick)  │  │
│  └───────────────┬───────────────────────┘  │
└──────────────────┼──────────────────────────┘
                   │  buffere de numere
                   │  (nu obiecte)
                   ▼
        ┌──────────────────────┐
        │   Rust (native .so)  │
        │   fără GC, fără      │
        │   alocări            │
        └──────────────────────┘
```

**Jucătorii intră cu clientul lor normal.** Protocolul nu se atinge. Serverul e cel care calculează diferit, iar clientul nu are de unde să știe.

## 3. De ce „fără GC" nu înseamnă „GC dispărut"

Aici trebuie să fiu drept cu tine, pentru că altfel promit ceva ce nu se poate.

GC-ul (garbage collector) curăță **obiectele Java**. Modurile tale creează obiecte: entități, poziții, vectori, pachete. Cât timp ele sunt scrise în Java și rulează în JVM, GC-ul **rămâne** pentru ele. Nu există un mod de a-l scoate din exterior.

Ce se **poate**, și e enorm:

1. **Buclele grele nu mai creează obiecte.** Când o buclă trece în Rust, lucrează pe un buffer de numere care e refolosit. Zero obiecte noi = zero muncă pentru GC din partea aceea.
2. **Structurile mari ies din heap.** Indexul spațial, lumina, datele de chunk pot sta în memorie deținută de Rust. Atunci GC-ul nici nu le vede.
3. **Pauzele devin rare, nu zero.** Asta e ținta reală: „aproape invizibil", nu „inexistent". Ferrite (proiectul care a făcut asta cel mai bine) raportează că a scos ~100.000 de alocări/secundă la scară de hoardă — asta e presiune pe GC, nu dispariția lui.

**De ce contează la fel de mult:** o alocare care nu se mai face e un obiect care nu se mai creează, deci un ciclu de GC care nu se mai declanșează. Nu trebuie să elimini GC-ul ca să nu-l mai simți.

## 4. Când Rust CÂȘTIGĂ și când PIERDE — regulă, nu părere

Asta e cea mai importantă secțiune din document, și e singura care contează pentru regula ta „nimic mai lent".

**Rust pierde** când:
- funcția e apelată de mii de ori cu argumente mici (un `long`, o poziție)
- trecerea prin JNI costă mai mult decât calculul în sine

**Rust câștigă** când:
- un **lot mare** de date se procesează într-un singur apel
- calculul e pur matematic, fără obiecte Java

**Dovada, din proiectul nostru** (`bench/results/kernel-java-vs-rust.txt`):
- `long_map` scalar: **0.87×** — Rust mai LENT
- `spatial_hash` scalar: **0.59×** — Rust mult mai LENT
- `spatial_hash` pe lot (batched): **3.62×** — Rust mai RAPID
- compresie pe buffere mari: **5.24×** — Rust mult mai RAPID

De asta: **un singur apel JNI per tick**, cu buffere refolosite. Exact ce face Ferrite. Nu un apel per entitate.

**Regula pe care o aplic:** dacă o piesă nu bate Java la măsurătoare, rămâne Java. Nu o apăr pentru că am scris-o.

## 5. Ce am luat din Ferrite, și de ce

[Ferrite](https://github.com/VoiceLessQ/Ferrite) e un mod de performanță care face **exact** ce vrei tu: Java pentru integrare, Rust pentru matematica grea. E MIT, deci putem lua idei și cod.

**Ce a făcut și a funcționat:**
- `tickCramming` (împingerea mobilor unii pe alții) mutat în Rust: **14 ms → 0.03 ms**. Total entity tick: **60 ms → 21 ms**.
- Un index spațial în fața căutărilor vanilla: 1022 zombi, **15.5 TPS → 20 TPS fix**.
- **Zero nepotriviri la 10.8 milioane de verificări** față de vanilla.

**Ce a încercat și a EȘUAT** — și e la fel de important:
- `adjustMovementForCollisions` (matematica de coliziune): **abandonat**. „Costul materializării snapshot-ului a depășit câștigul la numere realiste de mobi."
- Generarea de teren: 7× mai rapidă, dar **blocată** pe integrarea datelor vanilla.

**De ce asta contează pentru noi:** `VoxelShapeSweepMixin` din proiectul nostru face exact ce Ferrite a abandonat. Cineva a încercat deja, a măsurat, și a pierdut. **Nu insistăm pe o cale pe care altul a dovedit-o pierzătoare.**

## 6. Ce am ales să construim primul

Din tot ce era posibil, am ales **cramming-ul mobilor**, pentru trei motive:

1. **E cel mai mare câștig dovedit** de altcineva: 65% din timpul de entități.
2. **E matematică pură** — poziții, distanțe, împingeri. Fără obiecte Java în interior.
3. **Se pretează la un singur apel per tick** — exact forma care face Rust să câștige.

Ce **nu** construim primul: coliziuni (Ferrite a pierdut), generare de teren (blocată), redstone (risc de a schimba comportamentul la contraptionurile jucătorilor).

## 7. Ce rămâne neclar și cum se rezolvă

**Nu avem încă nicio măsurătoare pe serverul tău cu jucători.** Tot ce e mai sus e din teste izolate sau din munca altora. Asta se rezolvă cu un profil spark pe serverul tău, cu jucători reali — o singură dată, și avem direcția corectă.

Până la acel profil, orice cifră pe care ți-o dau despre serverul tău e o presupunere. Iar presupunerile au costat deja săptămâni în proiectul ăsta.

---

## Pe scurt, într-un singur paragraf

Serverul rămâne hibrid Forge+Bukkit, cu modurile și pluginurile tale neschimbate, iar jucătorii intră cu clientul lor normal. Rust stă lângă JVM și preia doar bucăți de calcul pur, într-un singur apel per tick, pe buffere refolosite — ca să nu creeze obiecte noi și să nu adauge muncă pentru GC. Fiecare piesă are comutator și fallback la Java; dacă nu bate Java la măsurătoare, rămâne Java. GC-ul nu dispare, dar pauzele devin rare, pentru că bucățile grele nu mai alocă. Începem cu ce a dovedit altcineva că funcționează (cramming, index spațial) și evităm ce a dovedit altcineva că nu (coliziuni, generare de teren).
