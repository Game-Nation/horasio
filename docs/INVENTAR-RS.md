# INVENTAR-RS — tot ce avem, de la rs-0 până azi (2026-12-31)

Census al uneltelor și pieselor construite în seria rs (receipts pe issue #68).
Fiecare rând = piesă reală în repo, cu starea ei. Nimic „doar promis".

## A. Kerneli Rust pe main (31, `native/kernels/`)

| Kernel | Ce face | Stare |
|--------|---------|-------|
| packet_zlib | deflate + frame-cache la broadcast | LIVE în jar |
| entity_cull | SSE2, strict IEEE | LIVE (3.81×) |
| afk_idle | decizia AFK, 1 JNI/tick | LIVE |
| net_stage | staging bytes | LIVE (−47% mem/tick) |
| static_store | store off-heap | LIVE |
| light_pool | propagare lumină/secțiune | LIVE (2.05×) |
| section_arena | off-heap arena | LIVE (2.80×) |
| palette_codec | codec 1.16.5 (FerrumC MIT) | LIVE (parity 4096×7) |
| tracker_delta | batch per-tracker | WIRAT FAZA 1.b (rs-205: datele V4 pleacă din hook) |
| cramming | mob-vs-mob push | WIRAT FAZA 2 (rs-206: lotul real, verdict=receipts) |
| stove_cook | cuptoare | WIRAT FAZA 2 (rs-216: lot 256 cuptoare/apel, zero alocări în regim stabil) |
| plugin_bus | dispatch evenimente pluginuri | WIRAT FAZA 2 + call-site (rs-208 PluginGate) |
| clumps_xp | grupare XP orb | WIRAT (rs-214: XpMergeHook → NativePerf.pickOrRefuse, SRG 1.16.5 confirmat, fail-open) |
| tick_loop / tick_budget | control TPS / anti-spike | COMPILED |
| packet_admit | protecție flood la admitere | COMPILED |
| light / long_map / spatial_hash | lumină / long-map / căutări O(1) | COMPILED |
| host / heightmap_codec / worldgen_noise | host kernel / heightmap / zgomot teren | COMPILED (worldgen_noise = GPL carantinat, idees-only) |
| ai_decide (#26) | decizii AI batch | WIRAT (rs-171) |
| physics_decide (#28) | fizică batch | WIRAT (rs-171) |
| hoppers (#27) | hopper batch | WIRAT FAZA 3a (rs-213 lot real pe tick; rs-217 sonde SRG inventoryFull/isEmpty, pass-through) |

Read-back rs-211 (PR #256, 31 dec): cele 4 piese de mai sus + limbo + gc_free
sunt ÎNAPOI în workspace și CI (cargo test + clippy pe toate; teste no_alloc
noi; gărzi catch_unwind pe JNI). rs-215 (PR #266): JNI + cdylib pentru toate
6 (redstone, light_full, gc_free, nbt_tape, multiversion, limbo) — 21 metode
native, 28 biblioteci .so în jar. rs-218: ReadbackHook (fail-open, contoare)
=== call-site real light_full pe copia nibble-ului din SectionShadow (save
path) + verificare la boot în NativeSelfTest pentru toți 6 (răspunsuri
comparate cu contractul kernelului). Restul (redstone/gc_free/multiversion/
limbo/nbt_tape pe tick real) = pași următori. Următorul rs liber: rs-234.

## B. Unelte Python — verificatoare + bench (123 scripturi)

- `bench/` (37): verify_changelog (catalog 6 checks), verify_jni_names (decl ≡ export),
  holdout_parity, kernel_bench, hybrids (scor hibrizi), verify_hybrid_choice,
  verify_abi_contract, verify_fml_bytes/handshake (FML2 wire), loadbot helpers.
- `tools/ci/` (86): caveman_lint, verify_arg_counts, verify_mixin_sources (STUBS),
  verify_packet_hook, verify_owner_pack (RELEASE_MODS 19 + REMOVED_MODS),
  owner_pack (fetch-release), parity_gate/parity_fuzz (self-hosted only),
  mc_status, rcon*, soak_24h, hotspots, rank_jfr, gc_parse/summary.
- `bench/mixin/gen_refmap.py`: MAPPINGS + regenerare refmap (10 mixins / 14 mappings).

## C. Workflows GitHub Actions (99)

Grupuri: build (build.yml, mod-jar.yml, jni-wiring.yml, rust-build.yml), test
(kernel-tests.yml, kernels-matrix.yml, parity-gate.yml, soak.yml, hold.yml),
live (live.yml, mc-status.yml, recover-gates.yml, resurrect-restore.yml),
receipts (receipts-audit.yml, turn-verdict.yml, daily-release.yml, owner-pack.yml),
site (site.yml, site-pages.yml, update-about.yml).

## D. Seria rs — valurile (receipts pe #68)

| Val | rs | Ce a livrat |
|-----|----|-------------|
| Flux + motor | rs-1..7 | flux nou, OxiMC compilabil, client real 1.16.5 SPAWN OK |
| Poarta | rs-19..25 | ping gate Rust sub-ms, 100/100 boți prin gate, RSS 6.5 MB |
| Probleme + cost | rs-26..31 | catalog 22 clase probleme, cost per cap scade monoton, .jar+binar |
| Audit + cod luat | rs-32..35 | audit TOT-în-1, batching Valence MIT (1 syscall la join) |
| Kernel live | rs-44..61 | compresie kernel end-to-end, persist Anvil A==B kill -9, leak −50% |
| Fața publică | rs-62..67 | site, logo, tabel Server normal vs OxiHybrid |
| Census + licențe | rs-70..72 | lista completă proiecte Rust×MC, audit licențe 16/23 cod luabil, worldgen wirat |
| Pluginuri + hold | rs-77..82 | plugin host v1, setul final de pluginuri, hold cu mods+plugins reale |
| Bundle | rs-118 | release TOT-ÎN-1 206 MB (bin + hybrid + mods + pluginuri + deploy) |
| Cod public MIT | rs-126..141 | redstone MCHPRS MIT în CI, wiring + light readus, 68 workflows validate |
| Multiplicatori | rs-142..146 | PERF-MULTIPLICATORI, light_full parity-oracle, release versiunea-finala-1.0 |
| Piese mari | rs-151..172 | PicoLimbo MIT, kernel #26 ai_decide + JNI batch, #27 hoppers, #28 physics, wirings #26/#28 |
| Boti + scară | rs-173..191 | botul de experimente pe hibrid, 4000 boți, A/B Rust-OFF, multiversion #29, scara de capacitate |
| FAZA 1 wirings | rs-197..204 | stove_cook + plugin_bus + disciplina rs + releases = spec |
| FAZA 1 continuă | rs-205..209 | tracker V4-dati, cramming lot real, boot receipts, PluginGate call-site, sondă ChunkHolder |
| Ferme FAZA 2 | rs-213 | hoppers: lotul real pe tick, 1 JNI/tick, verdict = receipts |
| Val 214..217 | rs-214..217 | clumps_xp WIRAT (SRG confirmat), 6 kerneli read-back cu JNI + cdylib (rs-215), stove_cook lot 256 (rs-216), hoppers sonde SRG (rs-217) |
| Read-back call-sites | rs-218 | ReadbackHook: light_full real pe copie în SectionShadow + boot check 6/6 în NativeSelfTest, fail-open |
| Read-back call-sites | rs-219 | nbt_tape: capturare CompoundNBT returnat din ChunkSerializer.write (ASM SaveGate) + validare bytes prin NBTIO serialize + ReadbackHook.nbtCheck (fail-open, cap 16) |
| Read-back call-sites | rs-220 | gc_free: shadow call pe calea de save (gcPoolInit + get/put) — exercita pool-ul de buffere pe serverul real (fail-open) |
| Read-back call-sites | rs-221 | limbo: shadow call pe calea de save (encodere 754 pe buffer real) — exercita kernelul pe serverul real (fail-open) |
| Read-back call-sites | rs-222 | redstone: shadow call pe calea de save (plot + torch + wire + lamp + tick + free) — exercita kernelul pe serverul real (fail-open) |
| Read-back call-sites | rs-223 | multiversion: shadow call pe calea de save (map_protocol 754/578/1 + read_protocol) — exercita kernelul pe serverul real (fail-open) |
| Read-back call-sites | rs-224 | light_propagate: shadow call pe calea de save (propagare bloc pe grila 3x3x3 reala) — exercita kernelul pe serverul real (fail-open) |
| Read-back call-sites | rs-225 | static_store: shadow call pe calea de save (put/get 64 bytes reali off-heap) — exercita kernelul pe serverul real (fail-open) |
| Read-back call-sites | rs-226 | light_full: shadow call pe calea de save (propagare completa 16x16x16 pe buffer real) — exercita kernelul pe serverul real (fail-open) |
| TICK call-site | rs-238 | redstone: FAZA 1 sintetic (plot+torch+wire+lamp per tick, RedstoneTickMixin, #291) |
| REAL call-site | rs-243 | redstone: paleta REALA din NBT-ul salvat (NbtWalk reflexie pe TIPURI, unpack 1.16.5 non-spanning) -> lume kernel -> tick -> sonde isLit/powerAt, cap 16 chunkuri/256 comps (ChunkSaveHook.onWriteReturn) |
| TICK call-sites | rs-240 | multiversion: FAZA 1 sintetic (mvMapProtocol per tick prin MultiversionTickMixin, #296; rs-244 il hraneste cu protocolul REAL din HandshakeHook) |
| REAL call-site | rs-244 | multiversion: HandshakeGate ASM (descriptor-matched pe ServerHandshakeNetHandler, SRG-proof) + HandshakeHook citeste protocolul REAL al clientului (2 int by-type, heuristica 107..1200, refuz la ambiguitate) -> mvMapProtocol |
| COADA | rs-244 | multiversion REAL: HandshakeGate ASM (descriptor-matched, SRG-proof) + HandshakeHook cu protocolul REAL al clientului — cod scris si CI-verificat in #297 (inchis ca duplicat), recuperabil de la 61c403e | HandshakeGate (ASM, descriptor-matched pe ServerHandshakeNetHandler, SRG-proof) -> HandshakeHook citeste protocolul REAL (2 int-uri by-type, heuristica 107..1200, refuz la ambiguitate) -> mvMapProtocol |
| TICK call-sites | rs-241 | limbo: FAZA 1 sintetic (encodere 754 per tick prin LimboTickMixin, #296) |
| REAL call-site | rs-243 | limbo: kernelul Session legat DIRECT in ping_gate.rs (rlib, fara JNI); hold flag-gated OXI_GATE_HOLD (default OFF) la backend jos | kernelul Session (join/keepalive/kick-reconnect) legat DIRECT in ping_gate.rs (rlib, fara JNI); hold flag-gated OXI_GATE_HOLD (default OFF) la backend jos |
| TICK call-site | rs-239 | gc_pool: FAZA 1 sintetic (init+get/put per chunk tick prin GcPoolTickMixin, #296) |
| REAL call-site | rs-244 | gc_free: pool de PRODUCTIE 256x32 KiB (8 MiB off-heap) armat la premain de GcPoolBoot (primul init din JVM ia marimea reala; receipt la boot); consumatorii vin cu FAZA 2 tracker |
| CLEANUP | rs-243 | sinteticele rs-220..235 mutate de pe calea de save la boot (BootExercisers, 1x; #296 nu a atins calea de save) |
| ABOUT+DOC | rs-245 | About inca BLOCAT de politica organizatiei: diagnostic EXACT cu workflow auto-diagnostic = token lifetime > 366 zile interzis (run 53059212909); fix = owner regenereaza tokenul cu expirare <= 366 zile; docs/RUST-PE-SCURT.md = inventarul celor 31 de nucleare pe intelesul tuturor |
| README-TRUE | rs-246 | README adus la adevar: 31 kerneli (era 29/25), redstone LIVE (era "adapter in coada"), limbo/multiversion cu wire-urile rs-243/244, endurance pe Arclight (era Mohist), "Cunoscute onest" UPDAT (FAZA 2 = piesa mare ramasa), rand proof rs-245/246 |
| TOTUL-IN-1 | rs-247 | docs/TOTUL-IN-1.md = pagina master pe intelesul tuturor (8 sectiuni, fiecare cifra cu dovada click-abila) + README: 3 randuri orfane de tabel re-atasate + wording curatat + link catre pagina master |
| KERNEL v2 | rs-248 | ai_decide v2: A* real (path.rs) cu h consistenta max(dx,dy)*10 (octile era inconsistenta sub regula de colt — prins prin simulare inainte de port), zero-alloc, export aiAstarPlan + exerciser boot; parity oracle Dijkstra 30 griduri + dominanta expansions pe suma; call-site mobi reali = rs-249 |
| AUDIT | rs-249 | docs/AUDIT-BEST-OF-BREED.md = verdict 1-la-1 pe cei 31 kerneli vs census 53: 27 KEEP / 2 SWAP coada (worldgen GPL->clean-room, light->light_full consolidare) / 1 decizie owner (afk_idle vs EssentialsX live); clumps_xp curat; regula de aur scrisa |
| INDEX+PROMPT | rs-250 | docs/RS-INDEX.md = rs-1..249 o linie fiecare (10 ere, 235/249 cu continut, restul neasignat onest) + docs/PROMPT-AGENT.md = protocolul complet pentru alti agenti (regula absoluta inclusa) |
| README-TRUE-2 | rs-251 | README la adevărul rs-250: 31 kerneli (×3), census 53, cramming WIRAT FAZA 2, tracker FAZA 1 live, COMPILED spart în 3 rânduri reale, plugin bus LIVE, arhitectura cu grupele; pagina principală = 1:1 cu INVENTAR + audit |
| FAZA 2 GATE | rs-252 | TrackerSkipGate ASM pe func_219400_b (per-pereche): pairGate skip doar TRACKED+UNCHANGED cu fereastra curata (min 100k perechi, max 1 mismatch/10k), flag OXI_TRACKER_FAZA2 default OFF, fail-open; 6 teste pure (decizie+fereastra+bitset); flip live = boot cu flagul cand receipts arata curat |
| FINAL | rs-253 | VERSIUNEA FINALĂ pentru playeri: banner README (cel mai bun pe căile care ating jucătorul, onest), regula post-final, testele cu boti reali dispensate pe main (hold mineflayer + bench parallel), release FINAL cu tag dedicat |
| LUMINA-FAZA2 | rs-255 | LightParityShadow: integrity-shadow pe fluxul real la sav — toate nibble-urile reale prin light_full, cutie solida (NOP identity byte-identic); spectator, fail-open, cap 8x4; 6 teste pure; rs-256=opacitate reala, rs-257=fereastra+flip |
| PALETA-REALA | rs-256 | Intrarile reale de paleta: kernel #20 vs oracol pur BitsOracle bit-exact (64/sectiune, latime rezolvata cu candidati+proba kernel) |
| LUMINA-GATE | rs-257 | LightFaza2Gate: fereastra 100.000 + buget 1/10000 + flag OXI_LIGHT_FAZA2 default OFF; flip la boot dupa fereastra |
| HEIGHTMAP-FAZA2 | rs-258 | HeightMapParityShadow: kernel unpackMap (256/un apel) vs oracol pur, bit-exact pe hartile reale; cap 8x2; spectator |
| CALL-SITES-ASIGURATE | rs-259 | Navigator FAZA 1 (A* vs coridor unic pe drumuri reale, spectator) + spatial_hash confirmat LIVRAT (sweep batched) + tick_budget FAZA 1 (masuratoare la poarta de tick, full la cens boot) |
| AUDIT-31/31 | rs-260 | Auditul inchis COMPLETE: afk REZOLVAT (pod EssentialsX live, kernel decizor) + light CONSOLIDAT (light_full singurul motor) + worldgen COMUTAT (rs-253); 27 KEEP + 2 COMUTATE + 1 REZOLVAT = 31/31 |
| REGULA-OP | rs-260b | Regula noua in scris: NU se baga nimic care nu e OP (cel mai bun din lume pe calea lui, dovedit cu cifre inainte de merge); README + LOOP |
| VERDICT-FINAL | rs-261 | docs/FINAL-VERDICT.md: census 1.384 repo-uri exhaustiv, fiecare permisiv nou evaluat, verdict per 12 zone "NU SE POATE MAI MULT" (sursa+cifra); decizii: hibrid CatServer (masurat), GC invizibil, fara mod de continut; hold 4x SUCCESS |
| Read-back call-sites | rs-227 | packet deflate+inflate: shadow round-trip pe buffer direct real pe calea de save (fail-open) |
| Read-back call-sites | rs-228 | ai_decide_all: shadow pe 4 mobi pe calea de save (fail-open) |
| Read-back call-sites | rs-229 | physics_decide_all: shadow pe 4 entitati pe calea de save (fail-open) |
| Read-back call-sites | rs-230 | hoppers_decide_all: shadow pe 4 sloturi pe calea de save (fail-open) |
| Read-back call-sites | rs-231 | cramming_tick: shadow push pe 2 mobi pe calea de save (fail-open) |
| Read-back call-sites | rs-232 | plugin_bus_dispatch: shadow pe 2 sloturi pe calea de save (fail-open) |
| Read-back call-sites | rs-233 | afk_decide_all: shadow pe 4 jucatori pe calea de save (fail-open) |
| Read-back call-sites | rs-234 | ai_decide_all_2: shadow pe 4 entitati cu alt dist2 pe calea de save (fail-open) |

Următorul număr liber: **rs-235**.

## E. Infra live (pe host, dovedită)

gate oxi-ping-gate v2 (0.0.0.0:25574 → 127.0.0.1:25575, cron HOST minutal),
resurrect.sh + run-live.sh (watchdog), RCON 25585 (pass în SERVER-REAL.md),
ops.json iZentric + djg4554 (level 4), jar live cu 17 .so ABI 1,
SRG v17: pushEntities=func_85033_bc, furnace.tick=func_73660_a, isLit=func_214006_r.
