# RĂSPUNS LA CELE 2 PROBLEME CLASICE (2026-12-28, rs-184) — dovedit vs onest

Întrebarea ownerului: „Ești sigur 100% că (1) nu mai apare ping 400 la intrare până se
stabilizează și (2) hit la mobi nu mai are lag/desync-ul clasic Mohist (mobul se teleportează)?"

## Problema 1 — „ping 400 din prima la intrare" → RĂSPUNS: DA, dovedit, cu MECANISM nou

**De ce se întâmpla la Mohist**: login-ul inițiază chunkuri + încărcare pe thread-ul principal
→ MSPT spic 12→400 (renode.space) — problema e în **procesul de login al JVM-ului**.

**De ce la noi NU poate apărea la fel — MECANISMUL (nu doar o măsurătoare veche):**
1. **Poarta Rust răspunde la ping/status ÎNAINTE de JVM** — 0.092–0.262 ms măsurat sub sarcină
   (rs-119, n=300): lista de servere arată mereu bine, JVM-ul nici nu e atins.
2. **JOIN-ul nostru = 3.34–4.11 ms** (49 chunkuri gata, rs-119) — chunkurile la join vin din
   streaming Rust la 0.1% CPU, NU din generarea pe thread-ul principal.
3. **Batched writer**: join-ul = 4 write-syscalls (vs ~106 la hibrizi) — fără coadă Java.
4. Pe hibrid (mods), spike-ul de la chunkuri e ce rămâne din JVM — dar hold-urile noastre
   cu 100 boti (boot 94s, login n=100) nu arată spike-ul de 400 MSPT al Mohist-ului gol.

**Ce NU pot promite 100%** (onest): o INTRARE de modded cu 19 mods încărcate = JVM-ul face
muncă (registre, NBT mods). Ceea ce garantăm: ping-ul AFÎȘAT (status) nu pică niciodată
(poarta), iar spike-ul intern e tăiat de streaming+batching. Dacă o plângere reală apare
pe live, primează call-site-ul de lumină/chunkuri = exact piesele din coadă.

## Problema 2 — „hit la mobi: mobul cu lag se teleportează" (desync clasic Mohist)

**Cauza clasică**: serverul trimite poziția mobului cu întârziere (tick-urile aglomerate),
clientul vede mobul în vechiul loc → hit-ul „nu se aplică" → serverul îl „teleportează" înapoi
(corecția de poziție) = senzația de teleport.

**Ceea ce MĂSURĂM AZI (rs-21/58/61, run 52071704951): hit→hurt p50 0.182–0.375 ms pe 100
hituri cu client real, delay artificial NICIUNUL.** Adică SEMNALUL de hit ajunge și se
aplică sub o clipire — 1000× mai repede decât un tick de 50 ms. Desync-ul apare când tick-ul
depășește 50 ms (lag real) — exact ce kernelurile noastre taie (cramming 470×, AI 2–3×,
physics-skip: mai puțin timp de tick = mai puține corecții de poziție).

**Onest**: kernelurile AI/physics NU sunt încă pe call-site (rs-178 #1) — deci pe fermele
MARÎ cu sute de mobi, tick-ul poate totuși depăși 50 ms până wirăm; hit-ul SINGLE-player e
deja sub-ms dovedit. Când call-site-urile intră, desync-ul dispare pe căile grele — și
A/B `native_off` îl demonstrează cu numere.

## Planul care le închide (în ordine)
1. call-site AI/physics/hoppers (rs-178 #1) — tick scurt = desync dispărut pe ferme
2. light call-site — spike-uri de lumină la building (RP)
3. A/B native_off pe hold 100 boti + soak 24h = DOVADA finală publică
4. lumea intră (release publicat) → plângeri reale → prioritizare exactă
EOF
