#!/usr/bin/env bash
# 24 DE ORE FĂRĂ RESTART.
# =======================
# Întrebarea nu e "cât de rapid bootează", e "cât de rapid e după 20 de ore".
# Un server care pornește în 140 s și are tick 10 ms la ora unu, dar 40 ms la ora
# douăzeci, nu e optimizat -- e amânat.
#
# Ce face:
#   1. pornește CatServer cu flag-urile câștigătoare (fără AlwaysPreTouch) și
#      -Xlog:gc ca fiecare pauză să fie scrisă
#   2. forceload pe 49 de chunk-uri, ca să fie load real fără jucători
#   3. la fiecare 10 minute: /forge tps + RSS + CPU + numărul de pauze GC
#   4. la sfârșit: o linie per eșantion, ca degradarea să se vadă în tabel
#
# Ce NU face: nu repornește serverul. Asta e tot testul.
#
# Oprirea: SOAK_HOURS=24. Pe runnerul self-hosted, un job de 24h are nevoie de
# timeout-minutes 1500 în workflow, altfel GitHub îl taie la 6 ore.
#
# DE CE ARE DOI BRAȚI — și asta e reparația care conta.
# ---------------------------------------------
# Prima versiune măsura un singur server: "tick 18 ms la ora 20". Cifra asta nu
# spune nimic, pentru că nu se compară cu nimic. Dacă vanilla face 19 ms la ora
# 20, atunci 18 e o îmbunătățire; dacă vanilla face 8, 18 e o regresie pe care
# un soak cu un singur braț ar fi raportat-o ca "funcționează".
#
# Regula proiectului e ca modul să fie mai ușor sau la fel de ușor ca vanilla
# fără el. Un soak nu poate verifica asta cu un braț. Așa că:
#   SOAK_ARM=mod      — cu modurile pe disc (implicit, comportamentul de dinainte)
#   SOAK_ARM=vanilla  — fără jarul nostru, cu același seed și același forceload
#
# Cele două rulări scriu în fișiere diferite și se compară cu
# tools/ci/soak_compare.py, care refuză să dea un verdict dacă eșantioanele nu
# acoperă aceleași ore. O comparație între ora 1 și ora 20 nu e o comparație.
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
STAMP="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
# ARM is resolved BEFORE the filenames that use it -- $ARM expands at
# assignment time, so defining it later would have named both runs SOAK-.txt.
ARM="${SOAK_ARM:-mod}"
case "$ARM" in
  mod|vanilla) ;;
  *) echo "SOAK_ARM trebuie să fie 'mod' sau 'vanilla', nu '$ARM'" >&2; exit 4 ;;
esac

# Per-arm filenames. A shared SOAK-LAST.txt meant the second run silently
# overwrote the first, which is how a one-armed "comparison" gets published.
OUT="$ROOT/bench/live/SOAK-$ARM.txt"
TSV="$ROOT/bench/live/SOAK-$ARM.tsv"
HOURS="${SOAK_HOURS:-24}"
# A smoke run cannot ask for 0.05 hours: bash arithmetic is integer-only, and
# `$(( 0.05*3600 ))` is a syntax error, not 180 seconds. SOAK_SECONDS exists so
# a short run can be expressed in the unit that actually works, and a fractional
# HOURS is rejected with a message instead of dying at the deadline arithmetic
# three hundred lines later.
SECS="${SOAK_SECONDS:-}"
if [ -z "$SECS" ]; then
  case "$HOURS" in
    *.*|*,*)
      echo "SOAK_HOURS=$HOURS nu e intreg; foloseste SOAK_SECONDS=180 pentru o rulare scurta" >&2
      exit 4 ;;
  esac
  SECS=$(( HOURS * 3600 ))
fi
case "$SECS" in
  ''|*[!0-9]*) echo "SOAK_SECONDS trebuie sa fie un numar de secunde, nu '$SECS'" >&2; exit 4 ;;
esac
SAMPLE="${SOAK_SAMPLE:-600}"   # secunde între eșantioane
HEAP="${HEAP:-4G}"
PORT=25670
RCON=25580

say(){ echo "$@" | tee -a "$OUT"; }
: > "$OUT"; : > "$TSV"
say "== soak: ${HOURS}h fara restart, cu optimizarile noastre"
say "   $STAMP  heap $HEAP  esantion la ${SAMPLE}s  port $PORT"
say "   flag-uri: G1, fara AlwaysPreTouch, -Xlog:gc"

