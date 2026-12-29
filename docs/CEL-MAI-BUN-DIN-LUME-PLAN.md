
## MĂSURĂTORILE DE AZI (2026-12-29, „copiază maximul posibil" — rezultate reale)

1. **A/B `native_off` la 200 boti**: IDENTIC cu ON (0 morți, p99 21ms). Concluzia onestă:
   deciziile Rust nu COSTĂ nimic (fail-open funcționează — off = deconectat real prin
   OXIHYBRID_DISABLE); câștigul lor apare unde coada prezice: ferme + scară, nu idle-walk.
2. **SWAP zune-inflate: RESPINS de gardă** — testul `no_alloc` propriu a FAILED (alocare
   Vec per frame). Regula ownerului (zero alocări steady-state) > viteza. zlib-rs rămâne.
   Procesul a funcționat exact cum a fost gândit: swap-ul doar cu prag → pragul avea un
   STOP mai important în fața lui.
3. **WATCH nou**: rust-deflate 0.4 (Sep 2026, „written from scratch, constant memory, never
   panics") — dacă apare API fără alocare pe zlib decode, îl testăm cu același prag.
4. **Fermele (hoppers/stove/clumps)**: contractele kernelurilor citite (decide_hoppers
   in-place PULL/PUSH/IDLE; stoveCookStep in-place) — wiring-ul lor cere semantica vanilla
   citată riguros (risc gameplay) → rămâne lucrarea de loop-ul următor, cu citirea metodelor.
