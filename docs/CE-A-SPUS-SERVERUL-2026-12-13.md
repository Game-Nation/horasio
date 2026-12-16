# Ce a spus serverul, 13 decembrie

Prima rulare în care lanțul de publicare **a funcționat**: logul publicat e al
rulării, nu al celei anterioare. Run `49098257955`, commit `18143be8`, header
`START=2026-12-13T10:27:24Z PUBLISH=2026-12-13T10:45:35Z`.

Înainte de asta, patru rulări au publicat loguri vechi sub nume noi. Cauza e
scrisă mai jos, pentru că a fost cea mai scumpă confuzie din proiect.

---

## 1. Ce s-a dovedit

**Modul se încarcă pe serverul real.** Linia `OxiHybrid backend:` (tipărită la
boot, nu la shutdown) e în log, iar soak-ul o verifică explicit:

```
-- verdictul modului (liniile care spun daca ceva a rulat) --
   MOD INCARCAT (linia de backend e in log)
```

Asta închide întrebarea care a stat deschisă o săptămână: jarul nostru nu doar
stă în `mods/`, **rulează**.

**JNI e mai ieftin decât se credea**, măsurat pe serverul cu pack-ul real:

| | ns |
|---|---|
| traversare JNI | 28.62 |
| operație Java echivalentă | 21.46 |
| native, per element | **0.04** |
| Java, per element | 16.11 |

Ecuația: `28.62 + 0.04n < 21.46 + 16.11n` → **n > 0.45**. Adică native câștigă
de la **primul element**, nu de la zeci. Asta contrazice regula de triaj din
`docs/MAXIMUL-RUST.md`, care spunea „loturi de zeci". Regula se corectează:
pragul e ~1 element pentru operații de 16 ns/elem, și crește proporțional pentru
operații mai ieftine.

**Compresia e deblocată.** Două fapte citite din clasele reale, nu ghicite:

```
NettyCompressionEncoder: 3 methods
  [func_179299_a(int):void
   encode(ChannelHandlerContext,Object,ByteBuf):void
   encode(ChannelHandlerContext,ByteBuf,ByteBuf):void]
4 fields [field_179302_a:byte[] field_179300_b:Deflater field_179301_c:int LOGGER:Logger]
holds a Deflater field: true
```

Deci: `encode` are **două** supraîncărcări și cea care contează e
`(ChannelHandlerContext, ByteBuf, ByteBuf)` — nu semnătura cu `Object`, pe care
o ținta un mixin anterior. Iar `Deflater` e `field_179300_b`, confirmat, nu
presupus. Candidatul de 5.24× nu mai e blocat pe bytecode.

**NetworkManager nu are nicio cale de compresie** — 35 de metode, niciuna cu
`deflate`/`compress`/`flush`, niciun câmp `Deflater`. Trei presupuneri
anterioare despre unde se comprimă erau toate greșite; acum știm unde e.

---

## 2. Cifrele rulării

Brațul mod, 11 moduri + 14 pluginuri, 15 minute, rc=0:

| | valoare |
|---|---|
| tick primul → ultimul eșantion | 6.01 → 2.23 ms (−62.9%) |
| RSS | 3142 → 3158 MB (**+0.5%**) |
| GC | 1288 pauze, 1288 ms total |
| **fracțiune din timp oprit** | **0.15%** |

Creșterea de memorie e +0.5% peste 15 minute, cu pack-ul complet. Nu e o scurgere
dovedită (15 minute e prea puțin pentru asta), dar nici nu arată ca una.

---

## 3. Ce încă NU s-a dovedit, și de ce nu mă prefac

**`entity_cull` nu a fost chemat.** `CullHook.stats()` nu apare în log, iar
`VoxelShapeSweepMixin` — singurul mixin care s-ar putea aplica — raportează:

```
mixin config: unknown (NoSuchMethodException:
  org.spongepowered.asm.service.IMixinService.getMixinConfigs())
```

Un `NoSuchMethodException` pe `getMixinConfigs()` înseamnă că metoda nu există în
versiunea de Mixin de pe acest server. Deci **mixin-ul nu se poate confirma că s-a
aplicat**, iar contorul de coliziuni care ar trebui să spună asta nu poate fi
citit pe această cale. `VoxelShapeSweepMixin` a fost scris, dar asta nu e dovadă
că rulează — exact regula pe care proiectul a încălcat-o de cinci ori.

Prin urmare: kernelul de cull are **oracol dovedit în două limbi** (testul Rust
`cross_language_case::nine_boxes_five_visible` trece pe runner, iar `selfTest()`
din Java verifică același caz cu răspuns numărat de mână), dar **calea de server
nu e legată**. Un kernel corect care nu e chemat nu aduce nici un procent.

**Profilul `/spark` real lipsește în continuare.** `bench/live/spark-2026-12-10.md`
e template. Fără el, ordinea candidatilor din `MAXIMUL-RUST.md` se bazează pe
`docs/HOTSPOTS.csv`, care e vechi.

---

## 4. Lecția de instrumentare, scrisă ca să nu se repete

Patru rulări au raportat succes publicând date vechi. Fiecare strat minciuna
altfel, și fiecare a fost găsit abia după ce am comparat **timpul din fișier** cu
**timpul rulării**, nu cu cel al publicării:

1. `git push ... || true` — pierderea cursei era invizibilă.
2. `git add ... 2>/dev/null || true` — un fișier lipsă era sărit în tăcere.
3. `git commit ... || echo "nimic de comis"` — commit gol raportat ca succes.
4. `git checkout -B ... FETCH_HEAD` — checkout-ul **suprascria** fișierele
   proaspete cu cele publicate anterior, iar `git add` nu găsea nicio diferență.
5. headerul scris cu `$(date -u)` la publicare — un log vechi purta ora nouă.

Fix-urile sunt în workflow, iar `tools/ci/verify_mixin_sources.py` verifică acum
patru dintre ele ca reguli (nu ca intenții): TERM înainte de KILL, log complet
netrunchiat, stash înainte de checkout, `START=` în header. 16 verificări, 0
eșuate.

Regula generală care le acoperă pe toate: **un artefact trebuie să poată fi
legat de rularea care l-a produs.** Dacă nu poți spune din fișier ce rulare l-a
scris, fișierul nu e dovezi.
