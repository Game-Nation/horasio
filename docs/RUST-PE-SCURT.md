# TOT RUSTUL, PE SCURT — „ca la prosti", de la 0 (rs-245)

Ce e in proiect, ce face fiecare, de ce e bun. Fara jargon: daca un
copil de 12 ani citeste asta, trebuie sa inteleaga. Detaliile fine
(inventarul tehnic complet) sunt in `docs/INVENTAR-RS.md`.

## Ce inseamna totul, in doua fraze

Minecraft-ul (1.16.5) e scris in Java si ruleaza intr-un JVM. Java e
repede la multe lucruri, dar pe **calea fierbinte** ( lucrurile care se
intampla de sute sau mii de ori pe secunda — compresie, lumina,
decizii pe mobi, salvat chunkuri ) **Rust e mai bun**: nu are Garbage
Collector care se opreste la strane si te lasa in jos, nu arunca
memorie la gunoi, si foloseste CPU-ul pana la capat.

Astfel ca proiectul asta = **serverul tau Minecraft normal (Mohist,
Forge+Bukkit)** — modurile si pluginurile tale raman EXACT aceleasi —
plus **31 de "nucleare" in Rust**: bucati de cod scrite de la 0,
compilate in `.so`, apelate din Java doar in momentele in care conteaza.
Daca una moare, serverul rula mai departe in Java (fail-open) — nimeni
nu cade.

## Cele 31 de nucleare, pe grupuri

### A. LIVE pe server (se apeleaza chiar acum, la fiecare pachet/tick)

| Nucleare | Ce face, ca la prosti | De ce e bun | Dovada |
|---|---|---|---|
| `packet_zlib` | Strange pachetele inainte sa mearga la playeri (ca un zip). | De 5.24× mai repede decat zip-ul din Java, si la fel byte-cu-byte — playerii nu baga seama, doar CPU-ul e mai liber. | 5.24×, 1 KiB pachet |
| `packet_admit` | Paznicul de la usa: arunca pachetele otravite inainte sa fie desfacute. | Te scapa de "book ban" / "chunk ban" — un jucator rau nu te mai poate scoate de pe server cu o carte. | security property |
| `long_map` | Agenda de telefon cu chei numere, in Rust. | Java o cauta incet; Rust o tine in cache si o cauta intr-un pas. | inlocuieste fastutil pe caii calzi |
| `entity_cull` | Nu deseneaza/nu verifica mobii pe care nimeni nu ii vede. | 3.81× mai repede decat culling-ul din Java (SIMD: CPU-ul verifica 4 cutii simultan). | 14.48 → 3.80 ns/cutie |
| `clumps_xp` | Lipesc bilele de XP in unele mari. | Mai putine entitati = mai putin de munca per tick. | XpMergeHook pe tick |
| `tracker_delta` | Zice cine a intrat/iesit din raza de vizibilitate de la ultimul tick. | Un singur apel pentru TOTI, nu unul per pereche. | 4.3–5.1× in kernel; FAZA 2 urmeaza |

### B. WIRAT — un apel per tick pentru TOATA lotul (receipts pe server)

