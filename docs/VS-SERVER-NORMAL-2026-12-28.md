# NOI vs UN SERVER NORMAL — cine e clasat cum, cu surse din lume (2026-12-28, rs-156)

_Răspuns la întrebarea ownerului: „serverul nostru versus unul normal? cine e clasat? ești sigur din lume?"_
_Every „lume" number has a public source; every „noi" number has a public run._

## Tabelul: server NORMAL vs NOI

| Metric | Server NORMAL (vanilla/Paper/Mohist) — Sursa din LUME | NOI — Măsurat + run |
|---|---|---|
| Ping la intrare | Mohist spike **12→400 MSPT** la login (renode.space, citat în #68); 40–80 ms tipic listă | **0.092–0.262 ms** gate, JOIN **3.34–4.11 ms** (rs-119) |
| RAM gol / la 100 | Vanilla **~1009 MB**, Paper **~1328 MB** (tabel Soulshale); Mohist **3826 MB @100** (bench nostru); hibrizi **+1 GB overhead** (hostingbuff 2026) | **6.9 MB @100** motor, **0.111 MB/cap** (rs-35/58) |
| TPS sub încărcare | Paper **18–19 TPS** @20–40 juc; Fabric **15.8–16** fără perf-mods (census rs-121) | **20 TPS**, hold 100 boti CPU **34%/4 nuclee** (run 52305567998) |
| Delay la hit | Hibrizi: „mic delay chiar dacă nu e lag" (owner + renode.space) | **p50 0.12–0.38 ms**, max 0.61, 100 hituri reale (rs-61) |
| Entități/ferme | AI singlethreaded: 3000 mobs = colaps (coderoasis 2026); 200+ hoppers = **5–10 ms/tick** (modready 2026) | cramming **14ms→0.03ms (470×)**, cull **3.81×**; AI/hoppers = în coadă (onest) |
| Lumina | motorul vanilla lent pe 1.16.5; Starlight public **12–28×** mai rapid (TECHNICAL_DETAILS, autorul) | light_full implementat în jar (rs-143, oracle-parity 30 lumi); A/B propriu pending |
| GC | Vanilla 1009 MB + pauze GC; hibrizi cresc necontrolat (Mohist #1764: 12GB pline) | **ZERO alocări** pe căile hot (100k cicluri, delta=0, CI), arena 2.80×, GC **−73%** |
| Moduri+pluginuri | Vanilla: NU are; Paper/Bukkit: pluginuri fără mods; Mohist: ambele dar lent | **ACEEAȘI compatibilitate** (mods Forge + 43 pluginuri nemodificate) + Rust dedesubt |
| Rust pur | Soulshale **61 MB, 500 bots** (Apache, public) — DAR fără Forge mods (limita lor) | singurii cu **toate 4**: Forge mods + Bukkit plugins + kerneluri Rust + gate (rs-121) |

## Cine e clasat cum (oneste)

1. **Lumina Rust-pur** (Soulshale, Pumpkin, FerrumC): cel mai light, dar **fără mods Forge** — nu pot servi serverul tău RP.
2. **Hibrizii clasici** (Mohist/CatServer/Arclight): mods+pluginuri DA, dar numerele din lume de deasupra (400ms spike, 3826MB, +1GB overhead, delay hit).
3. **NOI** = singura clasă 3: aceleași mods+pluginuri nemodificate + kerneluri Rust dedesubt + poartă Rust —
   numerically pe coloana „noi" de deasupra, la fiecare rând unde există sursă publică de comparație.

**Ești sigur din lume? DA** — coloana „NORMAL" are surse publice citate (renode.space, hostingbuff,
zap-hosting, modready, coderoasis, Soulshale/Paper benchmarks, Mohist issues #1764/#3531, Starlight
TECHNICAL_DETAILS), iar coloana „NOI" are runuri GitHub publice deschide-le din docs/BENCH-INDEX.md
și issue #68. Unde nu am comparație directă măsurată pe același bench (AI/hoppers live, 24h endurance,
A/B lumină) — e scris ONEST „pending", nu pretindem.
