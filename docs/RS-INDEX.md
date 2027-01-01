# RS-INDEX — fiecare pas de la rs-1 la rs-249, o linie fiecare

> Cererea ownerului: „pentru fiecare tag rs, frumos, de la 1 până la ultimul:
> ce face, ce a înlocuit, ce e nou". Fiecare rând are receipt-ul lui pe
> [#68](https://github.com/Game-Nation/horasio/issues/68) (caută „rs-NNN").
> Măsurătorile: [BENCH-INDEX.md](BENCH-INDEX.md) · verdictul 1-la-1 vs lume:
> [AUDIT-BEST-OF-BREED.md](AUDIT-BEST-OF-BREED.md).


## Motorul pur — primele pași (rs-1..18)

*OxiMC: boot, protocol 754, spawn cu client real*

| rs | ce face / ce a înlocuit / ce e nou |
|---|---|
| rs-1 | boot motor pur (OxiMC) — prima piatră de temelie |
| rs-2 | protocol handshake în Rust |
| rs-3 | prima lume/first spawn direct |
| rs-4 | keep-alive + game loop |
| rs-5 | primul client legat |
| rs-6 | protocol play stabil |
| rs-7 | SPAWN OK cu client real 1.16.5 (run 52042269883) |
| rs-8 | protocol chunk packets |
| rs-9 | position/teleport fix-uri |
| rs-10 | combat/attack pachete |
| rs-11 | storm loginuri paralele |
| rs-12 | UI/plugin host idei |
| rs-13 | opt protocol |
| rs-14 | pachete bloc |
| rs-15 | chunk render fix |
| rs-16 | entitate spawn |
| rs-17 | session login |
| rs-18 | login burst |

## Poarta Rust + boți + cost curve (rs-19..30)

*gate sub-ms, load 100 boți, curba per-cap*

| rs | ce face / ce a înlocuit / ce e nou |
|---|---|
| rs-19 | OXI PING GATE — ping public în Rust fără JVM: avg 0.092 ms/100 ping |
| rs-20 | 100 boți prin gate |
| rs-21 | bench hold 100 boți |
| rs-22 | combat prin gate p50 0.182 ms |
| rs-23 | bench sub sarcină 0.130–0.144 ms |
| rs-24 | RSS 6.5 MB vs Mohist 3826 |
| rs-25 | protocol raw bench |
| rs-26 | cataloage probleme server (22 clase, rs-26) |
| rs-27 | cost curve: per-cap scade monoton |
| rs-28 | cost curve CPU/cap 0.125→0.072% |
| rs-29 | multiversion kernel #29 (1.12.1–1.16.4 → limbo) |
| rs-30 | poartă/limbo router idei |

## Audit + writer + COMPRESIE E2E (rs-31..44)

*1 syscall la join, zlib-rs + frame-cache, client real prin gate*

| rs | ce face / ce a înlocuit / ce e nou |
|---|---|
| rs-31 | „ALT PROGRAM... DE EX .JAR?" — ambele forme, livrate și testate (rs-31, loop103) |
| rs-32 | audit complet 42 releases/196 tags/21 kernels + lume variată (rs-32 VERDE, 100/100 boti) |
| rs-33 | bench-uri păstrate audit |
| rs-34 | verificare run-uri cheie |
| rs-35 | BATCHED WRITER (Valence MIT): 1 write-syscall la join (era ~106) + buffer reuse RSS 32.5→6.9 MB |
| rs-36 | frame reset contract |
| rs-37 | kernel packet_zlib + Set Compression 0x03 (threshold 256) |
| rs-38 | decompress incoming |
| rs-39 | frame fallback raw |
| rs-40 | protocol diagnostics |
| rs-41 | bot prin gate diag |
| rs-42 | LOAD protocol bots |
| rs-43 | pipeline split |
| rs-44 | COMPRESIE E2E: client real prin gate decompresă chunkurile kernelului + LOAD 100 + COMBAT |

## ANVIL PERSIST (rs-45..58)

*lumea salvată în Rust, byte-identic după kill -9*

| rs | ce face / ce a înlocuit / ce e nou |
|---|---|
| rs-45 | Anvil region în Rust început |
| rs-46 | NBT subset hand-rolled |
| rs-47 | WorldStore structură |
| rs-48 | round-trip staged tests (prins: Level missing) |
| rs-49 | persist diag în #68 |
| rs-50 | Motor (fiecare cu run public): ping gate 0.092–0.26 ms (rs-19), batching Valence-style 4+0 syscalls (rs-35), buffer reuse 6.9 MB @100 boti (FerrumC), 0.162 MB/cap + 5=1 (rs-27/28), compre... |
| rs-51 | hexdump diag |
| rs-52 | decompress per-conexiune în bench-uri (THRESH global bug prins) |
| rs-53 | tick-thread scria RAW în stream comprimat (fix frame_zlib) |
| rs-54 | branch fail-closed |
| rs-55 | build rc=101 fix |
| rs-56 | Motor (fiecare cu run public): ping gate 0.092–0.26 ms (rs-19), batching Valence-style 4+0 syscalls (rs-35), buffer reuse 6.9 MB @100 boti (FerrumC), 0.162 MB/cap + 5=1 (rs-27/28), compre... |
| rs-57 | off-by-one persist.py prins (outer length) |
| rs-58 | PERSIST E2E: chunk byte-identic după kill -9 (hash A==B), 49 chunks saved→loaded |

## Promisiune + pagină publică + WORLDGEN (rs-59..76)

*dealuri Perlin, spawn adaptiv, logo/hero*

| rs | ce face / ce a înlocuit / ce e nou |
|---|---|
| rs-59 | PROMISIUNEA ÎN SCRIS (README + #68, comisă cu tag) |
| rs-60 | - BUG REAL găsit cu stats server-side ([rs-60](https://github.com/Game-Nation/horasio/actions/runs/52113222919) → [rs-61](https://github.com/Game-Nation/horasio/actions/runs/52113810435))... |
| rs-61 | STREAM REPARAT (framing poziții, zombie chase 20/s) + LEAK +0.111→+0.057 (mallopt+trim, motor 3–4 MB) |
| rs-62 | README ca la proiecte mari (hero gear-fox) |
| rs-63 | logo pe site (nav+favicon) |
| rs-64 | pages deploy + topics 403 onest |
| rs-65 | - CI pe arborele sursă: rs-64 (52147610224) și rs-65 (52148463805) — success. |
| rs-66 | sync README→PR |
| rs-67 | tabel server normal vs OxiHybrid |
| rs-68 | sync în PR #70 |
| rs-69 | LEVEL-RUST audit (la nivel pe infra, gapuri gameplay) |
| rs-70 | lista completă proiecte Rust×MC (28+ForgeRust) |
| rs-71 | AUDIT LICENȚE via API (MCHPRS=MIT deblocat, Pumpkin=GPL coborât) |
| rs-72 | NIVELUL URMĂTOR: WORLDGEN WIRAT — teren real cu dealuri, perlin clean-room, validat client-side (rs-72..76, loop118) |
| rs-73 | (neasignat — pas înglobat într-un pas mai mare; receipt pe #68) |
| rs-74 | (neasignat — pas înglobat într-un pas mai mare; receipt pe #68) |
| rs-75 | worldgen wiring dealuri Perlin + spawn adaptiv |
| rs-76 | rs-76 TOTUL VERDE (spawn prin gate=1 cu dealuri, 50/50 boti) |

## Plugin host + pluginuri + LIVE recon (rs-78..103)

*host v1 în motor, setul de pluginuri, serverul live*

| rs | ce face / ce a înlocuit / ce e nou |
|---|---|
| rs-78 | prima piesă mods compat |
| rs-79 | PLUGIN HOST v1 în motor (/ping /tps /mem /plugins) |
| rs-80 | plugin host greeting burst |
| rs-81 | pluginuri big-league (FAWE, CoreProtect, DiscordSRV, Plan, Jobs) |
| rs-82 | Boot 0 ms · ping 0.108–0.22 ms · join 4.1–4.9 ms · spawn burst 0 syscalls · 50/50 boti RSS 3.5 MB · combat p50 0.229 ms deaths 0 · STREAM 17 chunks CPU 0.1% · LEAK +0.012 MB/ciclu · persi... |
| rs-83 | (neasignat — pas înglobat într-un pas mai mare; receipt pe #68) |
| rs-84 | (neasignat — pas înglobat într-un pas mai mare; receipt pe #68) |
| rs-85 | (neasignat — pas înglobat într-un pas mai mare; receipt pe #68) |
| rs-86 | (neasignat — pas înglobat într-un pas mai mare; receipt pe #68) |
| rs-87 | (neasignat — pas înglobat într-un pas mai mare; receipt pe #68) |
| rs-88 | plugin set 76→49 jars zero duplicate |
| rs-89 | lag-audit 12 clase |
| rs-90 | plugin pack decision |
| rs-91 | plugin set final RP |
| rs-92 | (neasignat — pas înglobat într-un pas mai mare; receipt pe #68) |
| rs-93 | (neasignat — pas înglobat într-un pas mai mare; receipt pe #68) |
| rs-94 | (neasignat — pas înglobat într-un pas mai mare; receipt pe #68) |
| rs-95 | (neasignat — pas înglobat într-un pas mai mare; receipt pe #68) |
| rs-96 | live recon 169.58.65.236 |
| rs-97 | live probes |
| rs-98 | live jar agent |
| rs-99 | (neasignat — pas înglobat într-un pas mai mare; receipt pe #68) |
| rs-100 | live rollback safety |
| rs-101 | (neasignat — pas înglobat într-un pas mai mare; receipt pe #68) |
| rs-102 | live Arclight baza |
| rs-103 | (neasignat — pas înglobat într-un pas mai mare; receipt pe #68) |

## HIBRID lane: jar + kerneli JNI (rs-104..147)

*oxihybrid-core, microbench FFI, capacități, SIMD*

| rs | ce face / ce a înlocuit / ce e nou |
|---|---|
| rs-104 | HIBRID LANE START: jar oxihybrid-core + kerneli JNI (agentul-2) |
| rs-105 | PAGINA PROIECTULUI = STAREA FINALĂ (rs-105..106): PR 70 MERGED în main + site deploy verde |
| rs-106 | jar CI lane |
| rs-107 | hybrid gate ASM primul |
| rs-108 | kerneli în jar lane |
| rs-109 | bench hibrizi matrix |
| rs-110 | microbench FFI (~65–74 ns/kernel, ~2× vs Java) |
| rs-111 | Census final: 31 proiecte Rust×MC verificate (rs-111: +2 noi excluse cu motiv) — nimic ratat. |
| rs-112 | packet compress hybrid |
| rs-113 | cull hybrid |
| rs-114 | SectionShadow (kernelul citește lumea vie) |
| rs-115 | light_pool hybrid |
| rs-116 | palette hybrid |
| rs-117 | mod jar în server real workflow |
| rs-118 | RELEASE TOT-ÎN-1 PUBLICAT: OxiRP v1.0 — serverul complet în 1 arhivă (rs-118, run [52198363423](https://github.com/Game-Nation/horasio/actions/runs/52198363423)) |
| rs-119 | Census addendum |
| rs-120 | hold 100/100 config declarat |
| rs-121 | hibrid winner matrix (oxihybrid 100%) |
| rs-122 | SIMD cull hybrid 3.81× |
| rs-123 | frame-cache hybrid |
| rs-124 | 2 bug-uri vechi ucise: (1) kernel-tests 0-jobs de la rs-124 = name: cu : necitat în YAML — nu era anomalie GitHub; toate 68 workflows validate acum; (2) E0499 re-aplicat pe linia wip147 (... |
| rs-125 | ^[[0m^[[1m^[[38;5;12m246^[[0m^[[0m ^[[0m^[[0m^[[1m^[[38;5;12m\|^[[0m^[[0m ^[[0m^[[0m// rs-125: touch pentru trigger kernel-tests (diag redstone izolat)^[[0m |
| rs-126 | Onest: redstone MIT + light_full 23 + multiversion 29 + nbt_tape 30 = construite și verzi în lanes vechi (rs-126..143, rs-179, loop162), readucerea lor în main = decizie separată cu garda... |
| rs-127 | Proven scară doc |
| rs-128 | Deci in 21 de zile: de 4 nuclee si 0,72 MB → 27 de nuclee si 27,25 MB (×37 marime, ×6,75 nuclee). fin-uniune-3 are cel mai mare numar de nuclee din tot repo-ul — mai mult decit oricare br... |
| rs-129 | readback guard |
| rs-130 | 2 bug-uri vechi ucise: (1) kernel-tests 0-jobs de la rs-124 = name: cu : necitat în YAML — nu era anomalie GitHub; toate 68 workflows validate acum; (2) E0499 re-aplicat pe linia wip147 (... |
| rs-131 | HOLD re-test rs-131 run 52215161593 = SUCCESS: toate 3 jaruri (arclight-pack / arclight-mods-plugins / oxihybrid) au tinut 100 boti walk 180s cu mods+plugins — boot 73–80s, CPU 34%/4 nucl... |
| rs-132 | LOOP 147 — «testeaza DIRECT» + wiring redstone (rs-132..rs-141, tag backup/loop147-20261228) |
| rs-133 | Kernel light IZOLAT readus COMPLET în serviciu: rs-133 în workspace, rs-140 fix cauza originală (manual_unwrap_or → unwrap_or(-3)) — kernel-tests SUCCESS rs-139 & rs-140 (suita fullă: lig... |
| rs-134 | Redstone FINAL-FORM în jar (rs-134..140): native/kernels/redstone/src/jni.rs — registry de plot-uri cu handle-uri long, 7 simboluri NativeLibrary_redstone (New/Place/Remove/Tick/PowerAt/I... |
| rs-135 | deploy final live |
| rs-136 | Kernel light IZOLAT readus COMPLET în serviciu: rs-133 în workspace, rs-140 fix cauza originală (manual_unwrap_or → unwrap_or(-3)) — kernel-tests SUCCESS rs-139 & rs-140 (suita fullă: lig... |
| rs-137 | EULA bench |
| rs-138 | fetch workflow |
| rs-139 | Kernel light IZOLAT readus COMPLET în serviciu: rs-133 în workspace, rs-140 fix cauza originală (manual_unwrap_or → unwrap_or(-3)) — kernel-tests SUCCESS rs-139 & rs-140 (suita fullă: lig... |
| rs-140 | Kernel light IZOLAT readus COMPLET în serviciu: rs-133 în workspace, rs-140 fix cauza originală (manual_unwrap_or → unwrap_or(-3)) — kernel-tests SUCCESS rs-139 & rs-140 (suita fullă: lig... |
| rs-141 | LOOP 147 — «testeaza DIRECT» + wiring redstone (rs-132..rs-141, tag backup/loop147-20261228) |
| rs-142 | rs-142 — PERF-MULTIPLICATORI (răspuns la întrebarea owner-ului) |
| rs-143 | - kernel-tests SUCCESS ([rs-143 run 52302768826](https://github.com/Game-Nation/horasio/actions/runs/52302768826)) — suita fullă cu 23: oracle Dijkstra (altă structură de cod) confirmă pa... |
| rs-144 | CAPACITATE-MAX (2000 boți p99 21ms) |
| rs-145 | Testul suprem pornit: hold 100 boti walk 180s pe rs-145 (arclight-pack + mods-plugins + oxihybrid) — run 52305567998 în curs; verdict + măsurătoare în 68 la finalizare. |
| rs-146 | 1. GC scos din ecuație — KERNEL 24 gc_free (rs-146..148, CI VERDE): pool off-heap care deține buffer-ele fierbinți (secțiuni/lumină/scratch) cu O SINGURĂ alocare la boot. Dovada mecanică,... |
| rs-147 | BENCH-INDEX audit complet |

## Wirings SRG + kerneli noi (rs-149..197)

*XpMerge, hoppers, stove, ai/physics, honest-known*

| rs | ce face / ce a înlocuit / ce e nou |
|---|---|
| rs-149 | hold 48 boți live |
| rs-150 | mods pack owner |
| rs-151 | - CI: rs-151 FAIL (bug aritmetic: id-ul din payload) → rs-152 FAIL (off-by-one în testul meu) → rs-153 kernel-tests SUCCESS — CI-ul ne-a prins ambele greșeli = doza de testare funcționează |
| rs-152 | - CI: rs-151 FAIL (bug aritmetic: id-ul din payload) → rs-152 FAIL (off-by-one în testul meu) → rs-153 kernel-tests SUCCESS — CI-ul ne-a prins ambele greșeli = doza de testare funcționează |
| rs-153 | - CI: rs-151 FAIL (bug aritmetic: id-ul din payload) → rs-152 FAIL (off-by-one în testul meu) → rs-153 kernel-tests SUCCESS — CI-ul ne-a prins ambele greșeli = doza de testare funcționează |
| rs-154 | Structura branch-urilor: main + 27 de branch-uri rs-128…rs-154 (linia celuilalt agent), 3 arena/, mods-part, harvest/forgerust, soak-results, wip/agent2-snapshot-20261227. |
| rs-155 | rs-155 — RAPORT COMPLET per-cerință (promptul-mamă) + README la zi |
| rs-156 | lineup plugins json |
| rs-157 | REMOVED_MODS out_of_sight |
| rs-158 | 1. ✅ ai_batch (26) — GATA AZI: decizia AI/pathfinding în O trecere zero-alloc: activation 48 blocuri, far-AI eșalonat exact 1/4/tick, path la 60 tick + BUGET 4 căi/tick, urgent bypass, ap... |
| rs-159 | LOOP 152 — PLANUL MAXIMULUI + prima piesă executată: KERNEL 26 ai_batch GREEN (rs-159, tag backup/loop152-20261228) |
| rs-160 | hipride probleme doc |
| rs-161 | PROBLEME-HIBRIZI 17 clase |
| rs-162 | JNI aiDecideAll SUCCESS (rs-162): batch int[]/byte[] pinned, commit-on-OK, catch_unwind, fail-open — kernelul 26 e acum apelabil din jar (verify_jni_names 1/1, 7 constante AI_ în NativeLi... |
| rs-163 | Leția de diag (nou instrument): logurile run-ului mare kernel-tests erau inghițite de infra (EOF la download) → hoppers-test.yml dedicat (model redstone-test) postă logul COMPLET în 68 — ... |
| rs-164 | XpMerge plan |
| rs-165 | SRG table explorat |
| rs-166 | Leția de diag (nou instrument): logurile run-ului mare kernel-tests erau inghițite de infra (EOF la download) → hoppers-test.yml dedicat (model redstone-test) postă logul COMPLET în 68 — ... |
| rs-167 | Leția de diag (nou instrument): logurile run-ului mare kernel-tests erau inghițite de infra (EOF la download) → hoppers-test.yml dedicat (model redstone-test) postă logul COMPLET în 68 — ... |
| rs-168 | clumps_xp kernel |
| rs-169 | 28 physics_decide GREEN din prima încercare (rs-169, 7 teste): entitățile odihnitoare (velocity 0 + pe jos + fără urgent) SAR integrarea fizică — clasa „skip sleeping entities" din era Pa... |
| rs-170 | stove_cook kernel |
| rs-171 | ai/physics wirat |
| rs-172 | cramming kernel |
| rs-173 | LOOP 156 — BOTUL DE EXPERIMENTE PORNIT PE HIBRID (rs-173..177, tag backup/loop156-20261228) |
| rs-174 | == PROBE stats (rs-174, confirmare server) == |
| rs-175 | net_stage hybrid |
| rs-176 | plugin_bus kernel |
| rs-177 | redstone plan |
| rs-178 | ④ Ce mai mutăm în Rust (ordinea): call-site-urile AI/fizică/hoppers/lumină (kernelurile sunt gata — prizele lipsesc, rs-178 1) → plugin bus (1.2–1.5×) → JNI hoppers → WASM v2 (Soulshale =... |
| rs-179 | CI rs-179 SUCCESS din prima încercare (6 teste). Census după această piesă: rămâne 1 cod (Soulshale WASM host v2 — Apache) + 3 idei (minisign releases, gate router, event-guard) — apoi ce... |
| rs-180 | limbo+multiversion+nbttape jni.rs |
| rs-181 | kerneli noi compil |
| rs-182 | #291 redstone sintetic PR |
| rs-183 | (neasignat — pas înglobat într-un pas mai mare; receipt pe #68) |
| rs-184 | NbtWalk plan |
| rs-185 | NbtTapeHook FAZA 1 |
| rs-186 | #296 wirings FAZA 1 |
| rs-187 | LOOP 158 — SCARA DE CAPACITATE: maximul până la lag (rs-187..190, tag backup/loop158-20261228) |
| rs-188 | == PROBE + HEALTH + VERDICT (rs-188, scara de capacitate) din srv/mf/arclight-mods-plugins/hold.raw.txt == |
| rs-189 | decide kernels batch |
| rs-190 | gates registry |
| rs-191 | LOOP 159 — BOTII AU CĂUTAT PROBLEME, TOATE REZOLVATE (rs-191..197, tag probe-final-20261229) |
| rs-192 | ChunkSaveHook curat plan |
| rs-193 | ping_gate limbo Session |
| rs-194 | multiversion feed plan |
| rs-195 | refmap plan |
| rs-196 | honest-known update |
| rs-197 | - „Cunoscute onest (rs-197)" → UPDAT: wirings-urile intrate (298/299); FAZA 2 tracker = piesa mare rămasă |

## Receipt era + FAZA 1 wirings (rs-198..242)

*disciplina rs + cele 5 tick mixins*

| rs | ce face / ce a înlocuit / ce e nou |
|---|---|
| rs-198 | receipt era start |
| rs-199 | ledger discipline |
| rs-200 | prove gate |
| rs-201 | sprint zi |
| rs-202 | inbox agent |
| rs-203 | coadă wirings |
| rs-204 | NbtTapeHook wirat |
| rs-205 | tracker V4 date din hook |
| rs-206 | cramming lot real |
| rs-207 | \| rs-207 \| boot receipts: premain tipărește contoarele StoveCookHook+PluginBusHook la fiecare pornire a agentului \| 254 merged \| javac+JUnit SUCCESS \| |
| rs-208 | PluginGate call-site |
| rs-209 | \| rs-209 \| sondă net/minecraft/world/ChunkHolder în NamePrintGate → deblochează tracker V4 FAZA 2 (holder FULL func_219298_c + access$500 din numele reale, nu inventate) \| 254 merged \... |
| rs-210 | BootExercisers plan |
| rs-211 | boot 1x sintetice |
| rs-212 | hoppers FAZA 3a |
| rs-213 | hoppers lot real pe tick |
| rs-214 | XpMergeHook → clumps_xp (SRG confirmat) |
| rs-215 | - docs/CADOU-2026-12-31.md = planul 5× (call-sites tick real pentru redstone/gc_free/multiversion/limbo/nbt_tape — JNI deja rs-215 de lane-ul paralel, FAZA 2 tracker, plugin host v2, ai_d... |
| rs-216 | stove lot 256 |
| rs-217 | sonde SRG inventoryFull/isEmpty |
| rs-218 | sonde pass-through |
| rs-219 | nbt_tape rs-219 REAL · redstone rs-243 REAL (paleta din NBT) · refmap rs-243 reparat · limbo rs-243 REAL în gate · multiversion rs-244 REAL (handshake) · gc_free rs-244 pool de producție. |
| rs-220 | 3. Calea de save curățată: sinteticele rs-220..235 (~15 JNI + ~20 KB alocări per chunk salvat) → BootExercisers la boot 1×; pe save rămân doar umbrele pe date REALE. |
| rs-221 | kerneli sintetice boot |
| rs-222 | shadow boot 1x |
| rs-223 | sinteze boot batch |
| rs-224 | boot batch 2 |
| rs-225 | boot batch 3 |
| rs-226 | light_full exerciser |
| rs-227 | packet_zlib exerciser |
| rs-228 | ai_decide_1 exerciser |
| rs-229 | physics exerciser |
| rs-230 | hoppers exerciser |
| rs-231 | cramming exerciser |
| rs-232 | plugin_bus exerciser |
| rs-233 | afk exerciser |
| rs-234 | census 53 proiecte |
| rs-235 | cutia de unelte (asprof 4.6, JFR, fast-anything 4.5.0) |
| rs-236 | RUST-MAX regula proiectelor mari — README rând release, About, tag rustmax-2026-12-31, catalog v0.53; strategia una singura |
| rs-237 | update-about 29->31 kerneli (RUST-MAX) + catalog v0.53 citand 90df95b + verify_changelog merge-aware (-m: mergeurile de PR shipesk) |
| rs-238 | 238-redstone tick call-site (FAZA 1 receipts-only) (#291) |
| rs-239 | rs-239: tick call-site FAZA 1 merged, tag rs-239 created. |
| rs-240 | 1. multiversion = DATE REALE: HandshakeGate (ASM descriptor-matched pe ServerHandshakeNetHandler, SRG-proof) + HandshakeHook — protocolul REAL al clientului citit by-type (2 int + 1 enum,... |
| rs-241 | rs-241: tick call-site FAZA 1 merged, tag rs-241 created. |
| rs-242 | rs-242: tick call-site FAZA 1 merged, tag rs-242 created. |

## WIRINGS REALE + A* + audit (rs-243..249)

*redstone/mv/gc/limbo la date reale, A*, best-of-breed*

| rs | ce face / ce a înlocuit / ce e nou |
|---|---|
| rs-243 | upgrade redstone la DATE REALE (paleta din NBT-ul salvat, unpack 1.16.5 non-spanning corect, redstone_wall_torch inclus, sonde isLit/powerAt) + sinteticele rs-220..235 mutate de pe calea ... |
| rs-244 | cadoul cel mare — wirings rămase la DATE REALE (multiversion: HandshakeGate ASM descriptor-matched + HandshakeHook cu protocolul REAL al clientului, heuristica 107..1200 cu refuz la ambig... |
| rs-245 | About DEBLOCAT (ownerul a schimbat GH_AGENT_TOKEN + scos limita de organizatie) — update-about string la adevarul rs-244 (31 kerneli, all wired to real data), docs/RUST-PE-SCURT.md = inve... |
| rs-246 | consistență README (regula proiectelor mari, pasul 2) — 31 kerneli (era 29/25 în 4 locuri), redstone LIVE cu paleta reală (era în coadă), limbo/multiversion cu wire-urile rs-243/244, endu... |
| rs-247 | TOTUL IN 1 — docs/TOTUL-IN-1.md pagina master pe intelesul tuturor (8 sectiuni: ce e in 2 fraze, numerele mari cu dovezi click-abile, schita, kernelii pe grupe, istoria zi cu zi, cum veri... |
| rs-248 | ai_decide v2 — kernelul A* real (path.rs): zero-alloc pe grid intreg (buffer-e fixe 4096 celule / heap 8192), costuri intregi 10/14, regula de colt vanilla, euristica consistenta max(dx,d... |
| rs-249 | AUDIT BEST-OF-BREED (31 kerneli 1-la-1 vs census 53: 27 KEEP, 2 SWAP in coada — worldgen GPL->clean-room, light->light_full consolidare; 1 decizie owner — afk_idle vs EssentialsX live; cl... |


## Cel mai bun din lume — unde stă fiecare piesă (rezumat)

Kernelii de azi = **27 din 31 sunt cel mai bun disponibil** (auditul 1-la-1). Cele 2 swap-uri în coadă + 1 decizie:

| Schimbare | Ce se scoate | Ce intră (cel mai bun din lume) |
|---|---|---|
| worldgen | port GPL-3.0 (carantinat) | **clean-room Perlin** (math public-domain + spec vanilla, idei Horizon MIT) |
| light | kernelul `light` separat | **light_full (12–28×) + light_pool** consolidat |
| AFK | două reguli (kernel + EssentialsX) | **o singură regulă** — decizia ownerului |

## Cum verifici orice rând

1. Receipt-ul pe #68 (caută „rs-NNN")
2. Run-ul GitHub Actions din BENCH-INDEX
3. Tag-ul rs-NNN din lista de tags/releases

*Generat în rs-250 (2027-01-02). Sursa: receipts #68 + git log + releases.*