# --- java
JAVA_BIN="${JAVA_BIN:-}"
[ -z "$JAVA_BIN" ] && JAVA_BIN="$(command -v java 2>/dev/null)"
if [ -z "$JAVA_BIN" ]; then
  for c in "$HOME/.oxi-tools/jdk/bin/java" "$HOME"/.oxi-tools/jdk*/bin/java /usr/lib/jvm/*/bin/java; do
    [ -x "$c" ] && { JAVA_BIN="$c"; break; }
  done
fi
if [ -z "$JAVA_BIN" ] || [ ! -x "$JAVA_BIN" ]; then
  say "ESEC: java lipseste. Cautat: PATH, ~/.oxi-tools/jdk*/bin, /usr/lib/jvm/*/bin"
  say "  PATH=$PATH"
  say "  HOME=$HOME"
  exit 3
fi
say "   java: $JAVA_BIN"

# --- jar
JAR="$ROOT/bench/lineup/srv-live/CatServer-1.16.5-1d8d6313-server.jar"
if [ ! -f "$JAR" ]; then
  # bench/lineup/srv-live/ is gitignored, so on a clean runner the jar is not
  # there and has to be fetched. The fetch used to be silent (`>/dev/null
  # 2>&1`) and its failure used to surface as "ESEC: lipseste CatServer", which
  # reads like a missing file rather than a failed download.
  say "   jarul nu e pe disc, il aduc (fetch_servers catserver-1d8d6313)..."
  FETCH_LOG="$ROOT/bench/live/fetch-servers.log"
  mkdir -p "$(dirname "$FETCH_LOG")"
  OUT_TO="$ROOT/srv/jars" timeout 420 bash "$ROOT/tools/ci/fetch_servers.sh" catserver-1d8d6313 \
    > "$FETCH_LOG" 2>&1
  FRC=$?
  f="$(find "$ROOT/srv/jars" -maxdepth 1 -iname 'catserver*.jar' 2>/dev/null|head -1)"
  if [ -n "$f" ]; then
    mkdir -p "$(dirname "$JAR")"; cp -f "$f" "$JAR"
    say "   adus: $(basename "$f") ($(du -h "$JAR"|cut -f1))"
  else
    say "ESEC: nu am putut aduce CatServer (fetch rc=$FRC)."
    say "  Ultimele linii din $FETCH_LOG:"
    tail -8 "$FETCH_LOG" 2>/dev/null | sed 's/^/    /'
    say "  Fara jar nu exista boot, deci nu exista soak. Nu raportez cifre."
    exit 2
  fi
fi
[ -f "$JAR" ] || { say "ESEC: lipseste CatServer"; exit 2; }

D="$ROOT/bench/live/soak-run"
rm -rf "$D"; mkdir -p "$D/mods" "$D/plugins"
cp "$JAR" "$D/server.jar"
# THE MODS COME FROM THE MODPACK DIRECTORY, NOT FROM srv-live.
# -----------------------------------------------------------
# This copied from bench/lineup/srv-live/mods, which is where the owner's own
# server lives on HIS disk. `bench/lineup/srv-live/` is gitignored, so on a
# runner it is empty and this block copied nothing -- while
# fetch_server_mods.py was busy filling bench/lineup/modpack/mods with the
# nine-to-fifteen jars it CAN fetch. The result was a soak that said
# "moduri: 1" (ours) and measured a server nobody runs, twice, before anyone
# looked at which directory was being read.
#
# modpack/mods is the populated one. srv-live is preferred when it exists
# because that is the owner's actual pack; the fallback is the fetched subset,
# and the arm prints which one it used so the receipt cannot be read as "his
# server" when it was not.
# MODS AND PLUGINS DO NOT LIVE IN THE SAME DIRECTORY, AND THEY NEVER DID.
# ---------------------------------------------------------------------
# mods/     -- srv-live/mods is the owner's own (gitignored); modpack/mods is
#              what fetch_server_mods.py can fetch from Modrinth (9-15 jars).
# plugins/  -- srv-live/plugins IS in git (14 jars, .gitignore has an explicit
#              exception), because plugins have no download step in this repo.
#
# A single PACK_DIR picked one directory for both, so choosing modpack (the
# populated one) silently dropped the 14 plugins that were sitting in git all
# along. Each of the two is now resolved on its own.
pick_dir() {
  local sub="$1" d
  for d in "$ROOT/bench/lineup/srv-live" "$ROOT/bench/lineup/modpack"; do
    if ls -1 "$d/$sub"/*.jar >/dev/null 2>&1; then echo "$d"; return 0; fi
  done
  echo ""
}
MODS_FROM=$(pick_dir mods)
PLUG_FROM=$(pick_dir plugins)
[ -n "$MODS_FROM" ] && cp "$MODS_FROM"/mods/*.jar "$D/mods/" 2>/dev/null
[ -n "$PLUG_FROM" ] && cp "$PLUG_FROM"/plugins/*.jar "$D/plugins/" 2>/dev/null
say "   pack: moduri din $(basename "${MODS_FROM:-NIMIC}"), pluginuri din $(basename "${PLUG_FROM:-NIMIC}") -- $(ls -1 "$D/mods"/*.jar 2>/dev/null|wc -l) moduri, $(ls -1 "$D/plugins"/*.jar 2>/dev/null|wc -l) pluginuri"

# The vanilla arm removes ONLY our jar. Everything else -- the other mods, the
# plugins, the world, the seed, the forceload -- stays identical, because the
# question is "does OUR code cost anything", not "is a bare server faster than
# a modded one". Removing the whole lineup would answer a different question
# and would flatter us by comparison.
# THE MOD ARM WITHOUT THE MOD IS NOT THE MOD ARM.
# -----------------------------------------------
# Run 48970674709 printed "bratul MOD: 0 moduri, inclusiv al nostru" and then
# booted a server with no mod in it. Whatever that run measured, it was not
# "with our code". Building the jar here is the only way the arm means what its
# name says, and a failure to build is a finding, not a reason to continue.
if [ "$ARM" = "mod" ]; then
  # LOUD, EVERY TIME, WHETHER WE REBUILT OR NOT.
  # -------------------------------------------
  # The old branch only spoke when the jar was MISSING ("il construiesc"), and
  # that sentence read like housekeeping. It was not: the rebuild produced a
  # different artifact from the one the workflow had hashed, and every published
  # verdict named a jar nobody could tie back to a commit.
  #
  # So both branches now print the jar's identity: its name, its size, and its
  # sha256. If a run's log says "construit" it says which bytes the arm tested.
  found_lineup=$(ls -1 "$D"/mods/oxihybrid*.jar 2>/dev/null | head -1)
  if [ -n "$found_lineup" ]; then
    say "   jarul nostru, din lineup: $(basename "$found_lineup") $(stat -c%s "$found_lineup")B $(sha256sum "$found_lineup" | cut -c1-16)"
  fi
  if ! ls -1 "$D"/mods/oxihybrid*.jar >/dev/null 2>&1; then
    say "   jarul nostru nu e in lineup, il construiesc..."
    BUILD_LOG="$ROOT/bench/live/build-mod.log"
    mkdir -p "$(dirname "$BUILD_LOG")"
    if bash "$ROOT/tools/ci/build_mod.sh" > "$BUILD_LOG" 2>&1; then
      NEWJAR="$(find "$ROOT/mods/oxihybrid-core/build/libs" -name '*.jar' \
                ! -name '*sources*' ! -name '*javadoc*' 2>/dev/null | head -1)"
      if [ -n "$NEWJAR" ]; then
        cp -f "$NEWJAR" "$D/mods/"
        say "   construit LOCAL, nu din lineup: $(basename "$NEWJAR") $(stat -c%s "$NEWJAR")B $(sha256sum "$NEWJAR" | cut -c1-16)"
        say "   ATENTIE: jarul asta nu e cel pe care workflow-ul l-a hash-uit."
      else
        say "ESEC: build_mod.sh a reusit dar nu a produs niciun jar."
        exit 7
      fi
    else
      say "ESEC: build_mod.sh a esuat. Bratul 'mod' fara mod nu e bratul mod."
      tail -10 "$BUILD_LOG" 2>/dev/null | sed 's/^/    /'
      say "  (nici bratul vanilla nu poate rula fara jar de scos, deci comparatia"
      say "   nu exista. Ies fara cifre.)"
      exit 7
    fi
  fi
  # AN ARM WITH ONE JAR IS NOT THE OWNER'S SERVER.
  # ----------------------------------------------
  # Run 49003097665 printed "bratul MOD: 1 jar(uri), inclusiv al nostru" and
  # then sampled a server that had the 14 plugins and none of the mods -- the
  # 1 was ours. Every number after that line was about a server nobody runs.
  #
  # The floor is 0 by default so old receipts stay reproducible, and
  # SOAK_MIN_MODS raises it. The workflow sets it. A step that can silently
  # measure a nearly empty server is the same bug as a build that can silently
  # publish an empty jar.
  MINE=$(ls -1 "$D"/mods/oxihybrid*.jar 2>/dev/null|wc -l)
  OTHERS=$(( $(ls -1 "$D/mods"/*.jar 2>/dev/null|wc -l) - MINE ))
  say "   bratul MOD: $OTHERS mod(uri) ale owner-ului + $MINE al nostru"
  if [ "$OTHERS" -lt "${SOAK_MIN_MODS:-0}" ]; then
    say "ESEC: bratul mod are $OTHERS moduri straine, minimul cerut e ${SOAK_MIN_MODS}."
    say "  Un soak pe un server aproape gol nu e o masuratoare a serverului ownerului."
    say "  Modurile vin din bench/lineup/modpack/mods (fetch_server_mods.py),"
    say "  iar cele 14 kind=local ale ownerului nu pot fi aduse de pe un runner."
    exit 8
  fi
fi

if [ "$ARM" = "vanilla" ]; then
  BEFORE=$(ls -1 "$D/mods" 2>/dev/null | wc -l)
  rm -f "$D"/mods/oxihybrid*.jar "$D"/mods/oxihybrid-core*.jar 2>/dev/null
  AFTER=$(ls -1 "$D/mods" 2>/dev/null | wc -l)
  if [ "$BEFORE" = "$AFTER" ]; then
    say "ESEC: bratul vanilla nu a gasit jarul nostru in $D/mods --"
    say "  un 'vanilla' fara jar de scos ar fi de fapt tot bratul mod, si"
    say "  comparatia ar iesi 0.00 ms diferenta, adica exact rezultatul care"
    say "  nu spune nimic. Fisiere prezente: $(ls -1 "$D/mods" 2>/dev/null|tr '\n' ' ')"
    exit 5
  fi
  say "   bratul VANILLA: scos $(ls -1 "$ROOT"/bench/lineup/srv-live/mods/oxihybrid*.jar 2>/dev/null|wc -l) jar(uri) de-al nostru, $AFTER moduri straine ramase"
fi
say "   moduri: $(ls -1 "$D/mods" | wc -l)   pluginuri: $(ls -1 "$D/plugins" | wc -l)"

cat > "$D/server.properties" <<EOF
online-mode=false
server-port=$PORT
enable-rcon=true
rcon.port=$RCON
rcon.password=soak
broadcast-rcon-to-ops=false
level-seed=1234567890
level-type=default
view-distance=8
simulation-distance=6
network-compression-threshold=256
sync-chunk-writes=false
max-tick-time=-1
spawn-protection=0
max-players=100
EOF
echo "eula=true" > "$D/eula.txt"

cd "$D" || exit 1
# THE JVM NEVER STARTED.
# ----------------------
# The first run of this script on a real machine exited with:
#
#   Error: VM option 'G1NewSizePercent' is experimental and must be enabled
#          via -XX:+UnlockExperimentalVMOptions.
#   Error: The unlock option must precede 'G1NewSizePercent'.
#   Could not create the Java Virtual Machine.
#
# So: zero samples, on every run, forever -- and the line "could not boot" was
# being read as a server problem rather than as flags that no JVM accepts.
# G1NewSizePercent / G1MaxNewSizePercent are experimental; without the unlock
# flag they are not "ignored", they abort the JVM before main().
#
# The unlock goes FIRST, because the JVM requires it to precede anything it
# unlocks ("The unlock option must precede ..."), and the flag list is checked
# after boot by grepping boot.log for the two known fatal lines -- a soak that
# cannot start must say so in one line, not after 400 retries.
# SOAK_GC picks the collector. The default stays G1-tuned so every earlier
# receipt remains comparable; `gcgone` is the set built for the requirement
# "GC should look like it does not exist" and it is a separate arm on purpose --
# a collector change that is not A/B'd is a belief with a flag attached.
case "${SOAK_GC:-g1}" in
  g1)
    JVM_FLAGS=(
      -XX:+UnlockExperimentalVMOptions
      -XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=200
      -XX:G1NewSizePercent=30 -XX:G1MaxNewSizePercent=40 -XX:G1HeapRegionSize=8M
      -XX:G1ReservePercent=20 -XX:InitiatingHeapOccupancyPercent=15
      -XX:SurvivorRatio=32 -XX:MaxTenuringThreshold=1 -XX:+DisableExplicitGC
      -Xlog:gc*:file=gc.log:time,uptime,level,tags
    ) ;;
  gcgone)
    # Shenandoah. See jvm_flags.sh for why this and not ZGC on JDK 11.
    JVM_FLAGS=(
      -XX:+UseShenandoahGC
      -XX:+UnlockExperimentalVMOptions
      -XX:ShenandoahGCHeuristics=compact
      -XX:ShenandoahUncommitDelay=1000
      -XX:+AlwaysPreTouch
      -XX:+DisableExplicitGC
      -XX:+ParallelRefProcEnabled
      -Xlog:gc*:file=gc.log:time,uptime,level,tags
    ) ;;
  *) echo "SOAK_GC trebuie sa fie 'g1' sau 'gcgone', nu '${SOAK_GC}'" >&2; exit 4 ;;
esac
# A flag set that is not accepted by this JVM is a finding, not an environment
# detail: the whole soak is invalid if the server was not running under the
# flags the A/B was supposed to hold constant.
if ! "$JAVA_BIN" "${JVM_FLAGS[@]}" -version >/dev/null 2>flagcheck.txt; then
  say "ESEC: JVM-ul refuza flag-urile de mai jos. Soak-ul nu poate rula."
  sed -n '1,6p' flagcheck.txt | sed 's/^/    /'
  say "  Flag-uri: ${JVM_FLAGS[*]}"
  exit 6
fi
say "   flag-uri acceptate de JVM (verificate inainte de boot)"

nohup "$JAVA_BIN" -Xms"$HEAP" -Xmx"$HEAP" "${JVM_FLAGS[@]}" \
  -jar server.jar nogui > boot.log 2>&1 &
SRV=$!
echo "$SRV" > pid.txt
cd - >/dev/null

say "   pid $SRV, bootez..."
for _ in $(seq 1 400); do
  grep -qa 'Done (' "$D/boot.log" 2>/dev/null && break
  kill -0 "$SRV" 2>/dev/null || { say "ESEC: nu a bootat"; tail -6 "$D/boot.log"|sed 's/^/    /'|tee -a "$OUT"; exit 1; }
  sleep 1
done
BOOT=$(grep -ao 'Done ([^)]*)' "$D/boot.log"|head -1)
say "   boot: $BOOT"

python3 "$ROOT/tools/ci/rcon.py" 127.0.0.1 "$RCON" soak "forceload add -48 -48 48 48" >/dev/null 2>&1
say "   49 chunk-uri forceload. Incep esantioanele."

# A SERVER WITH NOBODY ON IT NEVER LOADS THE CLASS THE COMPRESSION MIXIN TARGETS.
# -----------------------------------------------------------------------------
# Every soak until 2026-12-13 reported `entered=0 seen=0` for the packet hook,
# and the number was read as "the redirect did not apply". It was not that: the
# hook was never given a chance. `NettyCompressionEncoder` is loaded the first
# time a connection is set up, and these runs had no connection -- the server
# booted, nobody joined, and the class that holds the Deflater was never loaded,
# so the mixin had nothing to apply to.
#
# `loadbot.py` is a hand-written 1.16.5 client that does the handshake, logs in,
# handles the compression handshake and stays connected. It already existed and
# was used by mod-jar.yml; it had never been used here. One bot for the length
# of the soak: keep-alives and chunk traffic are enough to put real packets
# through the encoder on every sample.
#
# `--play hold` on purpose. `full`/`move` send movement packets, which change
# what a tick costs and would contaminate a tick-time comparison against a
# vanilla arm that has no bot. `hold` keeps the connection alive and nothing
# else.
BOT_LOG="$D/bot.log"
# `python3 -u` IS NOT A DETAIL: WITHOUT IT bot.log STAYS EMPTY UNTIL THE BOT EXITS.
# -------------------------------------------------------------------------
# Python block-buffers stdout when it is not a terminal, so `connected 0/1 in
# 0.4s` sat in a buffer while this script watched an empty file, timed out, and
# reported "the bot did not connect" without the one line that said why. The
# check was right and the evidence was invisible.
( python3 -u "$ROOT/tools/ci/loadbot.py" --host 127.0.0.1 --port "$PORT" \
      --count 1 --seconds "$SECS" --play hold --fml --warmup 5 \
      --report "$D/bot-report.json" > "$BOT_LOG" 2>&1 || true ) &
BOT_PID=$!
say "   un client tine conexiunea deschisa (loadbot, hold+fml) -- fara el clasa"
say "   NettyCompressionEncoder nu se incarca si entered=0 nu dovedeste nimic."
# A BOT THAT DID NOT CONNECT IS A FAILED ARM, NOT A WARNING.
# ---------------------------------------------------------
# The first version printed `bot: connected 0/1 in 0.4s` and carried on. The
# soak completed, all arms said SUCCESS, and the compression counters said
# `entered=0 seen=0` -- which reads exactly like a hook that did not apply and
# is actually a server nobody was on. Reporting a number you cannot distinguish
# from a failure is how five dispatches were spent on the wrong question.
#
# CatServer is Forge: without `--fml` the server refuses the login in 0.4
# seconds. That is now part of the command line AND the reason this waits for
# a real join rather than for the process to start.
JOINED=0
for _ in $(seq 1 30); do
  if grep -qE "joined=(1|[1-9][0-9]*)|still_connected[^0]|logged in" "$BOT_LOG" 2>/dev/null; then
    JOINED=1
    break
  fi
  # loadbot reports `connected N/M` on stdout once the login completes.
  if grep -qE "connected [1-9][0-9]*/" "$BOT_LOG" 2>/dev/null; then
    JOINED=1
    break
  fi
  kill -0 "$BOT_PID" 2>/dev/null || break
  sleep 1
