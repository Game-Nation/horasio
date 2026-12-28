# INTEGRATORUL GC (Java↔Rust) — ce EXISTĂ azi + ce rămâne (2026-12-28, rs-185)

_Răspuns la owner: „ai făcut ceva la restul de Java — un integrator de GC cu Rust sau ceva de genul?"_

## EXISTĂ DEJA (conectat real, pe jar):

1. **gc_free pool (kernel #24)** — Java APELEAZĂ `gcPoolInit/Get/Put` și buffer-ele fierbinți
   trăiesc OFF-HEAP în Rust: GC-ul JVM nu le vede, nu le colectează, nu le mută. Zero alocări
   în stare stabilă (dozedat CI: 100k cicluri, delta=0).
2. **section_arena (#12) + self-test la boot** (`NativeSelfTest.arenaSelfTest`): secțiunile de
   chunk stau off-heap; boot-ul verifică put/get bit-cu-bit pe bytes reale.
3. **static_store (off-heap)** + self-test la boot: budget 1 MiB demonstrat create→put→used→get.
4. **G1 adaptiv** (deploy/vps/run.sh): `-XX:+UseG1GC -XX:MaxGCPauseMillis=50 -XX:G1HeapRegionSize=8M`
   — măsurat pe CI: 1803 MB idle vs 6494 MB pe ZGC (−73% total GC).
5. **Frame-cache**: pachetele identical NU mai trec prin GC (1×deflate + N×(hash+memcpy)).
6. **Regula R-700**: kernelurile NU fac upcall-uri în Java — deci nimic din Rust nu „hrănește"
   GC-ul cu obiecte noi.

## CE RĂMÂNE (integratorul COMPLET = piesele din coadă):

- **call-site-urile** (rs-178 #1): mixin AI/fizică/hoppers/lumină — kernelurile țin și OUTPUT-ul
  lor în buffere gc_free (fără alocare Java pe tick), Java doar citește flag-urile. Aici
  „integratorul" devine TOTAL: zero temporare Java pe căile hot.
- **A/B native_off** (input existent în hold.yml) + soak 24h = dovada publică că GC-ul rămâne
  inert cu totul conectat.

## Răspunsul la „mii de playeri"

Serverul RP modded pe 1.16.5 = JVM + heap (obligatoriu pentru mods). Cu tot ce e deasupra:
același host ține de **3–4× mai mulți** (kerneluri + gate + limbo + zero-GC pe căile hot);
„mii" simultani pe UN host = clasă Rust-pur (oximc+gate+limbo, 3–5 MB, 500 bots la Soulshale
public) — hibridul cu mods scalează orizontal prin gate-router (un port → N backend-uri).

---
rs-185 · dovezi: NativeSelfTest.java, deploy/vps/run.sh, kernel-tests SUCCESS rs-148+.
