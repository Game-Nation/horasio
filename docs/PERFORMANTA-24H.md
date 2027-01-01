# Cat performanta in Rust avem, fata de un server normal, pe 24 de ore

Scris 2026-12-27 00:01Z. Tot ce e mai jos e calculat din fisierele din repo
(`bench/lineup/2026-12-07/raw.csv`, 118 randuri, 4 candidati x stock/rust,
30 de jucatori, 4 repetari fiecare) si din comentariile verzi de pe #68.
Regula: delta doar cand intervalele de incredere nu trec prin zero.

## 1. Ce masorau randurile acelea (30 de jucatori, aceasi masina)

| hibrid | ms/tick stock | ms/tick rust | delta | 95% CI | se poate spune? |
|---|---|---|---|---|---|
| forge-plain (fara hibrid) | 8,29 | 5,89 | **-28,9 %** | -4,58..-0,59 | **DA, mai iute** |
| catserver | 5,04 | 4,26 | -15,4 % | -2,14..+0,51 | NU, e zgomot |
| arclight-1025 | 3,52 | 4,02 | +14,3 % | -0,78..+1,84 | NU, e zgomot |
| oxihybrid (al nostru) | 3,49 | 4,13 | **+18,5 %** | +0,05..+1,14 | **DA, mai incet** |

CPU in sarcina (medie a 4 repetari), stock vs rust: forge 17,82 → 15,30 (-2,52
pp), oxihybrid 17,28 → 15,59 (-1,69 pp), catserver 19,20 → 17,88 (-1,32 pp),
arclight 16,60 → 19,67 (**+3,07 pp, o pierdere**).

RAM in sarcina: 1422/1409, 1590/1613, 1517/1497, 1590/1590 MB. Diferente de
**-0,9 % la +1,4 % = zero semnal**. Rust NU ne-a facut, pina azi, sa folosim
mai putin RAM pe lineup-ul asta; economiile de memorie vin din alta parte
(heapul ales de noi: `Xms12G Xmx12G` → RSS 5.296 MB cu incarcare, 2.047 MB
cand serverul e al dracului de gol, swap 0 MB).

## 2. Tradus in 24 de ore (1.728.000 de tick-uri pe zi, 20 tick/s)

- **forge-plain, singura diferenta semnata la tick**: 2,40 ms/tick economisiti
  x 1.728.000 = **4.147 s ≈ 69 de minute de munca de tick ramase libere pe zi**.
  Timpul de tick al zilei: 14.325 s stock → 10.178 s rust.
- **Densitate dedusa** din acel -28,9 %: acelasi prag de tick inseara
  1/0,71 ≈ **1,4x mai multi jucatori** pe acelasi nucleu. Nu e lineara, e
  ordin de marime, si nu e 3x.
- **CPU**: -2,52 pp x 86.400 s = **217 s de nucleu economisiti/zi** pe forge,
  146 s/zi pe oxihybrid, si **-265 s/zi pierduti pe arclight** (semnul gresit).
- **GC** (randul verde din 2026-12-08, arclight-rust cu 50 de jucatori:
  136 de pauze, 2.138 ms total intr-o fereastra de 200 s, max 87 ms):
  10,69 ms/s x 86.400 = **925 s ≈ 15,4 minute de GC pe zi** si ~58.700 de
  pauze extrapolate. Asta e cifra pe care o ataca `gc_arena` (0 alocari /
  200.000 de tick) si `item_stack` (-97,7 % alocari) — nu e inca masurata
  cu ele in jarul viu.
- **Endurance real pe box (24h guard)**: `lag_total = 0` pe 17-24 de ore,
  0 ms GC/ora pe ferestrele idle, swap 0 MB, 0 "Can't keep up". E dovada de
  stabilitate, **NU de capacitate**: serverul a stat 24h aproape fara jucatori.

## 3. Ce Contrazice ce, si de ce

Celalalt agent are pe pagina principala un A/B cu 100 de boti, jar cu Rust vs
stock, pe acelasi build: **tick p50 1,874 → 0,929 ms (-50 %), CPU -16 %,
boot -32 %** (run 50489938059, verde). Randurile mele de mai sus au 30 de
jucatori si 4 repetari pe build-uri din 7 decembrie, cu `light` in workspace.
Cele doua nu se bat neaparat — una zice ca Rust-ul creste odata cu incarcarea,
cealalta ca la 30 de jucatori traversarea JNI manca cat aduce — dar niciuna
nu e aceeasi masurare, iar eu nu pot amesteca cifre din build-uri diferiti.

## 4. Raspunsul la intrebare, intr-un rand

Pe datele care sint ale mele si semnate statistic: **1,4x mai multi jucatori
si ~69 de minute de tick + ~3,6 minute de nucleu economisite pe zi, fata de
forge brut**. Fata de un hibrid modern (arclight/oxihybrid stock) la 30 de
jucatori, Rust-ul de pe 7 decembrie **nu aducea nimic** (0 sau -18 %).
Cifra de **2x** vine din A/B-ul cu 100 de boti (un singur run, alt build), iar
**3x nu e sustinut de nici o masurare din repo** — nici a mea, nici a lui.

## 5. Ce ar face numarul mare

1. Restart prin `live.yml` ca jarul cu 21 de crate-uri (tag `v-final-9`) sa fie cel viu.
2. A/B pe ACELASI build, 30 / 60 / 100 / 150 de boti, cu `hold.yml` (600 s),
   cu receipt-urile puse in `bench/lineup/` ca randurile astea sa fie generate, nu copiate.
3. Gate de agent pentru `item_stack` si `light_pool` (nucleele cu cele mai mari cifre de banc) — fara hook, cifrele lor raman de banc.