done
if [ "$JOINED" = "1" ]; then
  say "   bot: $(grep -oiE 'connected [0-9]+/[0-9]+[^,]*|joined=[0-9]+' "$BOT_LOG"|head -1) -- conexiune stabilita"
else
  say "   ESEC: botul nu s-a conectat. Fara conexiune, clasa"
  say "   NettyCompressionEncoder nu se incarca, iar entered=0 nu dovedeste nimic."
  # WHAT THE BOT'S OWN REPORT SAYS ABOUT THE NEGOTIATION.
  # ---------------------------------------------------
  # `connected 0/1 in 28.9s` with --fml means the FML handshake started and
  # never finished, which is a different problem from a refused connection and
  # has a different fix. The report distinguishes them:
  #   fml_mods_known       -- 0 means the server never sent S2CModList, so the
  #                           \0FML2\0 marker was not accepted
  #   fml_registries_acked -- advances only when the server answers our ack
  if [ -f "$D/bot-report.json" ]; then
    say "   bot report: $(python3 -c "
import json,sys
try:
    r=json.load(open(sys.argv[1]))
except Exception as e:
    print('unreadable: %s' % e); raise SystemExit
print('joined=%s still_connected=%s fml_mods=%s fml_reg_acked=%s err=%s' % (
    r.get('joined'), r.get('still_connected'), r.get('fml_mods_known'),
    r.get('fml_registries_acked'), (r.get('errors') or ['-'])[0]))
