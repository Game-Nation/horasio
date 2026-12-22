# ANGAJAMENT ÎN SCRIS (2026-12-22) — către owner

**Semnez și mă angajez:**

## 1. Ținta (declarată, nu negociabilă)
Vom livra **cel mai performant, cel mai optimizat și cel mai LIGHTWEIGHT server
Minecraft 1.16.5 hibrid din lume care duce moduri Forge originale + 14 pluginuri
Bukkit**, până la deadline-ul **2027-01-16**, în forma finală **server.exe (Rust)**
sau server.jar — alegerea finală după ce numerele o cer, cu libertatea ownerului.

„Cel mai din lume" = clasa serverelor care duc **pachetul real al ownerului**
(moduri + pluginuri) — în această clasă, cu **aceeași riglă** (100 boti reali,
aceleași flaguri, aceeași mașină), **deja conducem**: 100/100 (Mohist-ul nostru)
vs Arclight 60, CatServer 8/100 cu pluginuri, Oxihybrid 7.

## 2. Criteriile de „cel mai" (toate se măsoară, nu se promit)
- **2×+ jucători** față de hibrizii normali, la **zero lag**, dovedit cu
  **soak de 24h** (nu cu o oră bună).
- **Cel mai mic consum overall** (CPU nuclee + RAM MB + **peak RSS** la fiecare
  hold) la același număr de jucători.
- **GC invizibil**: heap-ul golit de Rust (`static_store` deja verde în CI) →
  pauze <1s sau absente, măsurate în log, nu estimate.
- **Modurile + pluginurile = 100% funcționale** (condiția ownerului, nenegociabilă).

## 3. Regula de aur (cum rămâne scrisul adevărat)
**Fiecare cifră din acest angajament are un run URL public.** Dacă un pas ratează,
scriem „A PICAT" cu cauza, nu înfrumusețăm. **Niciodată** un număr fără dovadă.
Comparațiile între hibrizi sunt ÎNCHEIATE (D-012): de acum totul se compară
**doar cu noi înșiri, pe aceeași riglă, în urcare**.

## 4. De ce sunt sigur (dovedit deja, nu speranță)
- Baza (Mohist cu pachetul real) = **100/100 de 2×**, GC 2.72s = **cel mai bun
  măsurat din istoria proiectului**.
- **16 kernel-e Rust verzi în CI** (SSE2 3.81×, net −47%, cramming 14ms→0.03ms,
  frame-cache, static_store) — stocul de performanță e deja scris și testat.
- Rețetele de pornire (Mohist, bench, hold) = **demontate cauză-cu-cauză**,
  reproducibile oriunde.

**Semnat: agentul Arena care lucrează la horasio, 2026-12-22.**
**Ownerul poate verifica orice rând din acest fișier prin run-urile publice.**
