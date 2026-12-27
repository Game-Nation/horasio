# FORMA FINALĂ a proiectului — „cum va arăta serverul nostru" (loop102)

Răspunsul la întrebarea ownerului, scris o dată și pus pe GitHub ca referință:
**custom jar, alt program sau doar un mod? Este asta maximul în Rust?**

## 1. Ce am înțeles că vrei (din toate cerințele tale, fidel)

- **Server întreg în Rust** — nu un mod, nu vanilla. Motor propriu, al nostru.
- **Moduri native ale noastre** în motor (Rust), nu Forge.
- **Ping propriu** — cel mai bun și stabil din lume (gata: 0.147 ms post-atac).
- Performanță maximă ca Paper dar în Rust; problemele hibrider rezolvate (17 clase
  cu surse, 8 cu numere proprii).
- **5 jucători să consume cât 1 sau mai puțin** (gata: per-cap scade 5× la 5, 43× la 50).
- 100 jucători, 24 h, pe host slab, fără lag.

## 2. Cum va arăta produsul final

**„Alt program" — binar nativ, nu jar.** Un jar e un format Java; motorul nostru
nu are JVM, deci forma naturală e un executabil:

```
forma finală (fără mods Java):          forma de tranziție (cu mods+plugins Java):

  oximc.exe / oxi-mc-server               oxi-ping-gate  (poarta Rust, portul public)
  + oxi-ping-gate (built-in)                 └→ forward login → Mohist shell
  + moduri native Rust (kernels)                              ├→ 20 mods Forge (ale tale)
  (+ lume, jucători, AI, save)                                ├→ 14 plugins Bukkit
                                                              └→ agent Rust: kernels JNI
                                                                 (light, arena, tracker,
                                                                  cull, item, zlib…)
```

- **Nu e „doar un mod"**: modul din Mohist (oxihybrid-core) e piesa de
  TRANZIȚIE — prin el curg kernel-urile Rust în serverul tău cu 20 mods + 14 plugins.
- **Punctul de sfârșit**: motorul OxiMC încarcă direct **moduri native Rust**
  (kernels = deja 21) și lumea proprie; Mohist rămâne doar până acolo.
- **Launcher-jar subțire — GATA, TESTAT** (rs-31, run 52076878278):
  `oximc-launcher.jar` (la release `oximc-bins-20261227`) — un shim de o
  clasă care pornește binarul nativ, îl ține viu (restart la crash la 3 s),
  acceptă port gol (25567 -> 0.0.0.0:25567) și poate porni și gate-ul pe
  portul public (OXI_GATE_BIN/OXI_GATE_PORT). Test în CI: javac ok, jar ok,
  motorul nativ pornit prin jar: port open=1. Hosturile care cer un .jar
  primesc ambalajul; motorul rămâne Rust.

## 3. „Este maximul în Rust?" — onest: NU încă

**Ce e deja LA PODEA** (măsurat, nu se mai poate mai bine pe acele căi):
ping 0.147 ms · join 3.55 ms · hit 0.123 ms · storm 100/0.03 s · leak 0.11 MB/
200 cicluri · per-cap descrescător (0.148 MB la 50) · RSS 6.7 MB vs 3826.

**Ce lipsește spre maxim (fiecare cu nucleu compilat sau drum clar):**

| piesă | starea | ce trebuie |
|---|---|---|
| worldgen real | `worldgen_noise` kernel compilat | wiring în motor + lume variată |
| redstone/hoppers | legile în engine | implementare tick redstone |
| save/load region | `section_arena` + Shadow gata | region files Rust (Anvil read/write) |
| **mods/plugins native** | kernels + gate gata | încărcător Rust pentru moduri native; până atunci shell Mohist le duce |
| compresie on | `packet_zlib` −39% CPU kernel | wiring în protocolul OxiMC |
| tick catch-up | tick loop simplu 50 ms | scheduler catch-up |

**Deci**: pe căile măsurate suntem la podeaua fizică; „maximul în Rust" = 
cele 6 piese de mai sus fiecare cu numărul ei, în ordinea: compresie wiring →
worldgen → save/load → redstone → mods native → catch-up. Fiecare devine
loop cu număr, nu promisiune.

## 4. Regula de aur a proiectului

Nimic nu se declară gata fără număr + run URL; nimic nu se promite fără să
fie în queue; totul public pe GitHub (tags/releases/issues), nimic în agent.