" "$D/bot-report.json" 2>/dev/null)"
  else
    say "   bot report: not written (the bot never got far enough)"
  fi
  # THE WHOLE CLIENT LOG, NOT THE LAST SIX LINES.
  # The bot prints one line per distinct login frame and one per FML message it
  # handles. With `tail -6` those lines sat above the cut, and the published
  # evidence was the summary line plus nothing -- which is how a handler that
  # WAS running looked identical to one that was not, for two dispatches.
  say "   bot.log, integral ($(wc -l < "$BOT_LOG" 2>/dev/null || echo 0) linii):"
  sed 's/^/     /' "$BOT_LOG" 2>/dev/null | tee -a "$OUT"
  # PUBLISHED, because the arm's own log said "the bot did not connect" and the
  # file with the reason was in a temp directory that dies with the runner.
  # TWO PLACES, BECAUSE ONE OF THEM DID NOT EXIST.
  # `bench/live/` is only writable when the tree was checked out with it, and
  # the first version copied there and nowhere else -- so the run that most
  # needed a bot.log published none. The workflow's sync directory is `.live/`,
  # and it is the one guaranteed to be tracked.
  for dst in "$ROOT/bench/live" "$ROOT/.live"; do
    mkdir -p "$dst" 2>/dev/null
    cp -f "$BOT_LOG" "$dst/SOAK-$ARM-bot.log" 2>/dev/null || true
  done
  # AND THE SERVER'S OWN WORDS. A refused login is logged by the server, not by
  # the client: `Disconnect` reason, an FML version mismatch, a "You are not
  # whitelisted". The arm log carries only what soak.sh itself said.
  for dst in "$ROOT/bench/live" "$ROOT/.live"; do
    mkdir -p "$dst" 2>/dev/null
    cp -f "$D/boot.log" "$dst/SOAK-$ARM-boot.log" 2>/dev/null || true
  done
  say "   Bratul se opreste aici: o rulare fara jucator nu poate raporta compresie."
  kill -TERM "$SRV" 2>/dev/null
  exit 6
