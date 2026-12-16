# Indicatorul de stare

`heartbeat.json` este un instantaneu, nu o dovadă că agentul încă lucrează.
Pagina cere fișierul de pe branchul de lucru și ultimul commit de la API-ul
public GitHub la încărcare și la fiecare 10 minute; cronometrele se actualizează
în browser. Dacă GitHub este indisponibil, afișează copia site-ului și avertizează.
Nu există proces care publică automat un heartbeat la fiecare 10 minute și pagina
nu poate observa apelurile Arena: înregistrarea datelor și publicarea fișierului
pe branch sunt deocamdată manuale. Eticheta IDLE se referă exclusiv la ultima
activitate sau măsurare **înregistrată**, nu la toată activitatea agentului.

Când se întâmplă un eveniment real, actualizează fișierul, inclusiv `updated_at`
și timestamps UTC. Nu modifica `last_activity.at` la un simplu poll. Nu inventa
rezultate; folosește `null` pentru datele nemăsurate. `last_measurement.at` este
ora măsurării sau, cu `timestamp_kind`, ora cunoscută a sfârșitului jobului.
Fiecare eveniment shipped/reverted/blocked are oră, motiv și sursă verificabilă;
contorul afișează evenimentele înregistrate în ziua curentă UTC, nu o garanție
că registrul este complet.

`daily_curve` rămâne gol până există rezultate reale și comparabile pentru același
host, seed, sarcină și metodă. Un rând folosește `date`, `ours_mspt`,
`ours_ram_mb`, `reference_name`, `reference_mspt`, `reference_ram_mb` și trebuie
însoțit în date de sursele celor două rulări și identificatorul încărcării.
Nu extrapola RAM-ul hostului din RSS-ul JVM. Commitul este citit din GitHub
independent de heartbeat. Site-ul trebuie publicat pe Vercel pentru a fi vizibil;
modificările fișierului ajung în browser doar după publicarea lor pe branch.
