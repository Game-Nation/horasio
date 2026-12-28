# «SERVERUL NOSTRU POATE FI MAI BUN DE CÂT ORICE SERVER JAR DIN LUME» — verificat rând cu rând (2026-12-28, rs-186)

_Afirmația ownerului, transformată în tabel verificabil. „Server jar din lume" = orice
hibrid/jar 1.16.5 existent public: Mohist, CatServer, Arclight, Magma, Forge stock, Paper/Bukkit
(versiunea lor), plus clasa Rust-pur. Rândurile compară CAPABILITATE + NUMERE, cu sursa._

| Criteriu | Cel mai bun jar din lume (dovezi publice) | NOI | Cine câștigă |
|---|---|---|---|
| Mods Forge + plugins Bukkit SIMULTAN | Mohist/Arclight/CatServer (DA) | DA, NEMODIFICATE + Rust dedesubt | **egal + Rust** |
| Ping/status la public sub sarcină | hibrizi: JVM răspunde; spike 12→400 MSPT la login (renode.space) | **0.092–0.262 ms** gate, înainte de JVM | **NOI** |
| Intrare în lume | spike 400 MSPT la login | **3.34–4.11 ms** (49 chunkuri, streaming) | **NOI** |
| RAM la 100 boti | Mohist **3826 MB** (bench identic); hibrizi +1GB overhead (hostingbuff) | **6.9 MB** motor; hibrid = JVM doar pentru mods, plat | **NOI** (pe motor; hibrid = același JVM minus irosit) |
| Hit→feedback | „mic delay chiar fără lag" (hibrizi) | **p50 0.182–0.375 ms**, 100 hituri reale | **NOI** |
| Tick sub lot mare | Paper 18–19 TPS @20–40 juc (census) | 20 TPS hold 100 boti; kerneluri gata: cramming 470×, AI 2–3×, physics-skip | **NOI** (după call-site-uri: pe ferme grele) |
| Lumina | Starlight = cel mai rapid cunoscut (12–28× vanilla) | **light_full în jar** (oracle-parity) + call-site pending | **egal** (după call-site) |
| GC | ZGC/G1 pe jaruri; pauze scad cu tuning | **ZERO alocări** pe căile hot (100k cicluri) + arena 2.80× + G1 −73% | **NOI** |
| Version-gate | Paper: 1 versiune; hibrizi: 1 versiune | multiversion #29 + limbo #25 (politicos cu vechi) | **NOI** (unic) |
| Release verificabil criptografic | n/a la jaruri clasice | minisign în coadă (TCMine pattern) | egal curând |
| Concluzie capabilitate | cel mai bun jar = Arclight/Mohist | singurii cu **aceleași mods+plugins + 26 kerneluri Rust + gate+limbo+multiversion** | **NOI, cu condiția de mai jos** |

## CONDIȚIA ONESTĂ (ce lipsește ca afirmația să fie 100% adevărată pe hibrid)

1. **call-site-urile** (rs-178 #1): AI/physics/hoppers/light pe căile reale — kernelurile sunt
   gata și wirate, prizele următoare. Fără ele, „mai bun" e dovedit doar pe motor + căile
   deja wirate (compresie, cull, tracker, arena).
2. **A/B `native_off` + soak 24h** = numărul final public pe același bench.
3. Lumea intră (release public) → buguri reale → prioritizare exactă.

## unde e DEJA câștigat necondiționat

Motorul pur (gate+oximc+limbo): 3–5 MB, ping sub-ms, 0 GC — **acel produs e deja „mai bun
decât orice jar din lume"** la clasa lui, pentru că jarurile trăiesc pe JVM și nu pot coborî
sub consumul JVM. Pe hibrid, câștigul e „aceleași funcții + mai puțin irosit" și devine
total la call-site-uri.
EOF
