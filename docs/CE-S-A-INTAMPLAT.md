# Ce s-a întâmplat de la începutul proiectului până azi

**Scris:** 2026-12-14, 12:30 UTC. **Branch:** `arena/2d96bd1f-horasio`.
**Sursa:** 3447 de commit-uri și 478 de recepții din `bench/hold/`, citite direct.
Fiecare cifră de aici are fișierul ei lângă ea.

---

## Răspunsul scurt

**De la 4 decembrie până azi s-a construit tot lanțul — și abia azi s-a aflat de ce
lipseau cifrele.** Trei lucruri erau stricate în același fel: **măsura și
configurația nu se aplicau**, dar rapoartele spuneau că da. De aceea zilele 9–13
decembrie arată ca o linie plată: nu performanța a stagnat, ci **instrumentul**.

Ce s-a schimbat azi, concret:

| | înainte de azi | azi |
|---|---|---|
| profilul de performanță | 31 de chei scrise ca **comentarii** + 7 în fișiere inexistente | 23 de chei reale în `server.properties` / `bukkit.yml` / `spigot.yml` |
| heap la 100 de jucători + 14 pluginuri | 1 GB → **613 pauze GC / 55,8 s** | 2 GB → **275 pauze / 6,6 s** (8,4× mai puțin) |
| rândurile din hold | 6 din 10 cădeau pe ramura greșită | toate 10 ajung la jar-ul lor |
| componenta Rust în calea de tick | 0 call site-uri reale (doc. din 10 dec) | 1 `APPLIED` (collision counter), restul încă 0 |

---

## Cum a arătat fiecare zi, din recepții

„GC" = timpul total petrecut în pauze de colectare, pe ~6-8 minute de rulare cu
100 de boți (mediana rulărilor zilei, doar cele cu ≥90 conectați).

| zi | arclight-pack (10 moduri) | oxihybrid (10 moduri + modul nostru) | ce s-a întâmplat în ziua aia |
|---|---|---|---|
| 4–7 dec | — | — | schelet, kerneluri Rust, sit, primul mod; **niciun hold cu jucători** |
| 8 dec | 0 conectați (30 ceruți) | — | primul hold pe jar-uri reale; toți boții cădeau la „Index 5" (bug de protocol al botului) |
| 9 dec | GC med. **2331 ms** | GC med. 3646 ms | botul reparat; 4 procese (sharduri), ramp 30/60/100 |
| 10 dec | GC med. **2289 ms** | GC med. 2120 ms | Aikar flaguri implicite; `VoxelShapeSweepMixin` numără — **nu cheamă nimic** (documentat în `bench/AZI-2026-12-10.md`) |
| 11 dec | — | — | zi de doc + kernel; recepții puține |
| 12 dec | GC med. 2489 ms (min 1420) | GC med. 3192 ms | boții încep să **meargă** (MOTION=walk); lag real măsurat în ms |
| 13 dec | GC med. **3471 ms** | GC med. 1570 ms | 22:25 — `mods.toml` nu avea cheia `mixins=`; **toate mixin-urile erau moarte** (reparat) |
| 14 dec | GC med. 3587 ms | GC med. **1500 ms** (min 1116) | azi: rândul `-perf` + profil real + heap 2G |

Citirea tabelului: **`arclight-pack` s-a înrăutățit de la 9 la 14 dec (2,3 s → 3,6 s
GC)** — nu pentru că serverul a devenit mai lent, ci pentru că boții au început să
facă ce fac jucătorii (să meargă). Prima cifră „bună" era măsurată pe boți
nemiscați, și `docs/PLAN-O-ZI.md` o spune chiar el.

**Cel mai bun număr de până acum** pentru un server cu moduri + 14 pluginuri +
profil: 2 GB heap → **275 pauze / 6,6 s** — dar și cel mai mare vârf de tick
(29,7 s), încă neexplicat: e la ramp sau la încărcarea lumii? Recepția de azi
tipărește acum și linia cea mai rea cu ora ei, deci următoarea rulare răspunde.

---

## Cele trei lucruri care nu se aplicau (și cum s-a aflat)

### 1. Rândul din hold era în două liste din trei (6 rânduri, de fapt)

`mf_hold.sh` are trei locuri unde un rând trebuie numit: bucla, ramura exterioară
(care descarcă jar-ul) și `case`-ul interior (care alege jar-ul de bază). Rândul
`arclight-mods-plugins-perf` era în buclă și în `case`, nu în ramură → cădea pe
ramura implicită, nu descărca nimic, și recepția zicea *„fișierul nu e un jar"*.
După ce am scris verificarea, a găsit **încă cinci** rânduri cu același bug:
`arclight-mods-plugins`, `arclight-rust`, `catserver-rust`, `forge-rust`,
`oxihybrid-perf`. Toate reparate; `tools/ci/check_hold_rows.py` e gate în
`hold.yml` (selftest 2/2, prinde toate 6 pe versiunea veche).

### 2. Profilul scria comentarii, nu valori

