# OxiHybrid: ce am făcut și ce mai lipsește

## Ce vrei să obții

Un server Minecraft 1.16.5 care rulează împreună moduri Forge și pluginuri,
ține cât mai mulți jucători și consumă cât mai puține resurse. Oamenii trebuie
să poată intra cu un client Forge obișnuit și modurile originale. Ținta este să
batem celelalte hibride și, în teste comparabile, să ne apropiem de Paper și
Fabric sau să le depășim. **Nu am demonstrat încă acest rezultat.**

## Ce există deja

- Am construit un mod server OxiHybrid care poate încărca biblioteci Rust; nu
  este încă un server complet rescris în Rust.
- Există cod și teste pentru mai multe funcții Rust, plus comparații izolate cu
  Java. Faptul că un test izolat câștigă nu înseamnă că serverul câștigă.
- Am pregătit teste cu mineflayer, boți care vorbesc protocolul jocului, pe
  hibride precum Arclight și CatServer. **Boții nu sunt un client Forge real** și
  nu înlocuiesc verificarea cu modurile originale și un om care joacă.
- Proiectul are o listă CUANTIC, jar-uri pentru 14 pluginuri și scripturi de
  pregătire, măsurare, raportare și profilare. A pune un jar într-un director nu
  dovedește singur că pluginul sau modul funcționează complet.
- Am corectat un profil de setări care scria comentarii în loc de setări și am
  evitat setări pentru versiuni mai noi decât serverul. Efectul de performanță
  separat al fiecărei setări nu este demonstrat.
