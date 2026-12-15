# Plan VPS: izolare obligatorie, momentan blocat

**Stare: utilizare autorizată de proprietar / izolarea NEVERIFICATĂ.**
Proprietarul a autorizat utilizarea autonomă a VPS-ului și a resurselor GitHub,
inclusiv rulări lungi dacă sunt posibile. Nu a fost executat niciun test VPS și
nu se cunoaște dacă runnerul existent este izolat de serverul live. Această
permisiune nu demonstrează izolare, nu autorizează implicit modificări ale lumii
live sau firewall/SSH și nu înlocuiește validarea de mai jos. Interogarea listei
runnerelor a returnat HTTP 403; disponibilitatea lor rămâne necunoscută.

## Oprire implicită

Joburile self-hosted din `live.yml`, `measure-vps.yml`, `open.yml` și
`rust-server.yml` au `if: ${{ false }}`. `soak.yml` este limitat la runnerul
GitHub-hosted `ubuntu-latest`; o cerere pentru alt runner nu îl pornește.
Aceasta este o barieră la nivel de workflow, nu o oprire a proceselor deja
pornite și nici o modificare a configurației GitHub sau a VPS-ului. Se aplică
numai după publicarea acestei revizii și numai workflowurilor care o folosesc;
alte ramuri/workflowuri pot avea în continuare configurații mai vechi.
Nu scoateți bariera fără aprobarea proprietarului și verificările de mai jos.

## Înainte de orice rulare

1. Stabiliți și înregistrați testul, intervalul și limitele de resurse adecvate;
   proprietarul a autorizat lucrul autonom pe VPS, dar protecția sarcinii live
   rămâne obligatorie. Fără acces la lumea, fișierele sau procesul live. Nu
   trimiteți în repo adrese, tokenuri, chei, configurații sensibile sau date de
   jucători.
2. Administratorul creează **utilizator Linux dedicat** și un runner separat,
   etichetat exclusiv pentru teste; fără acces la directoarele/contul live.
   Verificați efectiv permisiunile, identitatea și că niciun job de pe PR-uri
   neîncredere nu poate accesa runnerul sau secretele sale.
3. Folosiți directoare dedicate pentru server, copii ale datelor de test și
   artefacte, în afara lumii live, fără linkuri către ea; testați izolarea cu
   verificări non-distructive. Nu copiați date live fără permisiune.
4. CPU și RAM se limitează prin cgroups/systemd, incluzând procesele copil;
   validați valorile cu administratorul și confirmați că protejează sarcina
   live. Porturi dedicate și neexpuse public; verificați conflictele fără a
   publica adresa. Orice schimbare firewall/SSH sau expunere cere acord explicit.
5. Pregătiți oprirea pe unitatea/cgroup-ul dedicat, verificând identitatea înainte
   de semnal; anularea jobului nu garantează oprirea proceselor copil. Nu folosiți
   `killall`, ștergeri largi sau oprirea serviciilor live. Testați oprirea pe un
   proces de test, nu pe producție.
6. Înregistrați în `docs/VPS-LOG.md` acordul fără date sensibile, verificările,
   limitele, ora și rezultatul; numai apoi modificați bariera într-o revizie
   revizuită, cu control pentru PR-uri neîncredere și fără permisiuni de scriere.

## Dovada de 24 de ore

O singură rulare continuă, izolată și aprobată, cu telemetrie și timestampuri pe
întreg intervalul, cu încărcarea și verificările cerute. Patru segmente găzduite
nu dovedesc 24 de ore continue. Nu există încă o astfel de dovadă.