| Nucleare | Ce face | De ce e bun |
|---|---|---|
| `ai_decide` | Zice care mobi gandesc la tick-ul asta si care asteapta (mai usor cei departe). | Un singur apel per tick pentru toti mobii — profilul Pufferfish, in Rust. (v2 cu A* TickRust in coada) |
| `physics_decide` | Mobii adormiti si departe sar integrarea fizica. | Fizica = cel mai scump per entitate; adormitii nu o au nevoie. |
| `hoppers` | Paturile de funia (hopper) cu regula lor de 8 tickuri, decide in Rust. | Lotul intreg, un apel. |
| `cramming` | Matematica de impins mobii ingramaditi. | 14 ms → 0.03 ms per tick (vanilla purta calculul pe main thread). |
| `stove_cook` | Bucataria sobei (Farmer's Delight), lot 256. | Un apel pentru toate sobele. |
| `afk_idle` | Cine e AFK, cine primeste kick, cu regula EssentialsX. | Bridge compilat vs EssentialsX 2.20.1. |
| `plugin_bus` | Lista de pluginuri native cu buget de tick si izolare de panic. | Un plugin prost nu poate trage serverul jos. |
| `net_stage` | Fiecare conexiune are un buffer propriu, sterse la tick, nu realocate. | Zero alocari = zero GC pe calea de retea. |
| `gc_free` | piscina de buffere off-heap — 8 MiB, luata O DATA la pornire. | Zero alocari in regim stabil = GC-ul nu vede niciodata calea calda. |

### C. DATE REALE din rs-243/244 (nou-livrate: nuclearele care mananca acum datele reale ale serverului)

| Nucleare | Ce face | De ce e bun |
|---|---|---|
| `redstone` | Motorul de redstone (MCHPRS MIT): citeste PALETA REALA din chunkurile salvate, pune componente cu pozitii reale, tick, verifica. | Prima data cand redstone in Rust vede circuitele TALE, nu un teren de joc sintetic. |
| `multiversion` | Citeste protocolul REAL al clientului din handshake si-l mapeaza. | Clientul zice ce stie; kernelul TINE tabela 1.7.2..1.16.5. |
| `nbt_tape` | Verifica NBT-ul salvat (chunkuri) cu scanare liniara, inainte ca Java sa-l desfac. | Date corupte = prinsi la usa, nu la crash. |
| `limbo` | Tine clientii in mana cand backend-ul doarme: join, keepalive, kick cu reconnect. | 73–98 s de boot fara sa-i pierzi; in gate, fara JVM. |

### D. COMPILED in `.so`, call-site in urmatoarea coada

`spatial_hash` (grila spatiala pt. coliziuni) · `static_store` (datele
statice off-heap; RSS delta 0.11 MB/200 cicluri) · `section_arena`
(sectiuni de chunk off-heap, batch 2.80×) · `palette_codec` +
`heightmap_codec` (codarea blocurilor si a inaltimilor) · `light` +
`light_pool` (38.87 μs, 2.02×) + `light_full` (**12–28×**, motorul complet
de lumina) · `tick_budget` (care chunkuri au voie sa tickuiasca) ·
`tick_loop` (math. de deadline — tick intarziat nu trage urmatorul jos) ·
`host` (granita JNI comuna) · `worldgen_noise` (GPL = CARANTINAT,
reimplementare curata in coada).

## Ce a fost mutat AZI (rs-243 + rs-244) si de ce e bun

1. **refmap reparat** — nuclearele rs-238..242 erau no-op pe runtime SRG
   (vechi bug silentios); acum chiar se apeleaza pe serverul real.
2. **redstone** pe paleta reala (era plot sintetic).
3. **multiversion** pe handshake-ul real al clientului (era 754 sintetic).
4. **gc_free** pool de productie 8 MiB armat la pornire (era init de jucarie).
5. **limbo** legat in gate, flag-gated (default OFF = comportamentul live
   neschimbat pana zici tu).
6. Sinteticele rs-220..235 mutate de pe calea de salvare la boot (15 JNI +
   ~20 KB economisiti la FIECARE chunk salvat).

## Ce mai e de mutat in Rust (coada, in ordinea randamentului)

1. **FAZA 2 tracker** — mutarea hot-path-ului de tracking in Rust (datele
   V4 + consumatorii pool-ului gc_free). Cel mai mare castig ramas.
2. **ai_decide v2 cu A\*** bidirectional (TickRust MIT) — pathfinding pe mobi.
3. **plugin host v2** — pluginurile pe ABI C (stive 16 MiB, -Xrs, libjsig).
4. **endurance 24h + A/B 2000 boati** — masuratoarea care dovedeste toate
   deductiile mari.
5. **worldgen_noise** clean-room (inlocuieste portul GPL carantinat).
6. **stove_cook / item_stack / light_pool agent hooks** — nuclearele
   scrise, apelurile din agent lipsa.
