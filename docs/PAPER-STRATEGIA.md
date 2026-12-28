# PAPER-STRATEGIA — «nu am ales vanilla, am ales performanța» (2026-12-28, rs-169)

_Paper a devenit standardul de performanță al lumii MC prinexact asta: comportament
IDENTIC (același gameplay, aceleași API-uri), dar interiorul rescris la fiecare cale
fierbinte. Noi aplicăm aceeași filozofie, UN NIVEL MAI ADÂNC: interiorul nu e Java
patch-uit, e Rust. Fiecare rând: patch-ul cunoscut al Paper → kernelul nostru echivalent._

| Ce a făcut Paper (public, cunoscut) | Ce facem NOI (Rust, mai adânc) | Starea noastră |
|---|---|---|
| motor de lumină rescris (Starlight) | **light_full #23** — sky+block, oracle-parity | în jar, rs-143 ✅; call-site urmează (12–28×) |
| optimizare hoppers (hopper-check/transfer config) | **hoppers #27** — decizia în kernel, cooldown vanilla 8 | rs-167 ✅ |
| throttle AI (entity-activation-range, stagger) | **ai_batch #26** — 1/4 far-AI, buget 4 căi/tick, urgent bypass | rs-159 ✅ |
| skip entități adormite / collision skipping | **physics_decide #28 — AZI** | rs-169 |
| chunk system rescris (TACS) | streaming la cerere + worldgen nativ | măsurat 0.1% CPU (rs-61) |
| rețea optimizată (single-thread writer fix-uri) | packet_zlib + frame-cache + batched writer 4 syscalls | tick p50 −50% (A/B) |
| GC tuning (config G1/ZGC) | **gc_free #24** — ZERO alocări pe căile hot + arena off-heap 2.80× | rs-148 ✅ |
| event bus rapid (ignoreCancelled early) | plugin bus (coadă, 1.2–1.5×) | următorul |
| muliversion? NU (Paper=1 versiune) | NOI ADAUGĂM: multiversion pe gate (PicoLimbo) | rs-153 ✅ kernel |

**Regula Paper copiată 1-1**: dacă un kernel ar schimba VIZIBIL comportamentul (drop-uri,
recepe, hitbox, timing vizibil), nu intră — așa am respins: re-implementarea registrelor
modded, region ticking (anti-lesson Horizon), Folia-style threading (rupe pluginuri).
**Diferența noastră vs Paper**: Paper repară Java-ul din interior (patch-uri la vanilla);
noi scoatem aritmetica din Java TOTAL (JNI, zero GC pe căi hot) — dincolo de ce poate Paper.

---
_Următorul în stilul Paper: physics_decide (#28) → plugin bus → light call-site → măsurătoare
A/B pe hold cu 100 boti = „am ales performanța" dovedit cu numere, nu cu cuvinte._
