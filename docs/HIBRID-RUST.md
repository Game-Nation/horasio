# Hibridul în Rust: ce cerem de fapt și ce ne lasă protocolul să facem

Scris 2026-12-27 01:10Z, după ce ownerul a clarificat: **nu vrem doar nuclee Rust
împrăștiate într-un jar Java, vrem hibridul însuși în Rust — `server.jar` cât se
poate de întreg în Rust, cu Java doar unde nu se poate altfel.**

## Cele trei arhitecturi posibile, cu dovezi

**A. Java ține totul, Rust face bucățile fierbinți (ce avem azi).**
22 nuclee, 19 `.so`, 13 montate, jar `fin-final-15` (22.534.764 B). Castiga
masurata: -28,9 % tick pe forge-plain (semnat, CI -4,58..-0,59), -50 % tick p50 la
100 de boti (run 50489938059, celalalt agent), 0 ms GC/ora si 0 „Can't keep up”
pe 17–24 h pe box. Risca: zero — nu atingem protocolul. plafonul: cit timp Java
rama ownerul, rama si costul lui Java pe calea rece.

**B. Rust poarta de intrare + server, Java doar pentru moduri (OxiMC).**
Exista in repo: `rust-server/` — **OxiMC, 33 KB de cod, zero dependinte**
(`proto.rs`, `session.rs`, `chunk.rs`, `main.rs`), cu handshake, status + ping,
login offline-UUID (MD5 verificat cu vectori rfc1321), join game, player info,
sync position, update view position, chunk-uri generate cu heightmap si biome,
update light, update health, keep-alive. **Niciodata nu a intrat un client in el**
— workflowul vechi (`rust-server.yml`) ruleaza pe runner propriu cu log necitibil.
Proba care decide tot: `.github/workflows/rust-hybrid.yml` (tag `rh-*`) porneste
OxiMC pe un runner gazduit si baga un client real (mineflayer 1.16.5) in el;
`PROBA JOIN` = serverul în Rust e tintă reală, `PROBA ERROR/END` = nume exact de
packet/handshake de reparat.

**C. Rust totul, fără Java.** Imposibil astazi, si nu din cauze tehnice mici:
cele 19 moduri ale ownerului sunt **bytecode Java** care rulează în FML, iar cele
14 pluginuri Bukkit cer API Java (Spigot). Regula ownerului — „mod doar dacă e
ceva ce nu poți schimba” — se aplică exact aici: **modurile și pluginurile rămân
în JVM pentru că nu pot fi altfel**, tot restul se mută.

## Ținta, în ordinea care produce bani

1. **Probeaza B azi** (`rh-*`), cu receipt pe #68. Fără acest pas, „server.jar în
   Rust” rămâne o dorință fără date.
2. **Dacă B trece de login:** Rust termină TCP + login + compresie + tracking +
   chunk send (toate 67 de intrări JNI devin rutine Rust pure, fără JNI) și
   împinge doar evenimentele atinse de moduri în worker Java printr-un canal
   local. Asta e „hibridul în Rust” real: JVM-ul nu mai e pe calea fierbinte.
3. **Dacă B pică:** reparăm ID-urile de packet pe care le arată receipt-ul
   (protocol 754, 1.16.5) — e muncă de o seară, nu de o lună, pentru că OxiMC
   deja are VarInt, frame, status și chunk.
4. **Niciodată nu cerem clientului să instaleze ceva** (`ServerSideOnly`,
   tag `client-compat-1`), și niciun plugin nu se atinge.

## Ce nu promitem

Nu promitem „3× jucători” până nu avem B sau un A/B pe același build la
60/100/150 de boti; cifrele de azi susțin 1,4× (datele mele, forge) și 2× (un
singur run, celălalt agent). OxiMC nu are încă world persistence (anvil/regiuni),
nu are entități, redstone, sau registry sync pentru moduri — toate astea sunt
muncă reală, și de aceea B este „ușa din față”, nu înlocuitor de Mohist.