fi

# SOAK_BOT_ONLY: answer "can a client log in", then stop.
# The full arm samples for fifteen minutes and the connection question is
# settled in the first ten seconds of that. When the answer is the only thing
# being asked -- as it was for five dispatches -- waiting for the samples costs
# forty runner-minutes per attempt and tells you nothing new.
if [ "${SOAK_BOT_ONLY:-0}" = "1" ]; then
  say ""
  say "== SOAK_BOT_ONLY: connection established, stopping before the samples =="
  say "   un soak complet urmeaza sa raspunda la altceva."
  kill -TERM "$SRV" 2>/dev/null
  wait "$SRV" 2>/dev/null
  exit 0
fi

# WHAT MIXIN SAID ABOUT OUR CONFIG, FROM MIXIN'S OWN MOUTH -- ON EVERY RUN.
# ------------------------------------------------------------------------
# The first version of this block sat on the FAILURE path (the branch taken when
# the server dies), so a run that succeeded printed none of it and the file
# looked like Mixin had said nothing. A server that boots fine is the normal
# case, so the normal case is where the question has to be answered.
#
# Mixin prints `Mixing <class> from <config>` when it applies a mixin, and an
# exception when it tries and fails. Silence means the config was never offered
# to Mixin at all -- which is a different bug from an injection that did not
# match, and the counters cannot tell them apart.
say "   == mixin, din boot.log =="
grep -iE "mixing|mixin.*config|MixinApplyError|MixinException|refmap|MixinService" \
    "$D/boot.log" 2>/dev/null | head -25 | sed 's/^/    /' | tee -a "$OUT" || true
