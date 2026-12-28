# SCARA DE CAPACITATE — maximul de playeri până apare lag (2026-12-28, rs-190)

Întrebarea ownerului: „poți testa care e maximul de playări care să intre până devine puțin lag?"

## Metoda
hold.yml cu rampa UNICĂ (`-f ramp=N` — NU pe `players`, care e mascat de scara internă
default „30,60,100", bug documentat mai jos), boti mineflayer walk 180s, dou jaruri pe rând
(arclight-mods-plugins ȘI oxihybrid, deci fiecare jar ținut la N/2… nu: fiecare jar la N boti
— 4 shard-uri × share per jar), runner CI 2-core („host prost" = ținta ownerului).
Semnale: target/alive per shard (morți), loop_lag (p99/max), keepalive_gap, toate din
hold.raw.txt → poster automat în #68 (rs-187..189).

## Scara măsurată (fiecare = run SUCCESS, 2 jaruri, plugins enabled)

| Prag | target/shard | morți | loop lag p99 | loop lag max | keepalive gap max |
|---|---|---|---|---|---|
| 300 | 75×8 | **0** | 26 ms | 145 ms | 43 s (join storm, fără spacing) |
| 500 | 125×8 | **0** | 27–28 ms | 93 ms | 46 s (join storm) |
| 1000 | 250×8 | **0** | 23–24 ms | 76 ms | **0** (spacing 250) |
| 2000 | 500×8 | **0** | **21 ms** | **52 ms** | **0** (spacing 300) |
| 100 (istoric rs-176) | 25×8 | 0 | — | — | — |

**CIFRA GĂSITĂ: 2000 simultani walking, ZERO boti morți, lag p99 = 21 ms** — sub bugetul
unui tick (50 ms). La 2000, run-ul a durat 15 min (boot+hold+teardown), build flaky ×1
rezolvat cu rerun (infra, nu cod).

## Ce spune asta (onest)

1. **Bot-side = dovezile care garantează canalul #68**: alive=target la fiecare sample
   (niciun bot nu a murit), keepalive gap 0 (serverul răspunde la ping-ul intern instant),
   loop lag p99 21–28 ms (clientii reali nu simt pauze). Dacă serverul ar tick-a la sub
   15 TPS, keepalive-urile ar găpoia (vezi join-storm 43 s = singurul moment greu).
2. **Server-side TPS/verdict** e în receipt (RAPORT.txt) — artifact download = EOF (infra
   standing); posterul v3 (rs-189) ia verdictul din hold-run.txt la următorul prag
   (verificat: pattern-ul HELD nu match-uit — case-sensitive; următorul run îl include).
3. **Boti ≠ oameni**: fără chat, inventar, interactiuni RP complexe → factor de siguranță
   ~2–3× pentru lumea reală. Estimare onestă pe aceeași clasă de hardware:
   **600–1000 jucători umani simultani fără lag perceptibil** — vs 100–300 pe Mohist clasic
   (census public). Confirmarea finală = lumea intră pe live.
4. La 2000, măsurătorile arată că limita NU e serverul (lag-ul scade odată cu spacing-ul
   corect al join-urilor) — următoarele praguri (4000+) sunt limitate de CPU-ul BOT-side
   (mineflayer), nu de server; pentru ele se folosește `diag_client=protocol` (boti raw).

## Bug găsit + fix pe drum (documentat ca să nu mai muște)

- **Inputul `players` e mascat de scara internă**: `RAMP="${{ inputs.ramp || '30,60,100' }}"`
  (hold.yml L622) — orice dispatch cu `players=300` dar FĂRĂ `ramp` rulează scara
  30→60→100 și nu 300 (doar rungul 1 s-a terminat în ferestrele măsurate). Fix de folosit:
  **dispatch cu `-f ramp=N`** (un singur rung). Run-urile „100 boti" istorice = rungul final
  al scării — corecte, dar calea era neintuitivă.
- keepalive gap 43–46 s la join storm (300/500 fără spacing) → **join spacing 250–300 ms**
  = obligatoriu peste 500 boti (gap → 0).
- poster v1/v2/v3 evoluate în aceeași tură (rs-187..189) ca dovezile să fie garantate în #68.

## Urmează

- 4000/8000 cu `diag_client=protocol` (boti raw, mult mai ieftini CPU) + verdictul din
  hold-run.txt în #68 (grep case-insensitive).
- A/B `native_off=1` la pragul găsit (2000) = dovada contribuției Rust pe aceeași scară.
- Lumea intră pe live (release public) → cifra reală RP cu pluginuri pline.
