# CE VREM DE LA PROIECTUL ASTA

Scris 2027-01-01 dupa `REGULA.md` a ownerului (2026-12-08, „nu se schimba fara el”).
Asta e singura pagina care defineste „gata”. Restul docurilor sunt dovezi sau note.

## Obiectivul intr-o fraza
Un server Minecraft 1.16.5 pe care **jucatorul intra cu clientul Forge original,
neatins**, cu **modurile si pluginurile ownerului mergand neschimbate**, care mananca
**mult mai putini RAM/CPU si tine de cel putin 3x mai multi jucatori** pe acelasi host
slab, pentru ca greul il face Rust in loc de Java — dar **cat se poate, nu tot**, si
numai unde masuratoarea arata ca e mai repede.

## Cele cinci cerinte (luate din REGULA, cu ordinea importantei)
1. **Client neschimbat.** Fara mod de instalat, fara „steag de owner”. Ceea ce trimite
   hibridul catre client trebuie sa fie **identic byte cu byte** cu ce ar trimite
   Java-ul. Daca difera, e stricat — nu „aproape bine”.
2. **Moduri + pluginuri functionale.** Pack-ul real: 36 moduri + 14 pluginuri = 50
   (sursa `SERVER-REAL.md`, din `manifest-cuantic.json` scris de owner pe serverul viu).
   Lista de test extrasa din `bench/lineup/modpack/CUANTIC-1.7.7.json`: **15 intrari,
   12 cu `server: required`**, restul 3 de randare (rubidium, oculus,
   TextruesRubidiumOptions) raman pe client.
3. **Rust cat se poate, unde e mai rapid.** Fiecare bucată mutata aduce numar masurat.
   Fiecare bucată ramasa in Java are un motiv scris langa ea, nu „e greu”.
4. **1 la 1 cu optimizarile celorlalti** (Paper, Pumpkin, Horizon, PatchBukkit,
   FerrumC, Soulshale, PicoLimbo), cu licenta notata, nu ascunsa. Pumpkin si
   PatchBukkit = GPL-3.0 ⇒ idees-only; FerrumC pre-14/02/2026 = MIT ⇒ code luabil;
   Soulshale = Apache-2.0 ⇒ luabil cu credit.
5. **Sa mearga azi.** „Un server care merge azi si e cu 30 % mai rapid bate un server
   perfect care nu exista.” De aceea nu exista „versiune finala” fara dovada de la
   server viu.

## Testul unic de receptie (DA / NU)
Ruleaza pe hostul slab, 24 de ore, cu niste numar real de jucatori:

| # | Ce se masoara | Prag | Unde e acum |
|---|---|---|---|
| 1 | Client Forge normal intra si ramane 60 s | 100/100 incercari | **0 probe verzi** — #318: „Disconnects after Join Game” |
| 2 | Byte-paritate la pachete (calea Rust vs calea Java) | diferenta 0 octeti | unelte exista (`parity_gate.py`), acoperire pe 12 moduri = **0 runuri verzi** |
| 3 | Timp de tick / jucator vs hibridul romanesc cel mai bun | **-30 % minim** | -28,9 % semnat pe forge-plain la 30 de boti; pe hibridul nostru **+18,5 % mai lent** ⇒ de-ala e `RustThrottle` |
| 4 | Jucatori pe acelasi host pana la lag | **3x** | **nici o masurare**; ~1,4x dedus din 2,40 ms/tick |
| 5 | Munca GC scoasa din Java in Rust | 0 alocari pe calea fierbinte, pe server viu | 100.000 cicluri cu 0 alocari **in bench** (`gc_free`), pe server viu = **0 probe** |
| 6 | RAM / jucator | mai mic decat Paper | cifre pe box, nefacute publice ca tabel |

Cifra ceruta mereu: **cate % din proiect e functional de dat la jucatori.**
La 2027-01-01: **~91 % ca inginerie / ~35 % ca „pot pune oameni maine pe el”**.

## Ce nu vrem
- Nu vrem vanilla sau premium in locul hibridului.
- Nu vrem „tot in Rust” ca slogan: §3 din REGULA zice cat se poate, nu tot.
- Nu vrem nuclee care nu apeleaza nimeni (11 din 33 sint in starea asta — vezi `surface-gate`).
- Nu vrem cifre fara fisier sursa langa ele.

## Datorii concrete, masurate azi, care tin de receptie
- 6 din cele 15 jaruri de moduri din pack **nu sint arhivate** in release `mods`
  (TextruesRubidiumOptions, rubidium, oculus, radon, entityculling, rubidium-extra)
  ⇒ testul 1 si 2 nu pot fi facute complet pina nu sint descarcate din
  `cdn.modrinth.com` (URL + sha512 exista in `bench/lineup/modpack/CUANTIC-1.7.7.json`,
  deci nu mai trebuie Google Drive).
- 4 mixini cheama nume de metode care nu exista in jarul care ruleaza (#323).
- `tools/ci/owner_pack.py` si `fetch_server_mods.py` crapau inainte sa testeze ceva
  (`NameError: os`, `Path`), reparate in `fin-uniune-10`.
