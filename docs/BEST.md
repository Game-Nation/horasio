# docs/BEST.md — cele mai bune numere măsurate (PERFORMANCE RATCHET, regula 2)

_Tinut conform OWNER RULES §4.2: „docs/BEST.md holds the best measured numbers and
the commit that produced them. A change that makes any number worse beyond noise is
reverted the same turn." Actualizat la fiecare schimbare păstrată._

**Starea de azi (2026-12-16): benchmarkul ratchet-ului (același pack + 14 pluginuri +
30 boti + aceeași lume + aceeași clasă de host) NU E STABILIT ÎNCĂ** — serverul izolat
cu pack-ul complet e sarcina T4. Numerele de mai jos sunt cele mai bune măsurători
existente în repo, fiecare cu receipt-ul ei; ele devină baseline-ul de comparație
când T4/T5 produc prima rulare pe pack-ul complet.

| Metrică | Cel mai bun număr | Proveniență (receipt) | Commit / notă |
|---|---|---|---|
| tick p95 (Lithium, Java) | **38,48 → 29,52 ms (−23%)** | test izolat, 30 boti, pack parțial | menționat în `docs/CURRENT-STATUS.md` — **atent: rezultat pe tick-method instrumentat, pack parțial; nu e comparație full-pack** |
| boot (cele 3 hybride, fără Rust) | **forge 66 s** (vs arclight 100 s, catserver 106 s) | `bench/hold/srv-mf-2026-12-10T05-52-21Z.txt` | 30 jucători, Aikar flags, aceeași mașină |
| CPU sub load | **forge 2,5 nuclee** (arclight 2,8, catserver 2,6) | același receipt | Arclight ~+12% CPU vs Forge simplu |
| RSS | **forge 1409 MB** (arclight 1477, catserver 1461) | același receipt | — |
| GC | **forge 247 pauze / 2526 ms** (arclight 290/4198, catserver 245/2661) | același receipt | Arclight ~+58% timp GC |
| jucători susținuți | **100/100 conectați și după** | `bench/hold/mf-2026-12-10T06-16-46Z.txt` | jar-ul nostru în mods/ |
| compresie pachet real (Rust) | **5,24× @1KiB / 1,93× @4KiB / 3,62× @64KiB** | `bench/live/REZULTAT.md` (kernel-live) | kernel compilat, neconectat pe calea de tick |
| verificări de corectitudine boti | **19/19 FML + 37/0 framing** | rulări locale 2026-12-16 (fake-server fidel Forge-ului măsurat) | gate de corectitudine, nu număr de performanță |

## Regulile aplicate de la primul benchmark ratchet

1. Un singur benchmark: același pack, aceiași 30 de boti, aceeași lume, aceeași clasă de host.
2. Fiecare tură care schimbă serverul se închide cu cifrele ei lângă previous best.
3. Mai multe schimbări per rulare sunt permise (OWNER RULES §4.3, revizia 4); dacă o cifră regresionează, se bisectează și se revine asupra vinovatului.
4. Fără câștig → log în `docs/AGENT-MEMORY.md` (numere + motiv) și experimentul următor în aceeași tură; ordinea: (a) config/flags, (b) moduri de optimizare cunoscute, (c) profil + cel mai mare hot spot, (d) Rust/off-heap, (e) repetă.
5. 3 ture fără new best → profil proaspăt, top 5 hot spots cu %, top 3 → sarcini. Fără întrebări.
6. Nicio blocksază nu blochează alta: BLOCKED sub OWNER NEEDS, rulăm următorul experiment.
7. Site-ul de status afișează BEST în timp (un punct per schimbare păstrată).
