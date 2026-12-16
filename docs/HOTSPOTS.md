# Profil: ce știm și ce lipsește

**Profilul cerut (100 boți + 14 pluginuri + 10 moduri): nemăsurat.** Nu există
JFR/spark pentru acea combinație în repo; boții mineflayer nu sunt un client
Forge complet cu modurile originale. Nu prezentăm o listă veche ca profil nou.

Cel mai apropiat profil salvat ca raport este
[`bench/profile/catserver/RAPORT.txt`](../bench/profile/catserver/RAPORT.txt):
CatServer, 60 boți, 90 s, heap 4G, 10 moduri, Starlight. Raportul nu dovedește
că cele 14 pluginuri erau încărcate; JFR-ul original nu este în repo. Sunt
procente de **self CPU samples**, nu procent demonstrat din timpul unui tick:

| Loc | Metodă | Self CPU |
|---:|---|---:|
| 1 | NoiseChunkGenerator.func_230352_b_ | 3,54% |
| 2 | HashMap.getNode | 3,15% |
| 3 | Math.min | 2,61% |
| 4 | VoxelShapeSpliterator.func_234878 | 1,95% |
| 5 | AbstractBlockState.func_204520 | 1,86% |
| 6 | LazyArea.func_202678_a | 1,68% |
| 7 | AbstractBlockState.func_204519 | 1,55% |
| 8 | ServerTickList.func_205365_a | 1,37% |
| 9 | ServerChunkProvider.lambda$tickChunks | 1,15% |
| 10 | Long2IntLinkedOpenHashMap.get | 1,11% |

Nu alegem un kernel Rust din aceste procente vechi. Profilul cerut trebuie
înregistrat pe încărcarea standard, cu versiunile, lista pluginurilor și
modurilor, numărul boților confirmați, perioada și fișierul JFR/spark păstrate.
Abia apoi se alege un hotspot pur și batch-uibil, se testează paritatea și se
măsoară A/B, cu costul JNI inclus.
