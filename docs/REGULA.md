# Regula absolută

> „Mohistul nostru, cel care va câștiga, trebuie să fie mai bun decât orice
> hibrid. Și chiar mai bun decât Fabric normal."

Scrisă ca test, în `bench/lineup/rule.py`, pentru că o regulă care trăiește
doar într-o conversație e o regulă pe care nimeni nu o poate pierde.

## Ce înseamnă „mai bun”, exact

1. **Build-ul nostru trebuie să fie în măsurătoare.** Absența nu e victorie.
   Runda 1 a liniei (2026-12-07) a picat aici: `oxihybrid` nu avea niciun rând.
2. **Strict mai bun decât fiecare rival**, pe CPU per jucător: intervalul nostru
   `[min, max]` trebuie să fie în întregime sub intervalul lui. Dacă intervalele
   se suprapun, rezultatul e „nearătat”, nu „aproape”. Proiectul a publicat deja
   0,31 % și 0,46 % pentru aceeași configurație în aceeași după-amiază — o
   diferență mai mică decât împrăștierea rulărilor nu e o diferență.
3. **Strict mai bun decât Forge simplu.** Vanilla e podeaua. Un jar cu mod în el
   care nu bate un Forge gol nu și-a câștigat locul.
4. **Fără regresie pe pornire și RAM.** Un server rapid care pornește în patru
   minute nu e „mai bun”. Pornirea și RAM-ul nu au voie să fie mai rele decât
   ale celui mai bun rival, dincolo de împrăștierea rulărilor lui.

## Despre „Fabric normal”

Fabric **nu are ediție 1.16.5 pentru server cu moduri Forge**. Fabric e alt ecosistem
de moduri; un client Fabric nu se conectează la un server Forge și invers. Deci
„mai bun decât Fabric” se poate însemna doar un lucru verificabil:

- **Fabric 1.16.5 server, gol, fără moduri** — ca podea de performanță (cât costă
  un server fără nimic din ecosistemul Forge), și
- **Paper 1.16.5** — serverul Bukkit cel mai optimizat, pentru partea de pluginuri.

Amândouă sunt candidate legitime de comparație și le pot adăuga în linie. Ce nu
pot promite: că un server Forge+moduri va fi „mai bun” decât un Fabric gol pe
același hardware — un server gol câștigă aproape orice comparație de CPU, pentru
că nu are ce calcula. Dacă regula trebuie citită literal («mai bun decât Fabric
gol»), atunci criteriul nu poate fi CPU per jucător, ci **cost per jucător la
aceleași funcționalități** — și asta se măsoară cu aceleași moduri pe amândouă,
ceea ce Fabric 1.16.5 nu poate rula.

## Regula de curățenie — absolută, din 2026-12-25

Ownerul a oprit creșterea la `+105.333 / −912`. De atunci, în repozitoriu:

1. **Niciun plus net fără minus.** Orice rând adăugat scoate un rând
   învechit. Documentele se înlocuiesc, nu se adună.
2. **Nimic crud în tree.** Fără log-uri de boot/gc/load, fără jar-uri, fără
   artefacte `*.txt` de mii de linii — numele rămân în `raw.csv`, `row.csv`,
   `facts.json`, atât ajunge.
3. **Plafon fix pe tură: +150 linii net, maximum 3 fișiere atinse.** Ce trece
   de plafon se șterge din altă parte în aceeași commit, sau nu se face.
4. **Un singur fel de a arăta rezultatul:** cifre mici, în chat și în
   `docs/LOOP.md`. Fără dif-uri uriașe, fără „versiuni” de rezervă.
5. **Curățenia e parte din muncă, nu o tură separată** — la fiecare tură se
   verifică `git diff --shortstat` și se aduce la zero surplusul.

## Starea de azi (2026-12-25, linia `arena/3d03ff18-horasio`)

`bench/lineup/2026-12-22/raw.csv`: **20 de moduri + 14 pluginuri, nivel 100 de
jucători, tick p50 0,492 ms / p95 2,778 ms, TPS 20,000, 0 depășiri** pe
Catserver+rust, iar hibridul nostru (Mohist + cei 15 nativi Rust) a încheiat
de șase ori la 100/100. Regula nu mai e „build-ul lipsește din măsurătoare” —
acum lipsește dovada de 24 de ore pe aceeași mașină, cu aceleași moduri.