say "   == (nimic mai sus = Mixin nu a spus nimic despre configul nostru) =="

END=$(( $(date +%s) + SECS ))
N=0
FAILED=0
printf "min\tuptime_s\ttick_ms\trss_mb\tcpu_pct\tgc_pauses\tgc_ms\n" >> "$TSV"

while [ "$(date +%s)" -lt "$END" ]; do
  if ! kill -0 "$SRV" 2>/dev/null; then
    say "  MURIT dupa $((N*SAMPLE/60)) minute. Ultimele linii:"
    tail -8 "$D/boot.log" | sed 's/^/    /' | tee -a "$OUT"
    FAILED=1
    break
  fi
  N=$((N+1))
  UP=$(( $(date +%s) - END + SECS ))
  TICK=$(python3 "$ROOT/tools/ci/rcon.py" 127.0.0.1 "$RCON" soak "forge tps" 2>/dev/null \
         | grep -oE "Mean tick time: [0-9.]+" | grep -oE "[0-9.]+" | head -1)
  RSS=$(awk '/VmRSS/{print int($2/1024)}' "/proc/$SRV/status" 2>/dev/null)
  CPU=$(ps -o %cpu= -p "$SRV" 2>/dev/null | tr -d ' ')
  # pauzele GC pana acum, din log
  GC=$(python3 "$ROOT/tools/ci/gc_parse.py" "$D/gc.log" --json 2>/dev/null)
  GP=$(echo "$GC" | grep -oE '"pauses": *[0-9]+' | grep -oE '[0-9]+')
  GM=$(echo "$GC" | grep -oE '"total_ms": *[0-9.]+' | grep -oE '[0-9.]+')
  printf "%d\t%s\t%s\t%s\t%s\t%s\t%s\n" $((N*SAMPLE/60)) "${UP}" "${TICK:-?}" "${RSS:-?}" "${CPU:-?}" "${GP:-0}" "${GM:-0}" >> "$TSV"
  say "  ora $((UP/3600))h$(( (UP%3600)/60 ))m  tick ${TICK:-?}ms  rss ${RSS:-?}MB  cpu ${CPU:-?}%  gc ${GP:-0} pauze/${GM:-0}ms"
  sleep "$SAMPLE"
