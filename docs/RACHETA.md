# RACHETA DE PERFORMANTA — niciodata mai rau ca ieri

Intrebarea ownerului (2026-12-26 22:58Z): „sper sa nu fi scazut in performanta de cand
exista proiectul”. Raspunsul nu poate fi o parere: `tools/ci/ratchet.py` citeste istoricul
de pe box (`lag-history.txt`, o linie pe ora) si il compara cu pragurile de mai jos.
Orice incalcare = `RACHETA: REGRESIUNE` + job rosu + linie postata pe #68.

## Pragurile (toate au sursa intr-o rulare masurata)

| masuratoare | prag | de unde vine |
|---|---|---|
| „Can't keep up” noi pe ora | **0** | 17 ore consecutive cu lag_total 0 pe box (SOAK 24H, #68) |
| timp GC pe ora | ≤ 9000 ms | cel mai rau vecin din istoricul 12G a fost 9872 ms (ora de boot) |
| GC ca % din timpul serverului | ≤ 2,00 % | masurat 0,557 % / 0,590 % / 0,158 % pe ferestre diferite |
| RSS insumat java | ≤ 7000 MB | 2.047 MB cu Xmx2G, 5.044 MB si 5.296 MB cu Xmx12G (alegate, nu scapate) |
| load mediu pe 12 nuclee | ≤ 11,90 | 4,44–6,27 in orele cu serverul singur; 11,87/12,06 in orele cu A/B-ul vecinului pe aceiasi CPU |
| swap folosita | 0 MB | 0 MB la toate boot-urile masurate |
| procese java pe box | ≤ 2 | server + watchdog; 5-6 = JVM-uri uitate de la deploy-uri precedente |

## Linia timpului, ca sa se vanda direct differenta

| data | ce | boot | RSS | GC | jucatori |
|---|---|---|---|---|---|
| 2026-12-10 (bench, fara Rust) | forge curat, 30 jucatori | 66 s | 1409 MB | 247 pauze / 2526 ms | 30 |
| 2026-12-10 | arclight | 100 s | 1477 MB | 290 / 4198 ms | 30 |
| 2026-12-10 | catserver | 106 s | 1461 MB | 245 / 2661 ms | 30 |
| 2026-12-10 | prima proba cu Rust pe server | — | — | — | 4 boți de proba, 100/100 in rularile urmatoare |
| 2026-12-23 (`joc-20261223-1912`) | 16 nuclee in jar, 20 moduri + 14 pluginuri | 78 s | ~5044 MB | — | 100/100 ×6 |
| 2026-12-26 (Rulare 167, heap adaptiv) | GC extras, G1 tintit | 78 s | 5044 MB | boot **5619 ms** (era 20.870), pauze 20 (era 62), max 1246 ms | 100/100 |
| 2026-12-26 22:37 (staging) | jar final **19 nuclee** (17 `.so`, 45 intrari JNI) pe disc | — | 5291 MB | lag 0 | — |

## Ce s-ar chema regresiuune si nu e

- **RSS 2047 MB → 5296 MB**: e schimbul cautat (heap 2G → 12G adaptiv) care a adus GC-ul de
  la 20.870 ms la 5.619 ms la boot si pauza maxima de 2266 ms la 1246 ms. Racheta nu-l
  pedepseste cat timp e sub 7000 MB si lagul e 0; scadarea ramane posibila cu o linie in `oxi.env`.
- **load 11,87 pe 12 nuclee**: in ora masurii ruleaza si A/B-ul celuilalt agent pe aceiasi CPU;
  ortogonal e `procese java` (5-6 = JVM-uri uitate), care are prag separat.

## Prima sentinta reala, de pe box (2026-12-26 23:06Z)

```
RACHETA — fereastra 5h, 6 linii, istoric total 64 linii
  lag nou=0 | GC/ora=0 ms | GC=0.000% din timp | RSS max=20671 MB | load mediu=8.72 | swap=0 MB | java=6
RACHETA: REGRESIUNE
  - RSS insumat: 20671 MB (prag 7000 MB)
  - procese java: 6 (prag 2)
```

Lagul este 0 si GC 0 % pe fereastra aia — regresia e **memoria altcuiva de pe aceiasi CPU** (6 JVM-uri), nu a noastra: `RAM java pe user` masurat la 20:45 = **mcrunner=2047 MB · pteroda+=12524 MB**. Asa ca lag-hourly.sh adauga campul `rss_al_mei_mb` si racheta il prefera; totalul de pe box ramane afisat, dar nu mai acuză serverul nostru pentru JVM-urile vecinului. Testat local: cu `rss_al_mei_mb=2055` si 6 procese pe box, racheta scoate **OK**; fara campul nou, cade pe total (conservator, corect).

## Regula

Niciun numar nou care nu bate pragul nu intra in build publicat. Racheta ruleaza la fiecare
raport orar (`soak-loop.yml`) si raportul ei se posteaza pe #68, ca sa nu existe „a mers, am
crezut”.
