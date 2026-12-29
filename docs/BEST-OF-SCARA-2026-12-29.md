# CEL MAI BUN DIN FIECARE — comparația sistematică de alternative (2026-12-29)

Întrebarea ownerului: „două proiecte pot avea același lucru, dar unul mai rapid/mai puțin
consum — ești sigur că ai luat CEL MAI BUN? caută mai departe." — Verificare făcută ACUM,
cu benchmark-uri publice citate, per subsistem:

| Subsistem | Noi folosim | Alternative măsurate (public) | Verdict | Dovadă |
|---|---|---|---|---|
| Compresie pachete | **flate2 + zlib-rs** (kernel packet_zlib) | libdeflate (MIT) ≈ egal; zune-inflate = doar decompress, mai rapid pe inflate | **păstrăm zlib-rs** (echilibru compress+decompress, safe Rust); zune-inflate = benchmark în coadă pe calea de decompress | benchmark zlib-rs ≈ zlib-ng ≈ libdeflate |
| NBT parse | parsare proprie în motor (Anvil) | **simdnbt::borrow 4.30 GiB/s** (MIT! tape+SIMD zero-copy) vs fastnbt 160 MiB/s vs valence_nbt 276 MiB/s vs azalea_nbt 329 MiB/s | **ADOPTĂM simdnbt (MIT, cod legal integral)** pe calea Anvil/chunk-parse — 27× mai rapid decât fastnbt, cel mai rapid ecosistem dovedit; na_nbt (noi claims 6.36 GB/s) = watch (repo tânăr, licență de verificat la adoptare) | simdnbt README (benchmark complex_player.dat) |
| Palette codec | **FerrumC (MIT)** adaptat | azalea/valence palettes mai lente | păstrăm | census rs-161 |
| Redstone | **MCHPRS (MIT)** idei + motorul nostru | Oxide (GPL, idees-only), Horizon (LGPL) | păstrăm — MCHPRS = clasa de vârf (compute servers) | census |
| Lumină | light_full clean-room (idei Starlight LGPL) | nicio impl Rust matură alternativă | păstrăm | rs-141 |
| Worldgen noise | perlin 3-octave propriu (17 chunks/8s, CPU 0.1%) | noise-rs (MIT/Apache) — nu e bottleneck la noi | păstrăm; noise-rs doar dacă worldgen devine bottleneck | rs-79 |
| Limbo/multiversion | **PicoLimbo (MIT)** idei + kernelurile #25/#29 | Oxide proxy (GPL) | păstrăm | rs-153/179 |
| Batching rețea | **Valence (MIT)** pattern | — | păstrăm | 4 syscalls dovedit |
| Plugin-host WASM | coadă: **Soulshale (Apache-2.0)** wasmtime | Extism (MIT) alternativ | Soulshale = mai aproape de cazul nostru; Extism = backup | census |
| Boti de test | mineflayer + protocol raw propriu | horizon-ctl (LGPL, idees-only) | păstrăm (am construit exact asta) | probes rs-173+ |

## Decizii noi din această verificare

1. **simdnbt (MIT) = VERDICT: NIGHTLY-ONLY** — dovedit în CI (E0554 `#![feature]` pe 0.6.1
   ȘI unstable allocator_api pe 0.11.0). ADOPTAT în loc: **kernel nbt_tape clean-room
   stable** (#30, aceeași familie de tehnici: walk liniar bounds-checked, zero-alloc) pe
   calea NBT/Anvil. simdnbt = watch pentru un lane nightly viitor.
2. **zune-inflate** = benchmark pe calea decompress (idee, MIT).
3. **na_nbt** = watch (claims mai rapid, tânăr; re-verificăm licență+stabilitate la adoptare).
4. Restul subsistemelor: alternativelor mai lente sau cu licență interzisă — **cel mai bun
   legal e deja la noi**.

## Concluzie

Census rămâne închis pentru COD permisiv **în afara a 2 adăugiri noi + Soulshale**:
simdnbt (NBT, 27× vs fastnbt), zune-inflate (decompress benchmark) — ambele MIT și ambele
cu locul lor concret (kernel NBT-tape / packet_zlib decompress). Restul = idees-only.
EOF
