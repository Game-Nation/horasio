# Stare: performanță și compatibilitate

## Rezultatul de azi

**Niciun câștig de performanță livrat și validat.** Reparațiile din această
rundă nu sunt o optimizare măsurată. Nu există încă baseline-ul zilnic cerut pe
main cu aceeași mașină, seed, 100+ boți, toate cele 14 pluginuri și aceleași
moduri, plus MSPT p50/p95/p99, TPS, CPU, RSS și GC. De aceea nu raportăm un
procent câștigat și nu facem un clasament MSPT/RAM inventat.

## 1. Vârful de 29,7 secunde

`bench/hold/mf-2026-12-14T11-58-32Z.txt`: Arclight, heap 2G, G1 Aikar,
10 jar-uri de mod și 14 jar-uri plugin copiate, 30/60/100 boți, 120 s pe
rungă; raportul indică vârf „running behind” 29.692 ms și 275 pauze GC total
6.616,901 ms. Acesta e întârziere acumulată raportată de server, **nu o durată
individuală de tick sau GC**. Recepția nu conține linia exactă a vârfului ori
GC-ul complet corelat în timp: cauza este necunoscută. Nu se poate spune nici
că este GC, nici că este startup. Nu scoatem evenimentul ca warm-up fără dovadă.

`mf-2026-12-14T12-32-25Z.txt`, aceeași configurație declarată, arată un vârf
de 7.711 ms, 305 pauze GC total 6.626,45 ms și 100 boți conectați la final.
Rulările sunt separate, cu variație mare: nu demonstrează o îmbunătățire.

`mf-2026-12-14T11-47-53Z.txt` are 1G, 613 pauze total 55.818,378 ms; comparat
cu ultimul 2G, **durata totală GC** este aproximativ 8,4 ori mai mică, nu numărul
pauzelor și nici un A/B repetat pe aceeași mașină. Asta nu dovedește 100 de
jucători fără lag sau o specificație minimă de host.

Pentru diagnostic se păstrează stdout complet, GC cu timestamp, timpii de boot,
startul încărcării, marcajele de join și profilul. Abia cu dovezi corelate se
alege experimentul. Workflow-ul hold permite acum brațe G1 Aikar/Shenandoah
selectate explicit și păstrează ambele rapoarte; este **nevalidat pe un JVM**.
Trebuie rulate și repetate la 2G și 3G pe același runner, în ordine alternată;
ZGC necesită verificarea suportului exact pe JVM și a compatibilității.

## 2. Soak 24h

Nu avem test continuu cu încărcare de 24h. Runnerul self-hosted poate, în
principiu, rula peste limita jobului hosted, dar numai după verificarea
izolării față de producție: utilizator/directoare/porturi separate, limite
CPU/RAM efective, oprire sigură și log. Nu pornim un test greu pe VPS până nu
sunt verificate aceste protecții. Segmentele separate nu dovedesc continuitatea
procesului sau comportamentul unei scurgeri pe 24h.

`soak-24h.yml` folosea runner hosted și nu asigura încărcarea cu boți; analizorul
confunda mesajul de întârziere cu durata tickului, citea RSS-ul shell-ului și
nu măsura jucătorii. Pornirea acelui colector este acum blocată intenționat;
selftesturile sunt date sintetice, nu o rulare Minecraft. `soak.sh` folosește
un singur bot și nici el nu dovedește cerința. Pentru test real mai trebuie
colector MSPT real, populație verificată continuu, log GC și RSS pentru JVM,
moduri/pluginuri funcționale, warm-up separat și minimum 23h continue măsurate.

## 3. Profil și compresie

Vezi [HOTSPOTS.md](HOTSPOTS.md). Profilul solicitat cu 100 boți + 14 pluginuri
+ 10 moduri lipsește. `NetworkCompressMixin` și `PacketDeflateMixin` sunt
excluse din config: efectul/compatibilitatea nu sunt demonstrate, deci se
păstrează compresia Java obișnuită. Probe de reflecție `no such class` nu
identifică singure cauza. Reintroducerea cere paritate, client real, kill switch
și câștig A/B. Contorul de coliziuni nu dovedește un câștig Rust.

## 4. Specificația minimă pentru 100 jucători

| Heap | 2 nuclee | 4 nuclee |
|---|---|---|
| 2G | Nemăsurat fără lag | Nemăsurat fără lag |
| 3G | Nemăsurat | Nemăsurat |
| 4G | Nemăsurat | Nemăsurat |

RSS nu este întregul RAM al hostului. În rularea 2G, RSS raportat este
2.707 MB, dar nu include toate procesele. Numărul de boți conectați, un CPU
mediu și extrapolările din recepție nu dovedesc nici capacitatea maximă, nici
un host minim. Pentru celule trebuie hosturi/limite reale, aceiași boți,
seed, moduri, pluginuri, perioadă de încălzire și repetări, plus MSPT real.

## 5. Contract

Putem accepta abateri explicite ale mecanicilor vanilla pe server pentru
performanță, dar păstrăm registrele, ID-urile, protocolul, lista/versiunile de
moduri și compatibilitatea cu salvările conform `COMPAT-CONTRACT.md`. Orice
schimbare de mecanică trebuie documentată și testată cu modurile și pluginurile
reale. Un client Forge 1.16.5 cu jar-urile originale trebuie să intre și să
joace 10 minute; acest test nu a fost demonstrat aici. Paritatea funcției Java
rămâne obligatorie pentru un kernel nou, împreună cu fallback și kill switch.