- Am făcut [site-ul de stare](https://oxihybrid-status.vercel.app/) și o
  casetă pe înțelesul tuturor. Site-ul citește la 10 minute datele publicate,
  dar scrierea jurnalului nu este încă automată și nu vede toate activitățile.

## Ținta corectă: joc stabil, timp de o zi

Timpul de pornire nu este măsura succesului. Trebuie urmărite întârzierile
jocului, pe parcursul a **24 de ore neîntrerupte**, în condiții comparabile,
cu activitate și populația cerută. Nu putem promite lipsa absolută de lag:
serverul, rețeaua și calculatoarele jucătorilor pot introduce întârzieri diferite.

Am corectat analizorul testului de anduranță: nu mai acceptă 23 de ore drept o
zi, date rare drept măsurare a fiecărui tick, goluri în date, restarturi,
scăderea populației observate sau tick-uri peste bugetul strict de 50 ms.
De asemenea, afișează p50/p95/p99, maxim, tick-uri peste buget, rata tick-urilor
și RAM. Testele sunt **simulate**. Verificarea aceasta nu este o optimizare.

**Nu am făcut încă testul de 24h.** Colectorul real și verificarea izolării pe
VPS nu sunt gata; rularea rămâne blocată înainte de pornirea oricărui server.
Datele din capturi arată populația la momentele de măsurare, nu dovedesc singure
că fiecare jucător a rămas conectat permanent. Mai trebuie profil sub sarcină,
optimizare demonstrată cu aceleași condiții și un client Forge real.

## Progres la testarea sub încărcare

O problemă a boților a fost identificată: o versiune a datelor de protocol
transmite viteza într-un format pe care versiunea Mineflayer folosită nu îl
citea corect. Boții trimiteau coordonate invalide și erau scoși din joc. Am
adăugat un adaptor care păstrează valorile primite, fără să modifice serverul.

În [testul cu 30 de boți](https://github.com/iZentric/horasio/actions/runs/49319603693),
toți au intrat și fiecare proces a raportat că i-a ținut 150 de secunde. Un
profil de 60 de secunde a avut 30/30 confirmați în eșantioanele de stare.
Serverul a raportat totuși o întârziere acumulată de 19,767 secunde în jurnal;
acest număr nu este durata unui tick. Nu există MSPT/TPS de încredere aici.

În [testul următor cu 100 solicitați](https://github.com/iZentric/horasio/actions/runs/49320928511),
92 au intrat și niciunul nu a rămas la final. Au existat expirări de conexiune;
cauza exactă poate implica serverul sau generatorul de sarcină. Profilul de
100 nu a fost pornit, deoarece populația completă nu a fost confirmată. Sunt
rulări diferite, nu un A/B de performanță. Boții nu sunt clienți Forge reali,
iar cele 10 moduri din acest test sunt doar o parte din pachetul complet.

Un [test suplimentar](https://github.com/iZentric/horasio/actions/runs/49324798833)
a surprins mesajul complet pentru una dintre deconectări: serverul a citit un
pachet de confirmare a teleportării cu 24 de octeți în plus. Alte conexiuni au
expirat. Nu știm încă de ce apare eroarea sau dacă explică și expirările; nu
putem folosi acest test ca dovadă a capacității serverului. Profilul la 100
nu a pornit, fiindcă nu au fost confirmați toți boții.

Într-un [control de diagnostic separat](https://github.com/iZentric/horasio/actions/runs/49332424840),
am dezactivat temporar compresia pentru a cerceta eroarea, nu ca optimizare de
livrat. Toți cei 100 de boți au intrat, dar apoi au pierdut conexiunea; profilul
JFR nu are acoperire completă (minimum 1/100 în eșantioane). Testul are un
trafic diferit și **nu dovedește** că dezactivarea compresiei este mai rapidă
sau sigură pentru jucători. Cauza expirărilor rămâne de stabilit. Setarea
normală de test a fost restaurată.

### Prima măsurare a duratelor individuale sub sarcină

Am construit un instrument de diagnostic, folosit numai pe serverul temporar,
care măsoară durata metodei de tick a serverului. În [rularea cu 30 de boți
în mișcare](https://github.com/iZentric/horasio/actions/runs/49338595880),
toți cei 30 au fost confirmați în rapoartele periodice și au rămas conectați.
Într-un interval de 148,06 secunde au fost măsurate 2.798 de apeluri complete:

- durata metodei: mediană **10,178 ms**, p95 **37,948 ms**, p99 **70,892 ms**;
- cel mai lung apel: **989,537 ms**; rata medie: **18,898 apeluri pe secundă**.

Sunt timpii metodei instrumentate, nu neapărat întregul timp al buclei de
server; verificările populației sunt instantanee periodice. Instrumentarea poate
influența rezultatul. Rularea este un punct de plecare, nu un A/B și nu dovedește
un câștig, compatibilitatea cu un client Forge real ori funcționarea 24 de ore.
Rata de 18,898 este calculată din numărul de apeluri și timpul intervalului,
nu este o citire TPS independentă a serverului.

### Încercare de reducere a pauzelor GC

Am comparat experimental G1 cu ținta de pauză 200 ms și 50 ms, pe același
runner, folosind copii verificate ale unei lumi temporare și 30 de boți. Una
dintre cele două rulări de control nu a pornit; prin urmare comparația este
**neconcludentă** și nu am schimbat setarea serverului. În cele trei rulări care
au pornit, p95 al metodei de tick a fost 49,98 ms pentru controlul disponibil
și 53,38 / 55,07 ms pentru candidat. Aceste valori singure nu stabilesc un câștig.
[Detalii și limite](https://github.com/iZentric/horasio/actions/runs/49342022871).

În [comparația suplimentară](https://github.com/iZentric/horasio/actions/runs/49346636563),
Shenandoah a avut pauze GC totale mai scurte pe durata întregii rulări, dar
timpul metodei de tick a fost mai mare în ambele repetiții: p95 **44,73 / 49,75 ms**,
față de **28,68 / 23,02 ms** cu G1. Acestea sunt teste scurte cu 30 de boți,
nu dovezi pentru o zi întreagă. Nu am schimbat setările serverului activ și nu
recomand Shenandoah pe baza acestui rezultat. Niciuna dintre încercări nu
demonstrează o îmbunătățire Rust ori o zi de funcționare fără lag.

La [diagnosticul de 100 de boți](https://github.com/iZentric/horasio/actions/runs/49353209372),
serverul temporar a folosit circa 1,9 din cele două nuclee rezervate în mai multe
intervale de conectare, iar procesele boților au folosit împreună circa 1,3–1,7
din cele două nuclee rezervate lor. Unii boți au avut întârzieri ale buclei de
evenimente în timpul intrării. Au intrat 63, iar la final au rămas 3. Aceste
observații nu identifică singure cauza deconectărilor și nu stabilesc limita
serverului sau performanța pentru 100 de jucători.

Într-un [test cu conectare mai lentă](https://github.com/iZentric/horasio/actions/runs/49355178359),
au intrat 91 de boți în total, dar numai 19 au rămas la final. În apropierea
momentului deconectărilor, procesele boților foloseau aproximativ cele două
nuclee rezervate lor; aceasta este o indicație că și generatorul de sarcină poate
fi limitat, nu o dovadă că serverul sau protocolul nu au probleme. Nu a fost
obținut un profil valid cu 100 de boți.

Am încercat și [serverul și boții pe aceleași patru nuclee](https://github.com/iZentric/horasio/actions/runs/49357339521),
cu conectare lentă: au intrat 92 de boți în total, dar au rămas 5 și nu s-a
obținut un profil cu toți cei 100 conectați. La 165 de secunde erau 86 conectați,
apoi au urmat deconectări și erori de timeout/de protocol. Acesta nu este un
experiment A/B controlat cu testele anterioare și nu identifică o cauză sau o
limită de capacitate. Raportul original spune greșit „separate” pentru nuclee;
configurația efectivă a fost 0–3 pentru ambele procese, iar eticheta a fost
corectată pentru rapoartele viitoare.

### Candidat cu îmbunătățire măsurată, încă experimental

Am testat portul neoficial [Lithium Forge 0.6.6](https://github.com/AeiouEnigma/lithium-forge/releases/tag/mc1.16.5-0.6.6-forge),
licențiat LGPL-3.0-only. Într-o [comparație A/B/B/A](https://github.com/iZentric/horasio/actions/runs/49370292479)
pe același runner, cu aceeași copie verificată a lumii, 30 de boți sintetici
în mișcare, 10 moduri de bază și 14 pluginuri, toate cele patru rulări au
menținut cei 30 de boți în intervalul eșantionat (~117–119 secunde).

| Măsură: durata metodei de tick | Fără candidat, A1 / A4 | Cu candidat, B2 / B3 |
|---|---:|---:|
| p50 | 19,538 / 18,248 ms | 13,903 / 12,991 ms |
| p95 | 36,124 / 34,564 ms | 27,347 / 26,401 ms |
| p99 | 49,026 / 46,056 ms | 36,316 / 36,143 ms |
| maxim | 101,635 / 94,205 ms | 88,941 / 123,233 ms |

Media celor două valori p95 a fost **35,344 ms fără candidat** și **26,874 ms
cu el**, aproximativ **24% mai mică** în acest test. Aceasta este durata unei
metode instrumentate, nu timpul întregului tick și nici o promisiune de 24%
pentru serverele reale. Maximul a fost mai prost într-una dintre rulările B;
două repetiții pe un singur runner nu stabilesc fiabilitatea pe termen lung.

Important: versiunea de test originală, cu setările implicite, a produs un
crash la tick-ul unei entități pe Arclight în patru încercări B; cele două
controale A au funcționat. Un [raport de crash](../bench/profile/lithium-debug-49366758731.txt)
indică metode modificate atât de Lithium, cât și de Arclight, dar nu dovedește
singur cauza. În comparația de mai sus am dezactivat doar
`mixin.collections.entity_filtering`; astfel crash-ul observat nu s-a repetat
în cele două rulări B, ceea ce **nu demonstrează compatibilitatea generală**.
Portul este un pre-release, iar autorul avertizează despre posibile probleme de
stabilitate și lumi. Nu a fost instalat pe serverul activ și nu îl recomandăm
pentru producție fără backup, verificări de compatibilitate și test de durată.
Nu este o optimizare Rust și nu dovedește compatibilitatea cu clientul Forge
real, pachetul complet sau 100 de jucători.

### Integrare Rust reală pentru pachete

Am construit un mod experimental care înlocuiește compresia întregului cadru
de rețea cu `zlib-rs` apelat prin JNI, nu doar un microbenchmark Rust. În
[comparația A/B/B/A](https://github.com/iZentric/horasio/actions/runs/49389076631),
Rust a comprimat 43.550 / 41.462 de cadre în cele două rulări, cu toți cei
30 de boți conectați la final. Timpul mediu eșantionat al metodei de codare a
fost 11,160 / 14,093 µs fără Rust și 2,531 / 2,169 µs cu Rust; această
măsurare include pachete mici, conectarea și timpul de așteptare, nu doar CPU.

**Acest lucru nu demonstrează un câștig în joc**: p95 al metodei de tick a
fost 29,586 / 31,257 ms fără Rust și 31,795 / 32,050 ms cu Rust. Sunt doar
două repetiții scurte, pe un runner comun, iar traficul de rețea nu a fost
comparat; Rust folosește alt nivel de compresie. Codul rămâne experimental și
nu este instalat pe serverul activ. [Detalii și limite](../experiments/rustnet/README.md).

**Avem un rezultat promițător într-un test scurt, dar nu avem încă o
optimizare validată pentru producție sau un test de 24 de ore reușit.**

## Comparație nouă: fără modul nostru / cu modul nostru

[GitHub Actions 49301751427](https://github.com/iZentric/horasio/actions/runs/49301751427),
[raport](../bench/hold/mf-2026-12-14T14-02-19Z.txt): același runner,
Arclight, aceleași 10 jar-uri de mod, 14 jar-uri de plugin, setări fast,
heap maxim 2G, 100 de boți solicitați timp de 120 secunde. Am rulat întâi fără
modul nostru și apoi cu modul OxiHybrid, care poate încărca Rust.

| | Fără modul nostru | Cu modul nostru |
|---|---:|---:|
| Boți intrați | 82 | 0 |
| Boți conectați la final | 0 | 0 |
| Cea mai mare întârziere acumulată din jurnal | 23,9 s | 21,6 s |
| Memoria procesului raportată | 2719 MB | 2659 MB |

Rezultatul este **neconcludent pentru performanță**: nu a fost aceeași
încărcare efectivă cu boți conectați, nu avem MSPT real și nu a fost repetat;
lumea și mișcările boților nu sunt fixate prin seed. Niciuna dintre variante
nu a ținut populația cerută. Nu putem atribui diferențele Rust-ului și nici
pretinde că nu există lag. Modul cu Rust adaugă și cod Java, deci nu este o
comparație izolată exclusiv a codului Rust. Biblioteca nativă s-a încărcat și
un autotest sintetic a rulat, dar asta nu dovedește că un kernel Rust a
optimizat jocul sub sarcină. Cauza deconectărilor nu este stabilită.

## Verificarea anterioară, nu un record

[GitHub Actions 49299019653](https://github.com/iZentric/horasio/actions/runs/49299019653),
[raportul complet](../bench/hold/mf-2026-12-14T13-43-12Z.txt): Arclight,
10 jar-uri de mod, 14 jar-uri de plugin, heap maxim 2G, 100 de boți solicitați
pentru 120 secunde. Raportul spune că patru grupuri au rămas conectate și că
100 erau conectați la final, dar spune și că doar **73 au intrat**: există o
contradicție în măsurare, deci numărul nu este o dovadă validă de capacitate.

Serverul a raportat o întârziere acumulată de **16,53 secunde**; nu este
aceeași măsură cu durata unui singur tick sau cu o pauză GC. Au fost raportate
198 de pauze GC, total 4,62 secunde, și aproximativ 2682 MB RSS pentru proces.
Acest test nu arată nici că am redus lagul, nici că cele 14 pluginuri au
funcționat complet. În acest rând nu a fost testat modul nostru Rust. Viteza
jocului MSPT p50/p95/p99 și TPS nu au fost măsurate corespunzător.

Un test mai vechi cu heap 1G a raportat 55,8 secunde de pauze GC cumulate, iar
un altul cu 2G a raportat 6,6 secunde. E un indiciu că memoria merită testată,
nu o dovadă de câștig pe server: rulările nu sunt un A/B repetat cu condiții
perfect identice și au existat în continuare întârzieri mari.

## Ce am reparat acum

În codul local al boților, un bot care nu ajunsese în joc sau care se deconecta
în timpul testului putea fi numărat ca fiind conectat. Am schimbat numărătoarea
să ceară intrarea efectivă și să țină cont de deconectări; trei teste simulate
acoperă intrarea, deconectarea și intrarea întârziată după expirare. A fost folosită în comparația nouă, dar deconectările necesită investigație; nu este un câștig de performanță.

Tot în modificările locale: compresia nedovedită este scoasă din configurarea
modului; comparatorul de colectoare GC și filtrul pentru testul de 24h au fost
pregătite, dar încă nu au fost validate printr-un test complet pe server.

## Ce mai trebuie până la performanță reală

1. Un test de referință repetabil: același host, aceeași lume și încărcare,
   100+ boți confirmați, toate modurile și pluginurile funcționale, MSPT, TPS,
   CPU, RAM și GC. Ultima rulare **nu îndeplinește** toate condițiile.
2. Un profil sub acea încărcare, care arată unde se pierde timpul. Profilul
   existent din `docs/HOTSPOTS.md` este mai vechi și cu altă încărcare.
3. O singură optimizare aleasă pe baza profilului; paritate, opțiune de oprire,
   Java ca rezervă și comparație repetată înainte/după pe aceeași mașină.
4. Un client Forge 1.16.5 real cu jar-urile originale intră și joacă 10 minute;
   se verifică modurile, pluginurile și salvările. Testul nu este demonstrat.
5. Test continuu de 24h doar după pregătirea unui mediu izolat și a unei
   măsurări corecte. Nu a fost încă realizat.

**Concluzie:** am construit instrumente și am găsit probleme reale, dar nu am
livrat încă o optimizare cu câștig demonstrat pe server. Nu promitem „fără lag”
sau „mai bun decât Fabric” înainte ca testele să dovedească asta.