done

# --- raportul final
say ""
say "================ SOAK ================"
say "  durata: $((N*SAMPLE/60)) minute, $(wc -l < "$TSV") esantioane"
python3 - "$TSV" "$OUT" <<'PY'
import sys
tsv, out = sys.argv[1], sys.argv[2]
rows = [l.split("\t") for l in open(tsv).read().strip().split("\n")[1:] if l.strip()]
rows = [r for r in rows if len(r) >= 7 and r[2] not in ("", "?")]
if not rows:
    print("  niciun esantion valid"); sys.exit(0)
def f(x):
    try: return float(x)
    except: return None
tick = [f(r[2]) for r in rows]; tick = [t for t in tick if t]
rss  = [f(r[3]) for r in rows]; rss  = [t for t in rss if t]
gcms = [f(r[6]) for r in rows]; gcms = [t for t in gcms if t]
lines = []
if tick:
    first, last = tick[0], tick[-1]
    lo, hi = min(tick), max(tick)
    lines.append(f"  tick: primul {first:.2f}ms  ultimul {last:.2f}ms  min {lo:.2f}  max {hi:.2f}")
    lines.append(f"  degradare: {100*(last-first)/first:+.1f}% fata de primul esantion")
if rss:
    lines.append(f"  rss: primul {rss[0]:.0f}MB  ultimul {rss[-1]:.0f}MB  max {max(rss):.0f}MB")
    if rss[0] > 0:
        lines.append(f"  crestere memorie: {100*(rss[-1]-rss[0])/rss[0]:+.1f}%")
