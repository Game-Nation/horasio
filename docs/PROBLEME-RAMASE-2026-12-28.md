# PROBLEMELE CARE RĂMÂN — inventarul PE CALEA REALĂ (2026-12-28, rs-178)

_Răspuns la owner: „ce probleme mai are proiectul nostru care trebuie rezolvate cu Rust?"_
Verificat ACUM pe cod (grep pe call-site-uri), nu din memorie. Tot ce e mai jos are locul
exact în repo unde se rezolvă.

## PROBLEMA #1 — KERNELURI GATA, CALL-SITE-URI LIPSA (cea mai mare; fără ea kernelurile nu măsoară nimic)

Verificat azi: `aiDecideAll`/`physicsDecideAll`/hoppers sunt declarate în NativeLibrary și
wirate JNI, dar **NIMIC din server nu le apelează încă** (grep = doar declarația). Stare pe fiecare:
- **AI (ai_batch #26)** → call-site lipsă: mixin pe `ServerLevel.tickNonPassengers`/`Mob.serverAiStep`
  (fază: colectează lotul, apelează o dată/tick). Fișier de creat: `mixin/AiDecideMixin.java`.
- **Fizică (physics_decide #28)** → call-site lipsă: mixin pe `Entity.baseTick`/`LivingEntity.tick`
  cu scurt-circuit pentru O_SLEEP. Fișier: `mixin/PhysicsDecideMixin.java`.
- **Hoppers (#27)** → call-site lipsă: mixin pe `HopperBlockEntity.snoop`-transfer (`tryMoveItems`).
  Fișier: `mixin/HopperDecideMixin.java`.
- **Lumină (light_full #23)** → call-site lipsă: hook pe place/remove (`Level.setBlock` → lightFullPropagate,
  fail-open) — LIGHT-02 din docs/NEXT.md, cel mai mare câștig (12–28×).
- **Redstone (#22)** → call-site lipsă: adapter plot-uri ↔ blocuri reale la place/remove/redstone tick
  (motorul e wirat JNI, lumea reală nu e conectată).
- **Cramming (măsurat 470×)** → call-site BLOCAT de SRG (cunoscut din READMΕ: „SRG-blocked la
  call-site") — de rezolvat cu acces prin remapping la build (ForgeGradle/SRG la runtime).
- **Tracker_delta (4.3–5.1×)** → ASM gate faza 1 pus; faza 2 (routing real) după 0-mismatch.

## PROBLEMA #2 — PROBES cu confirmare incompletă (testul suprem la gameplay write)
ACTION_PROBE: attempts OK, confirmed=0 (ack de dig pe Arclight neconfirmat în 8s) — calea ack
(packet names/câmpuri pe hibrid) de mapat cu ACTION_ACK_DIAG publicat în #68. PLACE_PROBE: print
doar la stop (de făcut per confirmare). Ambele = bot-side, nu server-side (hold-ul e verde).

## PROBLEMA #3 — ENDURANCE 24h + A/B atribuit kernelurilor (numerele finale)
Hold-ul de 180s e verde ×N; lipsește: soak 24h pe build final (RAM plat + TPS 20 + zero kick),
A/B „cu kernels ON vs native_off=1" pe același run (inputul există în hold.yml!) = câștigul
de tick atribuit Rustului, dovedit pe același bench.

## PROBLEMA #4 — MULTIVERSION + LIMBO + WASM (piesele viitorului, gata de legat)
limbo #25 (kernel gata rs-153) → call-site pe gate; multiversion handshake (PicoLimbo tables);
WASM host v2 (Soulshale Apache + wasmtime); plugin bus Rust (1.2–1.5×).

## PROBLEMA #5 — INFRA (nu cod)
Forge CDN 403 în CI (runner self-hosted = rezolvă); artefacte MF-HOLD EOF la download (posterul
#68 = rezolvat); VPS deploy cu bundle-ul versiunea-finala-1.0 (owner approve înainte).

---
**Ordinea = #1 (call-site-uri AI/physics/hoppers/light, în această ordine de risc) → #2 → #3 → #4.**
Fiecare cu CI verde înainte de „gata", ca până acum.
