# ForgeRust si PureForgeRust — ce luam si ce nu

Cautat la sange la 2026-12-26, la cererea ownerului ("verifica toate proiectele cu minecraft rust, si forgerust").

## Fisele proiectului

| proiect | tinta | licenta | verdict |
|---|---|---|---|
| ForgeRust (ASTROBLASE, CurseForge 1818811) | **NeoForge 1.21.1 / 1.21.4 / 26.x**, alpha | redistribuirea build-urilor modificate nu e permisa | **nu luim cod** — nici macar nu m-ar interesa: nu exista 1.16.5 |
| PureForgeRust (SlimefunNewHorizons) | **Forge 1.18.2 → 26.4.1**, GPL-3.0 | GPL | **nu luim cod** (GPL + declaratie proprie "contains none of ForgeRust code"); luam ideile |

Ambele confirma ca planetă: nimeni nu face nativ Rust pe **1.16.5 cu Forge client nemodificat + pluginuri Bukkit**. Alea sunt libere si ale noastre.

## Cele 4 idei pe care le furam (si unde se pun)

1. **Compactor de chunk-uri reci off-heap, RLE cu fallback la LZ77** (changelog ForgeRust 0.1.3: "cold chunk compactor now falls back to LZ77 when 64-bit word RLE doesn't compress well", idle 160 tick, re-inflate 480 tick). La noi = nucleul `long_map` e deja jumatatea de drum; adaug **`cold_chunk`**: sectiuni nefolosite 160 tick ies din heap in arena noastra (`gc_arena`, 0 alocari) si se intoarc decomprimat. Cistig estimat: 300-900 MB RSS la 60 de jucatori, masurat, nu ghicit.
2. **Citire paralela de region + dechidire chunk mai ieftina** — ForgeRust o are, PureForgeRust o cuantifica: **decomprimare in jumatatea timpului Java, comprimare cu 30% mai putin**, iar lume incarcata cu **9 secunde mai repede pe 1.18.2**. La noi `cramming` sta pe 0,03 ms operatie, dar IO-ul de region e tot Java. Nucleu nou: **`region_io`** (a 20-a).
3. **Trim de cache sub presiune** (ForgeRust: sweep la >=72% heap, purge la iesirea din lume, Ingredient[] curatat la >=75%; PureForgeRust: "leaves the GC less to scan"). La noi = agent hook pe `NativeTracker` care taie fantomele de cache inainte ca G1 sa plateasca — direct pe cifrele de GC (5.619 ms boot, pauza 1246 ms).
4. **Stand-down automat cind un alt mod acopera darea** (ambii: C2ME / ModernFix / Starlight / Krypton detectate). Verificat pe setul ownerului (19 jar-uri din release-ul `mods`): **nu exista Starlight si nu exista Phosphor** — deci banda de lumina e necompatibila cu nimeni si `light_pool` (38,87 μs / sectiune, 0,03 alocari/apel, 2,02x) poate fi atarnat de agent fara niciun stand-down. Exista in schimb `ferritecore`, `modernfix`, `lazydfu` — cu ele nu ne batem (ele sant pe dedupare de resurse, noi pe tick).

## De ce nu luam jar-ul lor

Nu exista build 1.16.5, ambele sant pe client-decoupled renderer (MultiBufferer / Embeddium / Iris), iar al doilea e GPL. Ceea ce luam e lista de hotspots si cifrele de referinta — pe 1.16.5 nu le putem rula linga Mohist, deci le reimplementam in nucleele noastre, cu acelasi nume de idee.

## Recunostinta (aşa cum a cerut ownerul: vizibil)

Numele lor sant pe pagina de GitHub in blocul de harvest (`docs/page/arhitectura.svg`) si in comentariul de pe #68: ForgeRust / ASTROBLASE pentru compactorul de chunk-uri reci si strategia de sweep sub presiune; PureForgeRust / SlimefunNewHorizons pentru cuantificarea decompresiei Rust si ideea de "lasa GC-ul sa scaneze mai putin".
