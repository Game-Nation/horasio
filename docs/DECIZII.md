# DECIZII Luate ACUM, scrise, cu motive si numere (19:20)

## 1. GC: il extragem in Rust, NU incercam un GC scris in Rust
Decizia: **extragator de alocare**, nu inlocuitor de colector.

De ce, cu cifrele mele:
- Grameada pe care o vede JVM-ul vine din obiecte Java (ChunkSection, BlockPos,
  Vec3d, PacketBuffer, ArrayList de entitati). Un colector in Rust nu are voie
  sa miste acele obiecte: GC-ul JVM-ului le cunoaste adresele, while nu le
  poate parcurge singur graficul de referinte. Un "GC Rust" ar fi un al doilea
  colector pe aceleasi date, adica corupere sigura.
- Ce poate face Rust: sa nu mai existe obiectul respectiv. Asta masoara:
  `gc_arena` a facut **0 alocari in 200.000 de tick-uri simulate**, iar
  `light_pool` face **0,03 alocari per apel** cu acelasi byte[4096].
- Ce a facut deja politica de heap, masurata pe box (aceeasiconstructie, doi ani de
  diferente intr-o noapte): **timp GC la boot 20.870 ms → 5.619 ms (−73%)**,
  **pauza maxima 2266 ms → 1246 ms**, numar pauze 62 → 20, cu acelasi volum de
  grameada (17.721 → 16.277 MB). Deci timpul se platea pentru heap mic, nu
  pentru ca ar fi vreun defect in Java.

Planul concret, in ordinea efectului:
1. `Xms = Xmx` adaptiv pe `MemAvailable` (facut: 12G pe boxul de 48 GB).
2. Fiecare cale nativa primeste memorie o singura data, in Rust, si o recicleaza
   (`gc_arena` + `reset()` care pastreaza capacitatea).
3. Calea fierbinti din Java care aloca pe tick trec prin `.so`: lumina
   (`light_pool`, gata de carlig), contopirea obiectelor (`item_stack`, gata de
   carlig), pozitiile de entitate (`long_map`, `spatial_hash`), reteaua
   (`net_stage`), follow-up de tracker (`tracker_delta`).
4. Colectorul ramane **G1 pe Java 11**. ZGC pe Java 11 e experimental si la noi
   a masurat **6494 MB idle fata de 1803 MB** — pe 4 GB ar fi fost dezastru, pe
   48 GB e doar o risipa de RAM care ar putea duce chunk-uri in cache.
