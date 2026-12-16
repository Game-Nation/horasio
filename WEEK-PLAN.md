# PLAN — server funcțional hibrid (moduri + plugin-uri), până la sfârșitul săptămânii

> **2026-12-16, actualizare:** ordinea de lucru e acum guvernată de `docs/NEXT.md`
> (GOAL LOCK + STRICT MODE + OWNER DECISIONS + coada Q1–Q7), extrasă din
> prompturile owner-ului. Acest fișier rămâne ca plan tehnic de referință.

_Scris 2026-12-16. Ţinta owner-ului: un server cu modurile și plugin-urile noastre,
în Rust, **funcțional** — nu stabil. Fiecare pas are verificarea lui și dovada
care se produce. Nimic nu e „gata" fără receipt._

## Ce s-a dovedit AZI (16 dec), local, fără runner

- **`bench/verify_fml_handshake.py`: 19/19 PASS.** 6 boti intră pe un server
  Forge cu 3 channel-mods, învață lista de moduri, confirmă registrele, rămân
  conectați, zero erori. 60 de boti join + pachete de gameplay decodate strict,
  zero frame-uri malformate. Refuzul vanilla și al versiunilor greșite rămâne corect.
- **`tools/ci/test_loadbot_framing.py`: 37/0.** Framing comprimat în faza de
  login (cazul `data_length=4` care a stricat 16 rulări hold) e acoperit de teste.
- **`bench/verify_jni_names.py`: PASS.** Cele 6 simboluri long_map declarate de
  Java (`create0`/…/`size0`) au acum exporturi Rust cu exact acele nume — înainte,
  fiecare apel long_map dădea `UnsatisfiedLinkError` și cădea pe Java silențios.
- **`bench/verify_loadbot_hold.py`: 8/8.** Padding keep-alive la 8 bytes, un
  singur reader pe socket, contor de tick-uri onest.
- **`bench/verify_languages.py`: JNI guards OK.** `admit0` și `ohi_packet_bound`
  au `catch_unwind` — un panic în Rust nu mai poate ajunge în JVM.
- **Suita completă `scripts/verify-all.sh`: 10 → 7 failuri.** Cele 7 rămase sunt
  pre-existente și nu blochează funcționalitatea (mixini dezactivați intenționat,
  5 × .pyc track-uite, 2 C-uri în proof/, 2 pagini site, chart editat de mână,
  self-test catalog).

## Calea critică rămasă (în ordinea executării)

### Pas 1 — CI: build Rust + jar (Marți)
Push branch-ul → `kernel-tests.yml` rulează `cargo test --all-targets` pe toate
kernelurile (inclusiv noile guard-uri și exporturi long_map) + `clippy` advisory.
`build.yml` (pe PR spre main) construiește jar-ul `oxihybrid-core` și verifică
conținutul. **Dovada:** logul CI cu `test result: ok` pe toate crate-urile.

### Pas 2 — CI: jar-ul se încarcă pe server real (Miercuri)
`mod-jar.yml` bootează Arclight 1.16.5 cu jar-ul nostru în `mods/` și cere
linia `OxiHybrid backend: nativ activ (ABI 1)` + `NativeSelfTest` verde
(sink create/stage/drain + decizia AFK). **Dovada:** receipt-ul mod-jar.

### Pas 3 — CI: hold real cu boti (Joi–Vineri)
`hold.yml` bootează fiecare server (forge, arclight-pack, oxihybrid) cu
`--fml`, bagă botii (calea reparată azi), ţine fereastra, scrie receipt în
`bench/hold/`. **Dovada:** `joined=N, still_connected=N` + `fml_mods_known ≥ 3`
+ registre confirmate. Aceasta e definiția „funcțional" pentru saptămâna asta:
jucătorii (boti) intră pe serverul cu moduri+plugin-uri și rămân în el, cu
kernelurile Rust încărcate.

### Pas 4 — (opțional, dacă timpul rămâne) VPS
`measure-vps.yml` din buton, `--serve=cu-rust` — serverul rulat pe VPS-ul
owner-ului cu modul Rust activ, la adresa din `server.local.txt` (NU publică).
**Dovada:** log-ul cu `kernel apelat` + jucători reali.

## Ce îmi lipsește (singurul blocant)

Push + commit pe branch-ul sesiunii: sandbox-ul local nu are JDK și nici
toolchain Rust, deci pașii 1–3 pot rula **doar** pe runner-ele GitHub ale
owner-ului. Fără push, tot ce e mai sus rămâne dovedit doar pe fake-server,
care e fidel Forge-ului măsurat, dar nu e serverul real.

## Riscuri oneste

- Serverul **real** Arclight poate diferi de fake în detalii pe care fake-ul nu
  le modelează (ordinea exactă a pachetelor Forge post-registre). Prima rulare
  hold reală e testul; dacă cade, trace-ul botului (frame id + bytes) e deja
  construit ca să numească frame-ul vinovat.
- Kernelurile `packet_zlib`/`net_stage` rămân pe căile lor măsurate; compresia
  nativă pe pachete reale rămâne oprită intenționat până la testul de
  round-trip cerut de propriul header al mixin-ului.
