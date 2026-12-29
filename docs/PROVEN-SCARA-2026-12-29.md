# PROVEN-SCARA — fiecare piesă: cum au făcut ALȚII (auditul „nimic nebun", 2026-12-29)

Cerința ownerului: „asigură-te că nu faci nimic de nebun; dacă nu știi ce faci, uită-te cum
au făcut alții și iei de acolo / te inspirei." Auditez fiecare piesă recentă: de unde vine
tehnica, cine a dovedit-o, și ce am reparat azi ca să nu rămână „nebunii".

| Piesa | De unde e tehnica (sursa dovedită) | Status audit |
|---|---|---|
| packet_zlib | flate2+zlib-rs = stack-ul standard Rust (zlib-rs de la tunglie, folosit de curl/mozilla) | ✅ proven |
| frame-cache batching | **Valence** (MIT): batch packets + 1 deflate/N sends | ✅ proven |
| palette_codec | **FerrumC** (MIT): indirection table | ✅ proven |
| limbo + multiversion | **PicoLimbo** (MIT): tabele versiuni + limbo politicos | ✅ proven |
| redstone motor | **MCHPRS** (MIT): batch redstone compute | ✅ proven |
| gate/limbo router | **Infrarust** (AGPL) = idees-only: routing pe domenii | ✅ idea-only |
| light_full | **Starlight** (LGPL) idei: înlocuiri pe dependențe de lumină, clean-room | ✅ idea-only |
| Anvil atomic | rs-58 kill -9 test propriu + Anvil spec | ✅ proven |
| ai/physics/hoppers batch | **Pufferfish/Paper** (idei publice: budgets, sleeping entities) + VanillaWiki cooldown 8 | ✅ idea-only |
| nbt_tape #30 | tehnica tape = **simdnbt** (MIT, nightly-only în CI-ul nostru → watch); walk-ul nostru stable + **fuzz determinist 20k (niciodată panic)** | ✅ stabilizat azi |
| probes place/dig | confirmare autoritară = **block_change server** (protocol dovedit); latency = pattern harneste standard | ✅ proven |
| **FIX azi #1**: lever toggle | raw write `heldItem:-1` era GHICIREA MEA → înlocuit cu **bot.activateBlock** = API-ul dovedit mineflayer (cum fac toți botii) | 🔧 reparat azi |
| **FIX azi #2**: redstone geometrie | torța de podea NU alimentează vecin same-level (vanilla wiki) → lever deasupra + activateBlock | 🔧 reparat azi (v3b) |
| JNI contract | același pattern la toate: pin, commit-on-OK, catch_unwind fail-open, witness ABI | ✅ proven în-repo (29 kerneluri) |
| fail-open | regula proiectului; identic cu abordarea Paper „revert on error" | ✅ proven |

**Concluzia auditului**: nicio piesă nu e „nebunie" — fiecare e fie cod adaptat din proiect
proven (MIT/Apache), fie idee citată din public, fie pattern dovedit în-repo de 29 kerneluri.
Cele 2 ghiciri mele (raw -1 click, geometria torței) au fost GĂSITE de probe și REPARATE AZI
în favoarea căilor dovedite (activateBlock, geometrie vanilla corectă).

## CE MAI EXISTĂ (coada finală, onest)

1. **Call-site-urile** AI/fizică/hoppers (JNI real acum — lipsește priza în tick) + light_full
2. Plugin bus (1.2–1.5×) + redstone adapter (motorul pe blocuri reale)
3. WASM host v2 (Soulshale — ultimul cod permisiv), minisign releases, multiversion wiring
4. Prag 4000 (spacing 100/hold 300), A/B `native_off` DUPĂ call-site-uri, endurance 24h
5. Watch: simdnbt (nightly lane), na_nbt (licență la maturizare), zune-inflate (benchmark)