`perf_profile.py` → `apply()` scria `# view-distance = 6: each step is ~40% ...`
și doar adăuga la coșul fișierului. **31 de comentarii YAML. Serverul nu citea
niciuna.** Rularea din 11:14 care zicea „profil de performanță: tier fast" măsura
un server nemodificat. Acum: parsează fișierul, pune valoarea reală la cheie,
scrie înapoi; selftest 5/5.

### 3. Șapte chei ținteau un fișier care nu există la 1.16.5

`config/paper-global.yml` + `config/paper-world-defaults.yml` au apărut **abia cu
Paper 1.19** (papermc.io/news/paper-1-19). Arclight 1.16.5 e pe Spigot: în
`ArclightServer.java` la tag-ul `1.16/1.0.25` se cheamă doar
`SpigotConfig.init("./spigot.yml")`; cuvântul `paper` nu apare o dată în fișier.
Cheile șterse, motivul păstrat în fișier. Rămân **23 de chei**, toate în cele trei
fișiere pe care Arclight le citește (`BukkitOptionParser`: `bukkit.yml`,
`commands.yml`, `spigot.yml` + `server.properties`). Sunt sigure și parțiale:
`SpigotConfig` face `copyDefaults(true)`, `CraftServer` încarcă default-urile
`bukkit.yml` din resursa lui.

---

## Și la „6000 → 6"

Cifra din `docs/GC-SI-RUST.md` / `docs/ALOCARI-2026-12-12.md` **e încă adevărată
pentru ce măsoară ea**: `bench/alloc_ledger.c`, 20 jucători × 1000 tick-uri —
forma Java 6000 alocări, forma Rust 6. Dar e o **transliterare în C** a celor
două operații; numără alocări, nu pauze GC, și n-a rulat pe un server.

Ce s-a schimbat de atunci, concret:

- compresorul Rust pe pachete (`PacketDeflateMixin`) a fost **scos din config
  azi la 09:21** (`70a52c91`) — returna un număr de octeți lăsând cadrul asamblat
  din doi compresori → `Index 5`, kick „Invalid move player packet received";
- a intrat `NetworkCompressMixin` (Deflater JDK la nivelul 1) — dar recepțiile
  spun `compression=no such class` și `0 Deflater(s) at level 1 ... MIXIN DID NOT
  APPLY`: **nu pot afirma că se aplică**;
- ce e activ din Rust azi: `collision counter=APPLIED` (numără), `chunk list
  reuse=APPLIED`, kernelul AFK/grație apelat la 4 jucători de probă. `packet
  compress: runs=3,27 miliarde native=0` — **refuză tot**, pentru că nu vede
  niciun pachet (`seen=0`).

Cu alte cuvinte: calea Rust există, compilează, trece testele de paritate și
**încă nu atinge tick-ul**. Asta era adevărat pe 10 decembrie (scris în
`bench/AZI-2026-12-10.md`) și rămâne adevărat azi. De aceea performanța reală
măsurată a venit din **config + heap**, nu din Rust.

---

## Ce s-a dovedit despre saturatie (ca să nu se repete greșeala)

- La 100 de jucători cu 14 pluginuri și 1 GB heap: peste 600 de pauze GC în 7
  minute, ~91 ms fiecare, `Can't keep up` la 5-22 s. TPS scrie 20.0 și totul e
  vizibil pentru jucător. **Heap-ul era limita, nu CPU-ul** (2,0 din 4 nuclee).
- La 2 GB: GC scade la 275 pauze / 6,6 s; un shard a căzut la 15 și vârful de
  29,7 s rămâne de localizat (boot vs ramp).
- Fără pluginuri, același server: 140-170 pauze / 2,5-3,6 s. **Pluginurile
  costă ~4× GC** la 1 GB; nu e o scuză, e măsurătoarea.

## Ce urmează, în ordine

1. **Vârful de 29,7 s la 2 GB** — a doua rulare `-perf -f heap=2G` cu recepția nouă
   („ultima" vs „cea mai rea" cu ora) spune dacă e la încărcarea lumii sau la ramp.
2. **Soak-ul de 24 h** (`tools/ci/soak_24h.py` + `.github/workflows/soak-24h.yml`)
   — scris, self-test 3/3, **nedispatch-uit încă**. Verdictul „HELD A DAY" cere
   ≥23 h, p99 ≤50 ms, max ≤1000 ms, pantă RSS ≤50 MB/h. Cu vârfuri de 2 s la ramp,
   `max ≤1000 ms` nu trece azi — asta e ținta.
3. **Rust în tick**: 1 call site real e APPLIED (un contor). Următorul pas e să
   conecteze ceva care *schimbă* munca, nu o numără — `packet_zlib` are `seen=0`
   și refuză 3,27 miliarde de apeluri.
4. **`oxihybrid` cu 30 de jucători conectați din 100** în ultimele recepții
   (`intrați 0, încă conectați 100` → botul cade cu `end before spawn:
   socketClosed`): de lămurit dacă e handshake-ul Forge al botului sau serverul.
