# Încercare Rust: gestionarea intrărilor șterse

Testul [49307232528](https://github.com/iZentric/horasio/actions/runs/49307232528)
compară versiunea de dinainte de `de679321` cu acel commit. Au fost executate
șase perechi de rulări alternative pe același runner GitHub, cu aceleași intrări;
valorile sunt mediane pentru programul Rust `churn_bench.rs`, nu pentru server.

| Scenariu | Înainte | Încercare | Capacitate finală înainte / încercare |
|---|---:|---:|---:|
| 200.000 ștergeri și adăugări | 4,696 ms | 9,404 ms | 131.072 / 1.024 sloturi |
| 2.000.000 actualizări | 7,538 ms | 8,450 ms | 2.048 / 1.024 sloturi |

A scăzut capacitatea alocată, dar timpul a crescut. Verificările automate de
paritate Rust din acel job au trecut. **Schimbarea de performanță a fost
retrasă**, nu este un câștig. Structura nu este conectată la o cale activă de
joc în codul serverului verificat; nu este o măsurare a Java, JNI, TPS sau MSPT.
Separat, rămâne o corecție pentru ștergerea cheilor rezervate: este o corecție
de siguranță, nu o optimizare de performanță.

Codul candidat și workflow-ul rămân accesibile în commitul `de679321`. Înainte
de un test pe server e necesar un hotspot real și o integrare care păstrează
comportamentul, apoi paritate și comparații repetate cu serverul și clienții.