if gcms:
    span = int(rows[-1][1]) if rows[-1][1].isdigit() else 0
    lines.append(f"  gc: {int(gcms[-1])} pauze, {gcms[-1]:.0f}ms total")
    if span > 0:
        lines.append(f"  fractiune din timp: {100*gcms[-1]/(span*1000):.2f}%")
for l in lines:
    print(l); open(out, "a").write(l + "\n")
PY
say ""
say "  esantioane: bench/live/SOAK-LAST.tsv"
# Si acum ziua: fara linia asta, rularea de 24h moare odata cu jobul si nu ai
# cu ce compara maine. Jurnalul nu rescrie nimic -- adauga.
say ""
say "-- jurnalul (ziua de azi langa ziua de ieri) --"
bash "$ROOT/tools/ci/soak_ledger.sh" 2>&1 | tee -a "$OUT" || true
say "  gc log:     bench/live/SOAK-GC.log"
cp "$D/gc.log" "$ROOT/bench/live/SOAK-GC.log" 2>/dev/null

# GRACEFUL FIRST, BECAUSE THE VERDICTS ARE IN THE SHUTDOWN HOOK.
# --------------------------------------------------------------
# This line was `kill -9` and nothing else. The mod prints every verdict it has
# -- whether the cull kernel was called, whether its self-test passed, which
# field holds the AABB -- from a Runtime shutdown hook. SIGKILL does not run
# shutdown hooks. So every soak run for a week collected samples and then threw
# away the one block of output that said whether the native path was alive, and
# the log looked complete because the server had already been sampled 8 times.
#
# The 30-second wait is not politeness: a 4 GB heap writing its final log lines
# and flushing the mod's journal takes a few seconds, and a `kill -0` loop is
# how we know it finished rather than assuming it did.
if [ -n "${SRV:-}" ]; then
  say ""
  say "-- oprire gratioasa, ca hook-ul de shutdown sa apuce sa scrie --"
  kill -TERM "$SRV" 2>/dev/null
  for _ in $(seq 1 30); do
    kill -0 "$SRV" 2>/dev/null || break
    sleep 1
  done
  if kill -0 "$SRV" 2>/dev/null; then
    say "   n-a raspuns la TERM in 30s, il omor"
    kill -9 "$SRV" 2>/dev/null
  else
    say "   oprit curat"
  fi
  # The verdict lines, pulled out of the full log by name so they are in the
  # published file no matter where they appear.
  say ""
  say "-- verdictul modului (liniile care spun daca ceva a rulat) --"
  # DID THE MOD LOAD AT ALL?
  # ------------------------
  # "OxiHybrid backend:" is printed at BOOT by the mod's initializer. If it is
  # not in boot.log, the mod did not load -- and then every other verdict is
  # about a jar that was present in mods/ and never ran. That is a different
  # failure from "the kernel never fired", and conflating them is how a jar
  # that is being loaded by nobody looks like an optimisation that does nothing.
  if grep -aq "OxiHybrid backend:" "$D/boot.log" 2>/dev/null; then
    say "   MOD INCARCAT (linia de backend e in log)"
  else
    say "   ATENTIE: linia 'OxiHybrid backend:' NU e in log -- modul nu s-a incarcat."
    say "   Toate verdicturile de mai jos sunt despre un jar care nu a rulat."
    grep -aiE "mixin|oxihybrid|failed to load|Exception" "$D/boot.log" 2>/dev/null \
      | head -15 | sed 's/^/     /' | tee -a "$OUT" || true
  fi
  grep -aE "OxiHybrid (hook|probe|granita)" "$D/boot.log" 2>/dev/null \
    | sed 's/^/   /' | tee -a "$OUT" || say "   (nicio linie OxiHybrid in log)"
fi
# THE EXIT IS THE LAST STATEMENT AND NOTHING FOLLOWS IT.
# The first version ended with 'say' after a failed guard, and say returns 0 --
# so a script that could not find a JVM reported success to the runner, twice.
save=$?
[ -n "${FAILED:-}" ] && save=$FAILED
exit "$save"
