# LISTA HIBRIZIlor cu MODURI + PLUGINURI, si PECELE ALES: unul singur (19:20)

Regula de selectie, a ta: ramane doar cel care scoate performanta maxima **cu
modurile tale de gameplay si cu pluginurile Bukkit in acelasi timp**, cu Rust
in interior. Orice altceafe in lupta care sta in drum iese imediat.

| hibrid | moduri Forge 1.16.5 | pluginuri Bukkit | soarta | de ce |
|---|---|---|---|---|
| **Mohist** | da | da | **ALES** | singurul pe care l-am facut 100/100 functional cu 20 moduri + 14 pluginuri, boot 78 s, accepta `-javaagent` + 15-19 `.so` in acelasi jar, si hook-urile noastre (tick, entitati, retea, contopire) se pot monta pe el fara sa spargem jarurile |
| Tenet | da | partial | iese | al doilea candidat in build, dar Mohist a iesit castigator la aceeasi masura |
| CatServer | da (1.12) | da | iese | 1.16.5 nu e acoperit ca linie principala; am incercat, l-a batut Mohist |
| Arclight | da | da | iese | merge, dar a stat sub Mohist la tick si la mentinerea modurilor tale |
| Magma | da | da (limitat) | iese | incarcare pluginuri mai slaba pe 1.16.5; am fi pierdut din lineup |
| Mists / Mist | da | partial | iese | nu aducea castigas masurat fata de Mohist |
| Federion / Molang | da | da | iese | urmate ca studiu, nu ca tinta: intretinere si hook mai proaste |
| TLauncher/Total | da | da | iese | nu l-am vazut sa bată castigatorul |
| Purpur / Paper / Fabric | nu | da / nu | iese | "fara moduri" = nu e candi dat, orice variantă only-plugins cade |

**Un singur hibrid ramane in intrecere: Mohist 1.16.5 + Rust v7.** Performanta
viitoare nu vine din a cauta alt hibrid, ci din a muta in Rust exact codul pe
care masuratorile il arata cald pe Mohist: lumina, contopirea obiectelor,
follow-up-ul de entitati, reteaua si gunoiul de pe tick.

Cifrele de referinta pe alegera asta (acelas ruler, 3 rulari):
- functional 100/100 pe 6 rulari, 20 moduri + 14 pluginuri, boot 78 s;
- `cramming` 14 ms → 0,03 ms; `entity_cull` SSE2 3,81x; `net_stage` −47% timp / −72% memorie;
- `item_stack` 44,0x fata de cautarea liniara pe 10.000 de obiecte;
- `light_pool` 56,5 μs pe sectiune si 0,03 alocari per apel;
- GC la boot: 20.870 ms → 5.619 ms, pauza maxima 2266 ms → 1246 ms;
- RAM 5.044 MB, 48 GB pe box, 12 nuclee, lag total 0.
