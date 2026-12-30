#!/usr/bin/env bash
# Boot each real jar, join mineflayer bots, hold them, and ask the SERVER how
# it is doing while they are there.
#
# WHY THE SERVER IS ASKED AS WELL AS THE BOTS
# -------------------------------------------
# A bot count alone says nothing about capacity: 30 bots sitting still on a
# healthy server and 30 bots sitting still on a dying one look identical from
# the client side. The number that answers "how many players" is the server's
# own tick time under those players, which is why the TPS line is read from
# the server's stdout and reported next to the bots, not inferred from them.
#
# Usage: mf_hold.sh [players] [seconds] [jars]
set -uo pipefail

PLAYERS="${1:-30}"
# Argument 3, comma separated, is the list of servers to test. The loop used to
# hardcode its own list, so `... fabric` tested all six -- and the day the list
# grew, every run would have tested everything, which is how a 15 minute job
# becomes a 3 hour one. An empty or missing list means all of them.
JARS="$(echo "${3:-}" | tr ',' ' ' | tr -s ' ')"

# Opt-in scaling probe: a comma list of counts to try on ONE booted server.
# Single hold is the default because a boot costs 22-94 s and most questions do
# not need a second one.
RAMP="${RAMP:-}"
SECONDS_TO_HOLD="${2:-120}"
WANT="${3:-forge,arclight,catserver,oxihybrid}"

OUT=srv/mf
RECEIPT="$OUT/RAPORT.txt"
mkdir -p "$OUT"
rm -f "$RECEIPT"

say() { echo "$*" | tee -a "$RECEIPT"; }

say "cati jucatori tine fiecare server, cu clienti mineflayer"
say "data: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
if [ -n "$RAMP" ]; then
  say "boți: ramp $RAMP, ținuți ${SECONDS_TO_HOLD}s fiecare"
else
  say "boți: $PLAYERS, ținuți: ${SECONDS_TO_HOLD}s"
fi
say ""

ARCLIGHT="https://github.com/IzzelAliz/Arclight/releases/download/1.16/1.0.25/arclight-forge-1.16.5-1.0.25.jar"
CATSERVER="https://github.com/Luohuayu/CatServer/releases/download/23.05.26-1/CatServer-1.16.5-1d8d6313-server.jar"
# The owner's pack pins 36.2.42, not the 36.2.34 every earlier row used. A
# different Forge build is a different set of patches and a different
# benchmark, so the two are not interchangeable and the receipts say which.
FORGE_VER="1.16.5-36.2.42"

has() { case ",$WANT," in *",$1,"*) return 0;; *) return 1;; esac; }

prepare_dir() { # dir
  mkdir -p "$1"
  echo "eula=true" > "$1/eula.txt"
  cat > "$1/server.properties" <<'PROPS'
online-mode=false
max-players=400
spawn-protection=0
view-distance=8
simulation-distance=6
network-compression-threshold=256
level-name=world
sync-chunk-writes=false
enable-command-block=false
motd=oxihybrid hold
PROPS
  if [ "${HOLD_LOOPBACK_ONLY:-0}" = 1 ]; then
    printf 'server-ip=127.0.0.1\n' >> "$1/server.properties"
  fi
  # Bots walking over uneven terrain trigger the vanilla "Flying is not enabled"
  # kick. Allowing flight is a bench-only config setting for the fixture arms.
  if [ "${HOLD_ALLOW_FLIGHT:-0}" = 1 ]; then
    printf 'allow-flight=true\n' >> "$1/server.properties"
  fi
  # Bench-only config A/B: no mob or animal spawning, so entity collision work
  # comes from the bots, not from a growing mob population.
  if [ "${HOLD_NO_MOBS:-0}" = 1 ]; then
    printf 'spawn-monsters=false\nspawn-animals=false\nspawn-npcs=false\n' >> "$1/server.properties"
  fi
  if [ -n "${HOLD_WORLD_SEED:-}" ]; then
    printf 'level-seed=%s\n' "$HOLD_WORLD_SEED" >> "$1/server.properties"
  fi
}

# The tick time the server itself reports. Paper/Spigot/Arclight/CatServer print
# "TPS from last 1m, 5m, 15m: a, b, c" only on the /tps command or a timer, so
# the reliable universal signal is the "Done (" line plus our own sampled
# light. Where a server does expose it, this reads it.
server_health() { # dir
  local log="$1/logs/latest.log"
  [ -s "$log" ] || log="$1/stdout.log"
  [ -s "$log" ] || { echo "  server: niciun log"; return; }
  local done_line
  done_line=$(grep -ao 'Done ([0-9.]*s)' "$log" 2>/dev/null | tail -1)
  echo "  server: ${done_line:-fără Done}"
  grep -aoE 'Can.t keep up|Running [0-9]+ms behind|overloaded' "$log" 2>/dev/null \
    | sort | uniq -c | head -3 | sed 's/^/  server: /'
  local lost
  lost=$(grep -ac 'lost connection' "$log" 2>/dev/null || echo 0)
  echo "  server: $lost deconectări în log"
}

# THE ROW LIST, AND THE BUG THAT MADE THE NEW ROW DO NOTHING.
# ---------------------------------------------------------
# Place the Mohist 1.16.5 launcher at $1 -- OFFICIAL bytes, sha256-checked.
#
# SHARED by the bare `mohist` row and the `mohist-pack` row (item7m): one
# fetch path, one receipt shape, no drift between the two.
#
# PIVOT (2026-12-21, after THREE source-build failures): building TiangongCraft/
# Tenet from source died deterministically configuring project ':mcp'
# (ExceptionInInitializerError, no error message) on BOTH JDK 11 and JDK 8 --
# probes 50807945548 / 50809667043. The rule after three failures is to do
# what everybody else does, and everybody (Mohist's own docs, the itzg docker
# image, every panel egg) downloads the OFFICIAL build from Mohist's API:
#
#   GET  https://api.mohistmc.com/project/mohist/1.16.5/builds
#   GET  https://api.mohistmc.com/project/mohist/1.16.5/builds/<id>/download
#
# The old egg path mohistmc.com/api/v2/... is HTTP 410 GONE. The list carries
# file_sha256, so the jar is verified against Mohist's own hash before it is
# ever booted -- the same honesty bar as building it ourselves, at 1/1000 the
# cost. Verified live by probe run 50812041968-class runs: build 362,
# 8,704,146 bytes, sha256 fbc20c8f5d5c981d..., forge 36.2.42, commit 754b578
# (the same commit the Tenet 1.16.5 branch points at).
mohist_build() {
  local target="$1"
  local base="https://api.mohistmc.com/project/mohist/1.16.5"
  say "  sursa: API oficial Mohist (api.mohistmc.com), 1.16.5"
  local code n want got
  code=$(curl -sS -o "$OUT/mohist-builds.json" -w '%{http_code}' --retry 3 "$base/builds" || echo 000)
  if [ "$code" != "200" ]; then
    say "  builds list HTTP $code (APIul oficial nu răspunde)"
    return 1
  fi
  n=$(jq -r '.[0].id' "$OUT/mohist-builds.json" 2>/dev/null)
  want=$(jq -r '.[0].file_sha256' "$OUT/mohist-builds.json" 2>/dev/null)
  if [ -z "$n" ] || [ -z "$want" ] || [ "$want" = "null" ]; then
    say "  builds list fără id/sha256: $(head -c 200 "$OUT/mohist-builds.json")"
    return 1
  fi
  say "  build oficial: 1.16.5-$n (sha256 ${want:0:16}…)"
  curl -fsSL --retry 3 -o "$target" "$base/builds/$n/download" \
    || { say "  download eșuat"; rm -f "$target"; return 1; }
  got=$(sha256sum "$target" | cut -d' ' -f1)
  if [ "$got" != "$want" ]; then
    say "  sha256 MISMATCH (want ${want:0:16}… got ${got:0:16}…) — aruncat"
    rm -f "$target"
    return 1
  fi
  say "  launcher: mohist-1.16.5-$n.jar ($(stat -c%s "$target") B, sha256 verificat)"
  # THE GUAVA FIX (root-caused 2026-12-21, runs 50812929768 + 50824992005):
  # Mohist 1.16.5 boots vanilla GameRules.<init> against an OLD Guava that
  # lacks ImmutableMap.toImmutableMap (Guava 21+) -> NoSuchMethodError ->
  # "Exception in thread main" before Done, WITH and WITHOUT mods. Fix by
  # putting modern Guava (+ its failureaccess dep) on the BOOT classpath:
  # parent-first delegation makes it win over whatever old copy is loaded,
  # and Guava 31 is a superset of every API 1.16.5-era code calls.
  local gj="$OUT/guava-fixed.jar" fa="$OUT/failureaccess-fixed.jar"
  if [ ! -s "$gj" ]; then
    curl -fsSL --retry 3 -o "$gj" \
      "https://repo1.maven.org/maven2/com/google/guava/guava/31.0.1-jre/guava-31.0.1-jre.jar" || gj=""
  fi
  if [ ! -s "$fa" ]; then
    curl -fsSL --retry 3 -o "$fa" \
      "https://repo1.maven.org/maven2/com/google/guava/failureaccess/1.0.1/failureaccess-1.0.1.jar" || fa=""
  fi
  if [ -s "$gj" ]; then
    MOHIST_GUAVA_FLAG="-Xbootclasspath/a:$gj${fa:+:$fa}"
    # ABSOLUTE: the launch `cd`s into the row dir first, so a relative
    # srv/mf/... classpath entry would resolve inside the dir and vanish
    # (A/B 51045317472: ClassNotFoundException for a class that IS in the jar).
    MOHIST_GUAVA_JAR="$(realpath "$gj")"
    # v6 lesson (51055065899): guava31 alone = NoClassDefFoundError
    # InternalFutureFailureAccess -- its failureaccess dep must ride the SAME
    # -cp, right after guava.
    MOHIST_FAIL_JAR=""
    if [ -s "$fa" ]; then MOHIST_FAIL_JAR="$(realpath "$fa")"; fi
    say "  guava fix: -Xbootclasspath/a ($(stat -c%s "$gj") B guava31)"
    # PRE-SEED the exact file the artifact proved Mohist extracts:
    # libraries/com/google/guava/guava/20.0/guava-20.0.jar (Guava 20 has no
    # toImmutableMap; vanilla GameRules needs 21+). If the extractor only
    # checks existence, this alone boots. If it re-verifies hashes it will
    # replace our bytes -- the boot loop's guava patch retry covers that.
    local rdir seed_dir
    rdir=$(dirname "$target")
    seed_dir="$rdir/libraries/com/google/guava/guava/20.0"
    mkdir -p "$seed_dir"
    cp -f "$gj" "$seed_dir/guava-20.0.jar" \
      && say "  guava pre-seed: libraries/.../guava/20.0/guava-20.0.jar <- guava31 ($(stat -c%s "$seed_dir/guava-20.0.jar") B)"
  else
    MOHIST_GUAVA_FLAG=""
    MOHIST_GUAVA_JAR=""
    MOHIST_FAIL_JAR=""
    say "  guava fix: DOWNLOAD FAILED - boot without it (expected same crash)"
  fi
}

# `arclight-mods-plugins` was added to the inner case below and NOT here, so the
# loop never iterated over it: the directory was created empty, `server.jar`
# never existed, and the receipt said "fisierul nu e un jar" for the one row the
# owner asked for. A row has to appear in BOTH lists; this one now does.
# DEFAULT = the D-011 winner only (mohist-pack 100/100); everything else
# must be named explicitly - no more accidental 13-row bench runs.
for name in ${JARS:-mohist-pack}; do
  has "$name" || continue
  dir="$OUT/$name"
  rm -rf "$dir"; prepare_dir "$dir"
  MOHIST_GUAVA_FLAG="" # per-row; set only by mohist_build()
  MOHIST_GUAVA_JAR=""
  MOHIST_FAIL_JAR=""
  say "=== $name ==============================================="

  case "$name" in
    forge)
      if [ ! -f "$OUT/forge-installed" ]; then
        curl -fsSL --retry 3 -o /tmp/forge-installer.jar \
          "https://maven.minecraftforge.net/net/minecraftforge/forge/$FORGE_VER/forge-$FORGE_VER-installer.jar" \
          || { say "  nu s-a descărcat installerul Forge"; continue; }
        ( cd "$dir" && java -jar /tmp/forge-installer.jar --installServer >install.log 2>&1 )
        touch "$OUT/forge-installed"
      fi
      launch=$(find "$dir" -maxdepth 1 -name "forge-$FORGE_VER*.jar" ! -name "*installer*" | head -1)
      [ -n "$launch" ] || launch="$dir/$FORGE_VER/forge-$FORGE_VER-server.jar"
      [ -f "$launch" ] || { say "  installerul n-a produs un launcher"; tail -5 "$dir/install.log" 2>/dev/null | sed 's/^/    /'; continue; }
      cp "$launch" "$dir/server.jar"
      ;;
    arclight)
      curl -fsSL --retry 3 -o "$dir/server.jar" "$ARCLIGHT" || { say "  descărcare eșuată"; continue; }
      ;;
    catserver)
      curl -fsSL --retry 3 -o "$dir/server.jar" "$CATSERVER" || { say "  descărcare eșuată"; continue; }
      ;;
    mohist)
      # Bare Mohist row. History and build live in mohist_build() above
      # (CORRECTED 2026-12-08: MohistMC/Mohist redirects to TiangongCraft/
      # Tenet; one release, zero assets; source is the only honest jar).
      mohist_build "$dir/server.jar" || continue
      ;;
    magma)
      # Same situation: magmafoundation/Magma-Forge has one branch, 1.12.2, and
      # its releases are 1.12.2 DEV builds. The 1.16.5 line survives only as
      # prebuilt jars in a stranger's repository. Named as such.
      # CORRECTED 2026-12-08: the claim below that Magma 1.16.5 exists only as a
      # stranger's prebuilt was never checked against the org. MagmaFoundation/
      # Magma is alive with 78 stars. Its default branch, though, is the 1.12.2
      # line, so a 1.16.5 build has to come from somewhere else regardless.
      # Kept as the third-party jar until the org's own branch is confirmed --
      # recorded as third-party, which is the part that matters to a reader.
      say "  jar: prebuilt de la terț (gmailcom11e234234324), nu de la magmafoundation"
      curl -fsSL --retry 3 -m 300 -o "$dir/magma-installer.jar" \
        "https://raw.githubusercontent.com/gmailcom11e234234324/magma-server-prebuilt/master/magma-1.16.5-36.2.8-5faa5ec-DEV-installer.jar" \
        || { say "  descărcare eșuată"; continue; }
      ( cd "$dir" && java -jar magma-installer.jar --installServer . >install.log 2>&1 ) \
        || ( cd "$dir" && java -jar magma-installer.jar >install.log 2>&1 ) || true
      launch=$(find "$dir" -maxdepth 2 -name "*magma*.jar" ! -name "*installer*" | head -1)
      if [ -z "$launch" ]; then
        say "  installerul Magma n-a produs un launcher; ce a spus:"
        tail -8 "$dir/install.log" 2>/dev/null | cut -c1-160 | sed 's/^/    /' | tee -a "$RECEIPT"
        continue
      fi
      say "  launcher: $(basename "$launch") ($(stat -c%s "$launch") B)"
      cp "$launch" "$dir/server.jar"
      ;;
    arclight-1024)
      # second version of the same project: if 1.0.25 fails its own boot and
      # 1.0.24 starts, the regression is between them and the jar is the reason
      curl -fsSL --retry 3 -o "$dir/server.jar" \
        "https://github.com/IzzelAliz/Arclight/releases/download/1.16%2F1.0.24/arclight-forge-1.16.5-1.0.24.jar" \
        || { say "  descărcare eșuată"; continue; }
      ;;
    paper)
      # THE REFERENCE THE OWNER ASKED FOR. "Similar to Paper" is not a target
      # that can be met without ever measuring Paper, and this project has
      # spent every run comparing hybrids against each other. PaperMC's own
      # API hands out the last 1.16.5 build; the download endpoint redirects
      # to a CDN, so -L is required and a soft 404 has to be caught by the zip
      # check below rather than trusted.
      # v2 answered 410 "sunset" on 2026-12-08, so the old endpoint is gone.
      # v3 is tried, and the build list carries its own download URL, which is
      # more robust than composing one.
      got=""
      for url in \
        "https://fill.papermc.io/v3/projects/paper/versions/1.16.5/builds" \
        "https://api.papermc.io/v3/projects/paper/versions/1.16.5/builds"; do
        code=$(curl -sL -m 60 -o /tmp/paper-meta.json -w '%{http_code}' "$url" 2>/dev/null || echo 000)
        say "  Paper API $url -> HTTP $code"
        [ "$code" = "200" ] || continue
        got=$(python3 tools/ci/paper_meta.py /tmp/paper-meta.json 2>/dev/null)
        [ -n "$got" ] && break
      done
      build=$(printf '%s' "$got" | cut -d' ' -f1)
      purl=$(printf '%s' "$got" | cut -d' ' -f2-)
      if [ -z "$build" ]; then
        head -c 200 /tmp/paper-meta.json 2>/dev/null | sed 's/^/    /' | tee -a "$RECEIPT"
        say "  Paper: n-am putut afla ultimul build 1.16.5"
        continue
      fi
      say "  Paper 1.16.5 build $build"
      curl -fsSL --retry 3 -m 300 -o "$dir/server.jar" "$purl" \
        || { say "  descărcare eșuată"; continue; }
      # Paper is a plugin server: it has no mods/ directory and no FML
      # handshake. Bots must connect vanilla -- mf_hold passes no FML marker,
      # which is exactly right here.
      ;;
    fabric)
      # Fabric is the other reference, and the one that matters more for the
      # owner's use case because it loads mods at all. The server launcher is a
      # jar produced by fabric-installer; the launcher downloads the rest.
      # 0.20.x is a 2025 loader and dies on 1.16.5 in Knot.init. The 1.16.5 era
      # is the 0.11/0.12 line. Filter to <=0.12 by numeric compare on the first
      # two components; refuse rather than fall back to "latest", because
      # "latest" is precisely what failed three runs in a row.
      loaderv=$(curl -fsSL --retry 3 -m 60 "https://meta.fabricmc.net/v2/versions/loader/1.16.5" \
           | python3 -c "
import json,sys
want=(0,12)
for e in json.load(sys.stdin):
    v=e['loader']['version']
    try: mm=tuple(int(x) for x in v.split('.')[:2])
    except ValueError: continue
    if mm<=want:
        print(v); break
" 2>/dev/null)
      if [ -z "$loaderv" ]; then say "  Fabric: n-am găsit un loader <=0.12 pentru 1.16.5"; continue; fi
      # The installer and the loader are independent: the installer only
      # downloads a launcher and a loader, so it can be modern while the loader
      # is 2021-era. What it cannot be is pre-1.0 -- those have a different CLI
      # ("installer.jar nogui <dir> <mappings>"), which is what 0.2.0.7 just
      # proved by printing its own help and installing nothing.
      fi=$(curl -fsSL --retry 3 -m 60 "https://meta.fabricmc.net/v2/versions/installer" \
           | python3 -c "
import json,sys
c=[e['version'] for e in json.load(sys.stdin)]
c=[v for v in c if int(v.split('.')[0])>=1]
print(sorted(c, key=lambda s:[int(x) for x in s.split('.')])[-1] if c else '')
" 2>/dev/null)
      if [ -z "$fi" ]; then say "  Fabric: meta API nu a răspuns"; continue; fi
      say "  Fabric loader $loaderv (installer $fi, ambele din epoca 1.16.5)"
      curl -fsSL --retry 3 -m 300 -o /tmp/fabric-installer.jar \
        "https://maven.fabricmc.net/net/fabricmc/fabric-installer/$fi/fabric-installer-$fi.jar" \
        || { say "  installer Fabric: descărcare eșuată"; continue; }
      ( cd "$dir" && java -jar /tmp/fabric-installer.jar server \
          -mcversion 1.16.5 -loader "$loaderv" -downloadMinecraft >install.log 2>&1 )
      # the installer names its output by version; find it rather than guess
      launch=$(find "$dir" -maxdepth 1 -name "fabric-server*.jar" | head -1)
      if [ -z "$launch" ]; then
        say "  installerul Fabric n-a produs un launcher utilizabil"
        tail -6 "$dir/install.log" 2>/dev/null | cut -c1-150 | sed 's/^/    /' | tee -a "$RECEIPT"
        continue
      fi
      say "  launcher: $(basename "$launch") ($(stat -c%s "$launch") B)"
      cp "$launch" "$dir/server.jar"
      ;;
    # A ROW HAS TO BE IN THREE LISTS, AND TWO OF THEM WERE NOT ENOUGH.
    # -------------------------------------------------------------------
    # The outer `case` picks the branch that downloads a jar, copies the mods
    # and applies the profile. A row missing from THIS list falls to the default
    # branch, downloads nothing, and gets reported as "fisierul nu e un jar" --
    # which is what happened to arclight-mods-plugins-perf twice, while the
    # inner case already knew about it. Three lists: the for-loop, this branch,
    # and the inner `case`. Keep all three or the row silently does nothing.
    oxihybrid|catserver-mods|forge-mods|arclight-pack|arclight-mods-plugins|arclight-mods-plugins-perf|oxihybrid-perf|arclight-rust|catserver-rust|forge-rust|mohist-pack|mohist-pack-perf|catserver-pack-perf)
      # WHY THE NAME CARRIES "-mods"
      # ----------------------------
      # Until this line existed, every run booted the server jar with an empty
      # mods/ directory. A hundred bots then stood in a void: a measurement of a
      # server nobody runs, which is worse than no measurement because it gets
      # quoted. The suffix makes the difference explicit in the receipt -- a row
      # named "arclight" is bare, a row named "arclight-pack" has the pack.
      case "$name" in
        # CATSERVER, NOT ARCLIGHT. Measured: Arclight dies at boot with the
        # owner's nine mods ("Critical injection failure" -- Arclight rewrites
        # Minecraft classes through Mixin and these mods collide with it), while
        # CatServer boots and holds sixty. Putting the Rust kernel on top of a
        # base that does not start would produce a boot failure and call it a
        # Rust result.
        # ARCLIGHT, NOT CATSERVER, AND THE RECEIPT IS WHY.
        # mf-2026-12-09T23-12-51Z has the two rows next to each other:
        #
        #   arclight-pack  ceruți 100, intrați 100, încă conectați 100
        #   oxihybrid      procesul a murit înainte de Done
        #                  Mixin apply failed ferritecore...VoxelShapeAccess
        #
        # arclight-pack is Arclight + the same ten mods and NO kernel, and it
        # holds a hundred. oxihybrid was CatServer + the same mods + the kernel,
        # and the failure is FERRITECORE's mixin, not ours: 2.1.1 cannot resolve
        # field_197768_g on the class CatServer builds. The kernel was being
        # blamed for a base that does not take the pack -- and the base that does
        # take it was sitting in the row above, without the kernel in it.
        oxihybrid)      base_jar=arclight; with_mod=yes ;;
        catserver-mods) base_jar=catserver; with_mod=no ;;
        forge-mods)     base_jar=forge;    with_mod=no  ;;
        # THE SAME MOD JAR ON EVERY BASE, AND THIS IS THE QUESTION THE OWNER
        # ACTUALLY ASKED: "la arclight am sus la fel, mai e si catserver, vezi
        # care merge cu rust si care nu".
        #
        # Until now exactly one row carried the kernel, and it sat on Arclight.
        # So every compatibility statement in this project was about Arclight --
        # and the failure that was blamed on our kernel (mf-2026-12-09T23-12-51Z,
        # "Mixin apply failed ferritecore...VoxelShapeAccess") was CatServer
        # refusing FerriteCore, not Rust refusing CatServer. Three rows, one
        # identical jar, three bases, is the only shape that answers it.
        #
        # The name is what goes in the receipt, so it names the BASE first:
        # arclight-rust, forge-rust, catserver-rust.
        arclight-rust)  base_jar=arclight;  with_mod=yes ;;
        forge-rust)     base_jar=forge;     with_mod=yes ;;
        catserver-rust) base_jar=catserver; with_mod=yes ;;
        # arclight-mods DELETED. It selected with_mod=no, so it copied the
        # whole pack into mods/ and the Rust jar was never placed: a row that
        # is named after the pack and measures a server without the kernel.
        # The cell that answered the real question -- does Arclight boot the
        # owner's pack -- is arclight-pack below, which puts the pack in and
        # nothing of ours on top.
        arclight-pack)  base_jar=arclight; with_mod=no  ;;
        # THE ONE THE OWNER KEPT ASKING FOR: mods AND plugins, same server.
        # -----------------------------------------------------------------
        # Every row above is mods-only or plugins-only. The owner's request was
        # never "mods" or "plugins" -- it was one server with both, and this
        # project has measured neither together because nothing copied a jar
        # into plugins/.
        #
        # bench/lineup/srv-live/plugins holds fourteen real plugin jars
        # (EssentialsX x5, LuckPerms, Vault, WorldEdit, WorldGuard, Chunky,
        # ProtocolLib, SkinsRestorer, claimchunk, the brand plugin). They are
        # gitignored, exactly like the local mod jars, so a runner has never had
        # them either -- see PLUGINS_DIR below for what this row does about it.
        arclight-mods-plugins) base_jar=arclight; with_mod=no; with_plugins=yes ;;
        # THE SERVER THE OWNER ASKED FOR: mods, plugins, and the profile.
        arclight-mods-plugins-perf) base_jar=arclight; with_mod=no; with_plugins=yes ;;
        oxihybrid-perf) base_jar=arclight; with_mod=yes; with_plugins=yes ;;
        # item7m: MOHIST + owner pack, the A/B against arclight-mods-plugins
        # in the SAME run -- same bots, same ramp, same mods and 14 plugins,
        # only the hybrid base differs. No kernel in this row: the question is
        # the BASE first (Mohist >= Arclight at boot+compat+60?), Rust on top
        # comes after the base is chosen.
        mohist-pack)    base_jar=mohist; with_mod=no; with_plugins=yes ;;
        # base CHOSEN (D-011 Mohist 100/100) -> rust on top: same pack +
        # oxihybrid-core (native kernels), the catserver-rust recipe ported.
        mohist-pack-perf) base_jar=mohist; with_mod=yes; with_plugins=yes ;;
        # CATSERVER FAIR SHOT (owner): best rust numbers ever (tick -36%) but
        # never tested WITH the 14 plugins + 100-bot hold - same geometry as
        # Mohist's 100/100 so the comparison is exact.
        catserver-pack-perf) base_jar=catserver; with_mod=yes; with_plugins=yes ;;
      esac
      case "$base_jar" in
        arclight)
          # SAY WHICH URL AND HOW BIG, BEFORE THE DOWNLOAD AND AFTER IT.
          # "fișierul nu e un jar" cost two dispatch rounds on a row whose only
          # problem was that the download never ran. A receipt that names the URL
          # and the byte count makes that one line instead of three runs.
          say "  descărcare: $ARCLIGHT"
          if ! curl -fsSL --retry 3 -o "$dir/server.jar" "$ARCLIGHT"; then
            say "  DESCĂRCARE EȘUATĂ (curl exit $?): $ARCLIGHT"
            say "  server.jar are $(stat -c%s "$dir/server.jar" 2>/dev/null || echo 0) bytes"
            continue
          fi
          say "  descărcat: $(stat -c%s "$dir/server.jar" 2>/dev/null || echo 0) bytes"
          ;;
        catserver)
          # Built from the release asset, in the same shape the catserver row
          # uses, and cached in catserver/ so a second row in the same run does
          # not download it twice.
          if [ ! -s catserver/server.jar ]; then
            mkdir -p catserver
            curl -fsSL --retry 3 -o catserver/server.jar \
              "$CATSERVER" \
              || { say "  descărcare eșuată"; continue; }
          fi
          cp -f catserver/server.jar "$dir/server.jar" || { say "  copiere eșuată"; continue; }
          ;;
        forge)     cp -f forge/server.jar "$dir/server.jar" 2>/dev/null || { say "  lipsește jar-ul Forge pregătit"; continue; } ;;
        mohist)
          # Same build as the bare `mohist` row, shared function, shared
          # .mohist-src tree (cacheable across runs).
          mohist_build "$dir/server.jar" || continue
          ;;
      esac
      mkdir -p "$dir/mods"
      pack="bench/lineup/modpack/mods"
      n=0
      if [ -d "$pack" ]; then
        # MODS_EX removes named jars from this arm -- the bisect knob for
        # "which mod refuses to boot". Patterns are globs matched against the
        # file name, same shape as owner-mods.yml's exclude groups.
        for m in "$pack"/*.jar; do
          [ -f "$m" ] || continue
          b=$(basename "$m"); skip=0
          # set -f: a bare '*' (exclude every mod) would otherwise expand to
          # the cwd's filenames and silently match nothing.
          # OWNER ORDER (2026-12-23): connectivity is a client renderer and is dead
# weight on a dedicated server -- it must never appear in a server pack again,
# whatever list rebuilds the pack. Appended to every MODS_EX, unconditionally.
set -f; for pat in ${MODS_EX:-} connectivity*; do case "$b" in $pat) skip=1;; esac; done; set +f
          if [ "$skip" = 1 ]; then say "  exclus: $b (MODS_EX)"; else cp -f "$m" "$dir/mods/" && n=$((n+1)); fi
        done
      fi
      say "  moduri pe server: $n (din $pack)${MODS_EX:+, MODS_EX=$MODS_EX}"

      # PLUGINS, AND THE PROOF THAT THEY LOADED RATHER THAN LANDED.
      # ---------------------------------------------------------
      # Copying a jar into plugins/ proves nothing: a plugin that throws in
      # onEnable is logged and then ignored, and the server boots clean. The
      # evidence has to come from the server's own log, so this records how many
      # jars were placed and then, after boot, how many the server says it
      # enabled.
      if [ "${with_plugins:-no}" = "yes" ]; then
        # FETCH WHAT GITHUB CAN GIVE, THEN USE WHATEVER IS THERE.
        # Only seven of the fourteen have a release asset; fetch_plugins.py
        # names the other seven and refuses to invent them.
        python3 tools/ci/fetch_plugins.py 2>&1 | tail -n 20 | sed 's/^/    /' | tee -a "$RECEIPT" || true
        src_plugins=""
        for cand in bench/lineup/srv-live/plugins tools/ci/plugins; do
          [ -d "$cand" ] && ls "$cand"/*.jar >/dev/null 2>&1 && { src_plugins="$cand"; break; }
        done
        mkdir -p "$dir/plugins"
        pn=0
        if [ -n "$src_plugins" ]; then
          for pl in "$src_plugins"/*.jar; do
            [ -f "$pl" ] && cp -f "$pl" "$dir/plugins/" && pn=$((pn+1))
          done
          # ONE-PLUGIN A/B, LABELLED. HOLD_OMIT_PLUGINS names jars to leave out of
          # this bench copy only (e.g. ProtocolLib.jar, which sits on the server
          # thread's packet-send path in the 1.5 s stall dump). The receipt says
          # which were removed; this is never the owner's configuration.
          # GLOB form (queue item4 bisect): each pattern is matched against
          # every jar in plugins/, so "Essentials*" removes all EssentialsX
          # builds and an exact name still works (no wildcard = literal).
          # Patterns first, under noglob (a bare '*' would become filenames),
          # then the file glob runs with globbing back on.
          _pats=()
          set -f
          for _p in ${HOLD_OMIT_PLUGINS:-}; do _pats+=("$_p"); done
          set +f
          for pat in "${_pats[@]}"; do
            for f in "$dir/plugins"/*.jar; do
              [ -f "$f" ] || continue
              b=$(basename "$f")
              case "$b" in
                $pat)
                  rm -f "$f" && pn=$((pn-1))
                  say "  OMITTED plugin for bench A/B only: $b (pattern $pat)"
                  ;;
              esac
            done
          done
          # ONE CONFIG KEY, LABELLED. HOLD_PROTOCOL_INJECTION sets ProtocolLib's
          # `injection method` (valid: NETWORK_SERVER_OBJECT, NETWORK_MANAGER_OBJECT,
          # NETWORK_HANDLER_FIELDS; read from PlayerInjectHooks in the jar). The plugin
          # jar is unchanged; only its config in this bench copy differs.
          if [ -n "${HOLD_PROTOCOL_INJECTION:-}" ] && [ -d "$dir/plugins" ]; then
            mkdir -p "$dir/plugins/ProtocolLib"
            printf 'global:\n  injection method: %s\n' "$HOLD_PROTOCOL_INJECTION" > "$dir/plugins/ProtocolLib/config.yml"
            say "  ProtocolLib injection method set for bench A/B only: $HOLD_PROTOCOL_INJECTION"
          fi
          # TEST-ONLY UPSTREAM JAR. The manifest pins EssentialsX 2.19.7 at sha1
          # e82a3ce5…; the current GitHub asset is a different build (sha1 1142297f…,
          # same plugin.yml name/main/version). The pin is not changed. For this bench
          # copy only, the upstream bytes replace the rejected jar, labelled in the receipt.
          if [ -n "${HOLD_UPSTREAM_JAR:-}" ] && [ -f "$HOLD_UPSTREAM_JAR" ]; then
            rm -f "$dir/plugins/EssentialsX-2.19.7.jar"
            cp -f "$HOLD_UPSTREAM_JAR" "$dir/plugins/EssentialsX-2.19.7.jar" && pn=$((pn+1))
            say "  UPSTREAM EssentialsX jar used for bench A/B only, sha1=$(sha1sum "$dir/plugins/EssentialsX-2.19.7.jar" | cut -d' ' -f1); manifest pin NOT changed"
          fi
          # Which jars actually arrived (the 6-vs-14 question, NEXT.md:382):
          say "  plugin jars: $(ls "$dir/plugins" 2>/dev/null | tr '\n' ' ')"
          # FIX for the documented CNFE com.earth2me.essentials.EssentialsLogger:
          # addons present WITHOUT the core jar = every Essentials addon dies
          # with "Could not load". If the core is missing but any Essentials*
          # jar is there, fetch the official 2.19.7 release (GitHub is reachable
          # from runners), labelled in the receipt; manifest pin untouched.
          if [ ! -f "$dir/plugins/EssentialsX-2.19.7.jar" ] && ls "$dir/plugins"/Essentials*.jar >/dev/null 2>&1; then
            if curl -fsSL --retry 2 --max-time 60 -o "$dir/plugins/EssentialsX-2.19.7.jar" \
                "https://github.com/EssentialsX/Essentials/releases/download/2.19.7/EssentialsX-2.19.7.jar"; then
              pn=$((pn+1))
              say "  PATCH: EssentialsX CORE missing while addons present -> fetched upstream 2.19.7 (sha1=$(sha1sum "$dir/plugins/EssentialsX-2.19.7.jar" | cut -c1-12), bench copy only)"
            else
              say "  PATCH FAILED: could not fetch EssentialsX core (addons will still CNFE)"
            fi
          fi
          say "  pluginuri pe server: $pn (din $src_plugins)"
        else
          # The honest line. The local jars are gitignored, so this run measures
          # a server whose plugins/ directory is EMPTY, and the receipt must say
          # so in the same breath as the number, or the number will be read as
          # "Arclight with plugins" when it is "Arclight without them".
          say "  pluginuri pe server: 0 -- NO PLUGIN JAR IS IN THIS CHECKOUT ($PWD)"
          say "  CAVEAT: this row measures mods only. Fourteen plugin jars are"
          say "  gitignored in bench/lineup/srv-live/plugins and a runner cannot"
          say "  fetch them; the number below is NOT a mods-plus-plugins number."
          echo "PLUGINS-MISSING: row=$name" | tee -a "$RECEIPT"
        fi
      fi
      # The owner's mods do not boot on Arclight out of the box: ModernFix and
      # Arclight both rewrite BreakBlockGoal and only one may. The switch that
      # resolves it is ModernFix's own, and it goes in before java starts. See
      # tools/ci/hybrid_mod_fixes.py for the log line this came from.
      python3 tools/ci/hybrid_mod_fixes.py --dir "$dir" --cell "arclight-1025" \
        || say "  AVERTISMENT: hybrid_mod_fixes.py a eșuat; rularea continuă fără fix"

      # THE PERFORMANCE PROFILE, AND WHY IT IS PER-ROW RATHER THAN ALWAYS ON.
      # -------------------------------------------------------------------
      # The owner asked for the fastest server that survives a day of survival
      # and roleplay, not for vanilla. These are the settings that move a tick,
      # tier `fast`: view distance, simulation distance, entity activation,
      # item merging, autosave spreading, max-tick-time off. The last one is the
      # difference between a server that survives a bad autosave and one that
      # dies to its own watchdog.
      #
      # It is applied only to rows whose name ends in -perf, so the plain rows
      # keep measuring the same server this project has measured all week and
      # the difference between two rows is the profile and nothing else.
      case "$name" in
        *-perf)
          say "  profil de performanță: tier ${PERF_TIER:-fast}"
          python3 tools/ci/perf_profile.py --tier "${PERF_TIER:-fast}" --dir "$dir" \
            | sed 's/^/    /' | tee -a "$RECEIPT"
          ;;
      esac
      if [ "$with_mod" = "yes" ]; then
        # SEARCH, DO NOT ASSUME ONE PATH.
        # lineup-modjar/ is in .gitignore, and the build step publishes its
        # diagnostic with `git pull --rebase --autostash`. autostash does not
        # restore IGNORED files, so a jar built two steps earlier can be gone by
        # the time this line runs. That is how a run whose build step printed
        # the jar's 1,561,576 bytes ended with "moduri pe server: 0 / FARA jar
        # de mod -- ar fi Arclight simplu".
        #
        # The build writes it in two places, neither of them tracked. Look in
        # both, and print which one was used.
        # #671 proved the picked jar had `asm classes=0`: the first candidate
        # (lineup-modjar/) can be a pre-ASM build, and the agent dies with
        # NoClassDefFoundError on ClassVisitor. Prefer the first candidate that
        # actually CONTAINS org/objectweb/asm; fall back to any non-empty one.
        MODJAR=""
        MODJAR_ASM=0
        for cand in lineup-modjar/oxihybrid-core.jar mods/oxihybrid-core/build/libs/oxihybrid-core-0.1.0.jar mods/oxihybrid-core/build/libs/oxihybrid-core.jar; do
          if [ -s "$cand" ]; then
            n=$(unzip -l "$cand" 2>/dev/null | grep -c "org/objectweb/asm/")
            if [ "$n" -gt 0 ]; then MODJAR="$cand"; MODJAR_ASM=$n; break; fi
            if [ -z "$MODJAR" ]; then MODJAR="$cand"; MODJAR_ASM=0; fi
          fi
        done
        if [ -n "$MODJAR" ]; then
          cp -f "$MODJAR" "$dir/mods/oxihybrid-core.jar"
          say "  mod: oxihybrid-core.jar (din $MODJAR)"
          # #666 proved the premain RUNS but dies with NoClassDefFoundError on
          # org/objectweb/asm/ClassVisitor. The agent flag points at THIS copy,
          # so the receipt must say whether the copy actually carries the ASM
          # classes and the Premain-Class manifest -- otherwise "the jar has
          # asm" and "the agent cannot see asm" stay equally true.
          _asm_n=$(unzip -l "$dir/mods/oxihybrid-core.jar" 2>/dev/null | grep -c "org/objectweb/asm/")
          _pre=$(unzip -p "$dir/mods/oxihybrid-core.jar" META-INF/MANIFEST.MF 2>/dev/null | tr -d "\r" | grep -c "Premain-Class:")
          say "  agent jar: asm classes=${_asm_n} Premain-Class=${_pre} (sha $(sha256sum "$dir/mods/oxihybrid-core.jar" | cut -c1-12))"
        else
          say "  FARA jar de mod -- ar fi Arclight simplu, deci sar peste"
          continue
        fi
      fi
      ;;
  esac

  # Diagnostic-only control. This changes the network protocol and workload;
  # it is not comparable as an optimization or a capacity measurement.
  # Workflow-command notice: lands in the API annotations straight from the step log.
  echo "::notice title=pre-start config::view-distance=$(grep -a '^view-distance=' "$dir/server.properties" | cut -d= -f2) simulation-distance=$(grep -a '^simulation-distance=' "$dir/server.properties" | cut -d= -f2) override=${HOLD_VIEW_DISTANCE:-none}"
  # Single-setting A/B override (one arm changes only view-distance). Printed so the receipt names it.
  if [ -n "${HOLD_VIEW_DISTANCE:-}" ]; then
    case "$HOLD_VIEW_DISTANCE" in
      [0-9]|[0-9][0-9]) sed -i "s/^view-distance=.*/view-distance=$HOLD_VIEW_DISTANCE/" "$dir/server.properties"
        say "  CONFIG A/B: view-distance=$HOLD_VIEW_DISTANCE (only setting changed; simulation-distance unchanged)" ;;
      *) say "  INVALID CONFIG: HOLD_VIEW_DISTANCE must be an integer, got '$HOLD_VIEW_DISTANCE'"; exit 1 ;;
    esac
  fi
  if [ "${HOLD_DIAG_DISABLE_COMPRESSION:-0}" = "1" ]; then
    sed -i 's/^network-compression-threshold=.*/network-compression-threshold=-1/' "$dir/server.properties"
    say "  DIAGNOSTIC: network compression disabled; different workload, not an A/B performance result"
  fi

  # Optional byte-verified copy of a STOPPED throwaway benchmark fixture.
  # Never use a live world: this overwrites worlds/plugin/config directories.
  if [ -n "${HOLD_BENCH_FIXTURE:-}" ]; then
    python3 tools/ci/bench_fixture.py restore "$HOLD_BENCH_FIXTURE" "$dir" \
      || { say "  INVALID: benchmark fixture could not be verified"; continue; }
    say "  benchmark fixture: restored and verified"
  fi

  # Artificially frequent autosaves for the isolated region-codec benchmark,
  # applied equally to A and B after profile setup. Never touches a live world.
  if [ "${HOLD_DIAG_REGION_AUTOSAVE:-0}" = 1 ]; then
    if [ -z "${HOLD_BENCH_FIXTURE:-}" ]; then
      say "  INVALID: region autosave experiment requires isolated fixture"; continue
    fi
    python3 - "$dir/bukkit.yml" <<'PY_REGION'
import sys, yaml
p = sys.argv[1]
with open(p) as f: doc = yaml.safe_load(f) or {}
doc.setdefault('ticks-per', {})['autosave'] = 400
with open(p, 'w') as f: yaml.safe_dump(doc, f, sort_keys=False)
PY_REGION
    say "  DIAGNOSTIC: autosave every 400 ticks, both arms; not representative of default"
  fi

  if [ "${HOLD_DIAG_ACTION_OPS:-0}" = 1 ]; then
    if [ -z "${HOLD_BENCH_FIXTURE:-}" ]; then say "  INVALID: action ops require isolated fixture"; continue; fi
    python3 - "$dir/ops.json" <<'PY_ACTION_OPS'
import hashlib, json, sys, uuid
names = [f'OxiBots{i}00' for i in range(4)]
rows = []
for name in names:
    digest = bytearray(hashlib.md5(('OfflinePlayer:' + name).encode('utf8')).digest())
    digest[6] = (digest[6] & 15) | 48
    digest[8] = (digest[8] & 63) | 128
    rows.append({'uuid': str(uuid.UUID(bytes=bytes(digest))), 'name': name, 'level': 4, 'bypassesPlayerLimit': False})
with open(sys.argv[1], 'w') as f: json.dump(rows, f)
PY_ACTION_OPS
    say "  DIAGNOSTIC: first bot per shard is operator, both arms, disposable world only"
  fi

  if [ "${HOLD_DIAG_MCMT_QUIET_ASYNC:-0}" = 1 ]; then
    if [ -z "${HOLD_BENCH_FIXTURE:-}" ]; then say "  INVALID: MCMT logging setting requires fixture"; continue; fi
    # Both arms retain defaultOperation=block: suppress only a per-access WARN
    # and debug stack, which otherwise writes hundreds of MB and dominates IO.
    cat > "$dir/arclight.conf" <<'ARCLIGHT_CONFIG'
async-catcher {
  warn = false
  dump = false
  defaultOperation = block
}
ARCLIGHT_CONFIG
    say "  DIAGNOSTIC: async-catcher logging disabled in both arms; blocking remains enabled"
  fi

  # Experimental MCMT configuration leaves only entity tick parallelism on.
  # Other independent switches stay off; no chunk timeout or regen hacks.
  if [ "${HOLD_DIAG_MCMT_ENTITY_ONLY:-0}" = 1 ]; then
    if [ -z "${HOLD_BENCH_FIXTURE:-}" ] || [ ! -f "$dir/mods/experimental-mcmt.jar" ]; then
      say "  INVALID: MCMT diagnostic requires fixture and candidate"; continue
    fi
    mkdir -p "$dir/config"
    cat > "$dir/config/jmt_mcmt-common.toml" <<'MCMT_CONFIG'
[general]
disabled = false
[general.parallelism]
paraMax = 2
paraMaxMode = "Standard"
[world]
disableWorld = true
disableWorldPostTick = true
[world.chunk]
disableMultiChunk = true
[entity]
disableEntity = false
[te]
disableTileEntity = true
[misc]
disableEnvironment = true
disableChunkProvider = true
MCMT_CONFIG
    say "  DIAGNOSTIC: MCMT only entity tick parallelism; not validated for production"
  fi

  # Isolated Lithium experiment only. Never apply to a live server: this tests
  # whether an Arclight/Lithium class-map conflict is affected by one toggle.
  if [ "${HOLD_DIAG_LITHIUM_ENTITY_FILTER_OFF:-0}" = 1 ]; then
    if [ -z "${HOLD_BENCH_FIXTURE:-}" ] || [ ! -f "$dir/mods/experimental-lithium.jar" ]; then
      say "  INVALID: Lithium diagnostic requires a restored fixture and candidate jar"
      continue
    fi
    mkdir -p "$dir/config"
    printf '%s\n' 'mixin.collections.entity_filtering=false' > "$dir/config/lithium-mixins.properties"
    say "  DIAGNOSTIC: Lithium entity filtering disabled; not validated for production"
  fi

  # Explicit, isolated experiment: compare one tracker allocation rule, not
  # the entire experimental mod. A restored fixture and candidate are required.
  if [ "${HOLD_DIAG_LITHIUM_TRACKER_ONLY:-0}" = 1 ]; then
    if [ -z "${HOLD_BENCH_FIXTURE:-}" ] || [ ! -f "$dir/mods/experimental-lithium.jar" ] || [ "${HOLD_DIAG_LITHIUM_ENTITY_FILTER_OFF:-0}" = 1 ]; then
      say "  INVALID: tracker-only diagnostic requires a fixture and candidate, without another Lithium profile"
      continue
    fi
    mkdir -p "$dir/config"
    cp experiments/lithium/tracker-only.properties "$dir/config/lithium-mixins.properties"
    say "  DIAGNOSTIC: Lithium tracker-only profile; not validated for production"
  fi

  size=$(stat -c%s "$dir/server.jar" 2>/dev/null || echo 0)
  # A soft 404 is HTML and is not a zip at all: that is the case this check
  # exists for. Beyond that, the only honest test of "is a server" is whether
  # java boots it -- the boot step below decides that, and it fails loudly.
  # Fabric's launcher is a 639-byte stub with a manifest pointing at libraries
  # fetched at install time; a size or entry-count rule rejected it twice while
  # the file was perfectly runnable.
  python3 - "$dir/server.jar" <<'PY' || { say "  fișierul nu e un jar"; continue; }
import sys, zipfile
try:
    names = zipfile.ZipFile(sys.argv[1]).namelist()
except Exception:
    sys.exit(1)
sys.exit(0 if "META-INF/MANIFEST.MF" in names else 1)
PY
  say "  jar: $size bytes"

  # --- boot -------------------------------------------------------------
  start=$(date +%s)
  # HEAP, AND WHY IT IS NOT A DETAIL
  # --------------------------------
  # This ran at -Xms1024M -Xmx1024M for every server at every player count. A
  # hundred players on a modded hybrid in one gigabyte is not a tuning choice,
  # it is a shortage: the collector spends the hold window reclaiming, and the
  # "GC: pauses 214 total 3059 ms" in the 100-player receipt is that shortage
  # showing up in the only place it can.
  #
  # JAVA_XMX lets a run choose the heap, so the same job can measure the same
  # servers with and without the standard flags. Default stays 1024M: changing
  # it silently would make every earlier receipt incomparable.
  JAVA_XMX="${JAVA_XMX:-1024M}"
  JAVA_XMS="${JAVA_XMS:-$JAVA_XMX}"
  JAVA_EXTRA="${JAVA_EXTRA:-}"
  # All jvm_flags sets use a fixed heap; JAVA_XMS is not passed to Java.
  say "  heap: $JAVA_XMX..$JAVA_XMX ${JAVA_EXTRA:+(+ extra flags)}"

  # THE SERVER AND THE BOTS MUST NOT SHARE A CORE SET.
  # ------------------------------------------------
  # Without this, the same configuration produced 69 held in one run and 50 in
  # another, while an earlier run of it held 100. Java takes 1.5-1.8 of four
  # cores and a hundred mineflayer clients in one Node process take the rest,
  # so each slows the other and whichever gives first is luck. That spread is
  # larger than any effect being measured, which is how a benchmark stops being
  # one.
  #
  # Half the cores each, when there are at least four. Under three cores the
  # split would leave the server with one core and produce a different, worse
  # artefact, so pinning is skipped and the receipt says so.
  SERVER_CPUS="${SERVER_CPUS:-}"
  BOT_CPUS="${BOT_CPUS:-}"
  if [ -z "$SERVER_CPUS" ] && [ -z "$BOT_CPUS" ]; then
    ncpu=$(nproc 2>/dev/null || echo 1)
    if [ "$ncpu" -ge 4 ]; then
      half=$((ncpu / 2))
      SERVER_CPUS="0-$((half - 1))"
      BOT_CPUS="$half-$((ncpu - 1))"
    fi
  fi
  pin_server=""; pin_bots=""
  if [ -n "$SERVER_CPUS" ] && command -v taskset >/dev/null 2>&1; then
    pin_server="taskset -c $SERVER_CPUS"
    pin_bots="taskset -c $BOT_CPUS"
    if [ "$SERVER_CPUS" = "$BOT_CPUS" ]; then
      say "  nuclee: server $SERVER_CPUS, boți $BOT_CPUS (comune)"
    else
      say "  nuclee: server $SERVER_CPUS, boți $BOT_CPUS (afinitate declarată; verificați suprapunerea)"
    fi
  else
    say "  nuclee: nefixate -- serverul și boții se încetinesc reciproc, iar"
    say "           diferențele dintre rulări pot fi mai mari decât efectul măsurat"
  fi

  # THE FLAGS COME FROM ONE FILE, AND THE RECEIPT SAYS WHICH SET RAN.
  # Every earlier receipt here was produced with -XX:+UseG1GC and no tuning --
  # G1 defaults to a ~5% young generation, and a Minecraft tick is almost entirely
  # short-lived objects. The 87 pauses / 2023 ms in the 100-player receipt is that
  # default, not a shortage. tools/ci/jvm_flags.sh holds both sets so an A/B is a
  # measurement and not an opinion.
  # AIKAR IS THE DEFAULT NOW, AND THE A/B IS WHY.
  # `plain` stays available so every earlier receipt remains comparable, and so
  # the comparison can be re-run. But shipping the untuned set as the default
  # meant every number this project produced was measured on a collector that
  # pauses once or twice a second -- 87 pauses in six minutes at 100 players.
  JVM_FLAGS_SET="${JVM_FLAGS_SET:-aikar}"
  # shellcheck disable=SC1091
  source tools/ci/jvm_flags.sh
  FLAGS=$(jvm_flags "$JVM_FLAGS_SET" "$JAVA_XMX") || { say "  bad JVM_FLAGS_SET"; continue; }
  # Explicitly opt-in benchmark arm only; never use this as a default.
  if [ "${HOLD_BENCH_GC:-}" = "shenandoah" ]; then
    FLAGS="-XX:+UnlockExperimentalVMOptions -XX:+UseShenandoahGC -XX:+AlwaysPreTouch -XX:+DisableExplicitGC -XX:+ParallelRefProcEnabled -Xms$JAVA_XMX -Xmx$JAVA_XMX"
    say "  jvm: DIAGNOSTIC Shenandoah (not shipped)"
  elif [ -n "${HOLD_BENCH_GC:-}" ]; then
    say "  INVALID: unknown diagnostic GC"; continue
  else
    say "  jvm: $JVM_FLAGS_SET ($(echo "$FLAGS" | wc -l) flags)"
  fi
  if [ "${HOLD_JFR:-0}" = 1 ]; then
    # Fail-safe: pe un JVM fara JFR optiunea necunoscuta e IGNORATA, nu ucide
    # boot-ul — un flag de profilare nu are voie sa transforme un rand verde
    # in SERVER-REFUSED (rulat si murit la prima incercare).
    # JAVA 8 REZOLVĂ FILENAME-UL RELATIV FAȚĂ DE CWD-UL SERVERULUI (ucide
    # VM-ul cu "Failure when starting JFR on_create_vm_3" pe cale inexistentă,
    # annotations 2026-12-30). Cale absolută, calculată din $dir.
    JFR_PATH="$(cd "$dir" && pwd)/server.jfr"
    FLAGS="$FLAGS
-XX:+IgnoreUnrecognizedVMOptions
-XX:StartFlightRecording=filename=$JFR_PATH,dumponexit=true,maxsize=512m"
    say "  jfr: pornit -> $dir/server.jfr (dumponexit, fail-safe)"
  fi
  # Only this disposable experiment needs a console for repeatable save-all
  # commands while players are connected. Opening the FIFO read/write first
  # prevents either side blocking; never applied to ordinary benchmark rows.
  # LAUNCH MODE v3 (after v2's libraries-only patch still died): put guava31
  # FIRST on the classpath and launch WITHOUT -jar. The app classloader scans
  # -cp left to right, so ImmutableMap comes from guava31 no matter where the
  # old copy hides (bundled inside server.jar, forge universal, ...). Main
  # class from the jar MANIFEST (probe 51044986084): v3 tried
  # net.minecraft.server.Main = ClassNotFoundException (1.16.5 has no such
  # class; Mohist's real entry is net.minecraftforge.server.ServerMain).
  # TICK p50 ON THE CURRENT BUILD (owner order, 2026-12-23): the -50% tick
  # record came from an old A/B and the hold never repeated it, so RAPORT
  # carried no ms/tick. TickAgent instruments MinecraftServer.func_71217_p
  # (SRG names are stable on 1.16.5) and writes start_epoch_ms,duration_ns
  # for every tick; the receipt prints p50/p95 from that CSV.
  TICK_FLAG=""
  OUTABS=$(cd "$OUT" && pwd)
  TICKJAR="$OUTABS/tick-agent.jar"
  TICKCSV="$OUTABS/ticks.csv"
  if [ ! -s "$TICKJAR" ]; then
    bash tools/ci/tick_agent/build.sh "$OUTABS/ta" >/dev/null 2>&1 || true
    [ -s "$OUTABS/ta/tick-agent.jar" ] && cp -f "$OUTABS/ta/tick-agent.jar" "$TICKJAR"
  fi
  if [ -s "$TICKJAR" ]; then
    # A leftover csv made premain throw FileAlreadyExistsException and the JVM
    # exited before the server started (#673). The recorder now truncates too;
    # this clears any path a previous step in the same workspace wrote.
    rm -f "$TICKCSV"
    TICK_FLAG="-javaagent:$TICKJAR=$TICKCSV"
    say "  tick-agent: pornit ($TICKJAR)"
  else
    say "  tick-agent: BUILD ESUAT (fara ms/tick in rularea asta)"
  fi
  if [ -n "${MOHIST_GUAVA_JAR:-}" ]; then
    # server.jar bare = correct AFTER the launch's `cd "$dir"`; guava entry
    # must be absolute (see mohist_build). Main-Class from the jar MANIFEST.
    # v6 (A/B 51050130153's stdout): Mohist REFUSES a bare -cp launch and
    # tells us the fix itself -- "you also need to specify
    # -javaagent:<mohist jar> flag". The agent (Premain-Class JarLoader)
    # captures Instrumentation so ServerMain can appendToSystemClassLoaderSearch
    # its libraries; APPEND keeps our -cp guava31 FIRST in the search order,
    # so ImmutableMap still comes from guava31.
    # THE OWN ASM GATE (OxiAgent): -javaagent next to Mohist's, only when the
    # mod jar is in the row (with_mod rows). Mixin doors are dead on Mohist
    # (50/100 and 43/100 vs 91-100 off) -- this is the replacement seam.
    OXI_AGENT=""
    [ -s "$dir/mods/oxihybrid-core.jar" ] && OXI_AGENT="-javaagent:mods/oxihybrid-core.jar"
    row_launch="-javaagent:server.jar $OXI_AGENT $TICK_FLAG -cp $MOHIST_GUAVA_JAR${MOHIST_FAIL_JAR:+:$MOHIST_FAIL_JAR}:server.jar net.minecraftforge.server.ServerMain"
    say "  launch: -javaagent + -cp guava31+failureaccess-first (v7)"
  else
    row_launch="$TICK_FLAG -jar server.jar"
  fi
  if [ "${HOLD_DIAG_REGION_AUTOSAVE:-0}" = 1 ]; then
    rm -f "$dir/region-console.fifo"
    mkfifo "$dir/region-console.fifo"
    exec 8<>"$dir/region-console.fifo"
    ( cd "$dir" && exec $pin_server java $FLAGS $JAVA_EXTRA $MOHIST_GUAVA_FLAG \
        -Xlog:gc*:file="$PWD/gc.log":time,uptime,level,tags \
        $row_launch nogui < region-console.fifo > stdout.log 2>&1 ) &
  else
    ( cd "$dir" && exec $pin_server java $FLAGS $JAVA_EXTRA $MOHIST_GUAVA_FLAG \
        -Xlog:gc*:file="$PWD/gc.log":time,uptime,level,tags \
        $row_launch nogui > stdout.log 2>&1 ) &
  fi
  pid=$!
  booted=0
  died=0
  for _ in $(seq 1 300); do
    if grep -qa 'Done (' "$dir/stdout.log" "$dir/logs/latest.log" 2>/dev/null; then
      booted=$(( $(date +%s) - start )); break
    fi
    kill -0 "$pid" 2>/dev/null || {
      say "  procesul a murit înainte de Done"
      # CAUZA CITIBILA FĂRĂ ARTIFACT (blob host = EOF la outage): primele
      # linii cu Vină din stdout.log merg ca ::error -> annotations API.
      # 5 linii + linia de CAUZĂ (VM init eșuat afișează motivul PE LINIA URMĂTOARE)
      grep -am5 -aE "Unrecognized|Invalid|Exception|Error|FATAL|space for|heap|agent|Failed|failed|JFR|Could not" "$dir/stdout.log" 2>/dev/null \
        | cut -c1-300 | while IFS= read -r l; do echo "::error title=boot-tail::$l"; done
      echo "::error title=boot-last::$(tail -c 400 "$dir/stdout.log" 2>/dev/null | tr '\n' '|' | cut -c1-320)"
      died=1; break; }
    sleep 2
  done

  # ASYNC-PROFILER (Apache-2.0, GitHub Releases — vede și frame-urile NATIVE
  # din .so-urile noastre, ceea ce spark/JVM nu poate). Un sampler în fundal:
  # se atașează la pid, eșantionează HOLD_ASPROF secunde (cpu), scrie stive
  # collapsed în row (grep-abil în receipt: cota `oxi_`).
  # Gate-ul e CONSEMnat: run-ul 52850743308 a bootat (77s) dar sampler-ul a
  # lipsit, fără nicio urmă — gate-ul devine o linie în annotations.
  echo "::notice title=asprof-decision::booted=$booted died=$died HOLD_ASPROF=${HOLD_ASPROF:-UNSET} OUTABS=${OUTABS:-UNSET}"
  if [ "$booted" -gt 0 ] && [ "${HOLD_ASPROF:-0}" != "0" ] && [ "$died" != 1 ]; then
    ASPT="${HOLD_ASPROF}"
    APD="$OUTABS/asprof"
    if [ ! -s "$APD/asprof" ]; then
      mkdir -p "$APD"
      if curl -fsSL --retry 2 -o "$APD/ap.tar.gz" \
           "https://github.com/async-profiler/async-profiler/releases/download/v4.6/async-profiler-4.6-linux-x64.tar.gz"; then
        tar -xzf "$APD/ap.tar.gz" -C "$APD" --strip-components=1
        echo "::notice title=asprof-extract::$(ls "$APD" 2>/dev/null | head -6 | tr '\n' ' ')"
      else
        echo "::error title=asprof-curl::download esuat (fara profil)"
        rm -rf "$APD"
      fi
    fi
    # layout-ul tar-ului poate muta asprof (root sau bin/): îl căutăm, nu îl
    # presupunem.
    APB=""
    if [ -s "$APD/asprof" ]; then APB="$APD/asprof";
    else APB=$(find "$APD" -maxdepth 3 -type f -name asprof 2>/dev/null | head -1); fi
    echo "::notice title=asprof-bin::APB=${APB:-GOL} size=$(stat -c%s "${APB:-/dev/null}" 2>/dev/null)"
    if [ -n "$APB" ]; then
      sudo sysctl -w kernel.yama.ptrace_scope=0 >/dev/null 2>&1 || true
      say "  asprof: ${ASPT}s cpu -> $dir/asprof.txt"
      echo "::notice title=asprof-start::pid=$pid durata=${ASPT}s iesire=$dir/asprof.txt"
      ( "$APB" -d "$ASPT" -o collapsed -f "$dir/asprof.txt" "$pid" >"$dir/asprof.log" 2>&1 )
      rc=$?
      [ -s "$dir/asprof.txt" ] \
        && echo "::notice title=asprof-done::asprof.txt=$(stat -c%s "$dir/asprof.txt") bytes rc=$rc" \
        || echo "::error title=asprof-fail::rc=$rc log=$(tail -c 200 "$dir/asprof.log" 2>/dev/null | tr '\n' '|')"
    fi
  fi

  # GUAVA PATCH RETRY (mohist rows): died before Done and we have the modern
  # jar -> overwrite EVERY libraries/**/guava-*.jar with it and relaunch once.
  # Covers launchers that re-verify the pre-seeded file and put Guava 20 back.
  if [ "$booted" -eq 0 ] && [ "$died" = 1 ] && [ -n "${MOHIST_GUAVA_JAR:-}" ]; then
    n_g=0
    while IFS= read -r g; do
      [ -f "$g" ] || continue
      if cp -f "$MOHIST_GUAVA_JAR" "$g" 2>/dev/null; then
        n_g=$((n_g+1))
        say "  guava patch: ${g#"$dir/"} <- guava31"
      fi
    done < <(find "$dir/libraries" -name 'guava-*.jar' 2>/dev/null)
    if [ "$n_g" -gt 0 ]; then
      say "  guava patch: $n_g jaruri rescrise; re-pornire o dată"
      rm -f "$dir/stdout.log"
      ( cd "$dir" && exec $pin_server java $FLAGS $JAVA_EXTRA $MOHIST_GUAVA_FLAG \
          -Xlog:gc*:file="$PWD/gc.log":time,uptime,level,tags \
          $row_launch nogui > stdout.log 2>&1 ) &
      pid=$!
      for _ in $(seq 1 300); do
        if grep -qa 'Done (' "$dir/stdout.log" "$dir/logs/latest.log" 2>/dev/null; then
          booted=$(( $(date +%s) - start )); break
        fi
        kill -0 "$pid" 2>/dev/null || { say "  procesul a murit din nou (după guava patch)"; break; }
        sleep 2
      done
    fi
  fi

  if [ "$booted" -eq 0 ]; then
    say "  NU A BOOTAT -- nu se măsoară jucători pe el"
    # The last four lines of a Fabric crash are Knot.init frames -- the bottom
    # of the stack, which says nothing about why. The reason is the first
    # "Caused by" or the first line carrying an exception class name.
    grep -am3 -E "Caused by|Exception|Error:" "$dir/stdout.log" 2>/dev/null \
      | cut -c1-200 | sed 's/^/    cauza: /' | tee -a "$RECEIPT"
    grep -aoE "Fail to launch|Critical injection failure|ExceptionInInitializerError|UnsupportedClassVersionError|NoSuchMethodError|ClassNotFoundException" \
      "$dir/stdout.log" 2>/dev/null | sort | uniq -c | head -3 | sed 's/^/    tip: /' | tee -a "$RECEIPT"
    tail -4 "$dir/stdout.log" 2>/dev/null | cut -c1-150 | sed 's/^/    coada: /' | tee -a "$RECEIPT"
    # THE FIRST FRAME THAT NAMES A CLASS IS THE ANSWER.
    # "NoSuchMethodError at MainMixin.java:92" says where it broke, not what was
    # missing -- the frame above it names the absent method. Every previous
    # failure I explained from a 4-line tail was a guess. Publish the throwable:
    # its header line plus the frames in our own package, nothing from the JVM.
    {
      echo "    --- throwable (what was actually missing) ---"
      grep -aE "NoSuchMethodError|NoClassDefFoundError|NoSuchFieldError|IncompatibleClassChangeError|AbstractMethodError|ExceptionInInitializerError|MixinApplyError|MixinTransformerError" \
        "$dir/stdout.log" 2>/dev/null | head -6 | cut -c1-400 | sed 's/^/    X /'
      grep -aE "^\s+at (ro\.oxihybrid|net\.minecraft\.server\.Main)" "$dir/stdout.log" 2>/dev/null \
        | head -8 | cut -c1-300 | sed 's/^/    at /'
    } | tee -a "$RECEIPT"
    # dumponexit NU apucă la kill (run 52854343999: procesul n-a ajuns la
    # shutdown summary) — dump EXPLICIT al recording-ului înainte de kill.
    if [ "${HOLD_JFR:-0}" = 1 ]; then
      JAVA_BIN=$(tr '\0' ' ' < /proc/$pid/cmdline 2>/dev/null | grep -aoE '(^| )(java|java[0-9]*)' | head -1 || echo java)
      JCMD_BIN=$(dirname "$(command -v "$JAVA_BIN" 2>/dev/null || echo java)")/jcmd
      "$JCMD_BIN" $pid JFR.dump filename="$dir/server-dump.jfr" >/dev/null 2>&1 \
        && echo "::notice title=jfr-dump::ok ($(stat -c%s "$dir/server-dump.jfr" 2>/dev/null) bytes)" \
        || echo "::notice title=jfr-dump::eșuat (jcmd/JVM incompat) — rămâne dumponexit"
    fi
    kill "$pid" 2>/dev/null; wait "$pid" 2>/dev/null
    say ""
    continue
  fi
  say "  BOOT: Done în ${booted}s"
  server_affinity=$(awk '/^Cpus_allowed_list:/ {print $2}' "/proc/$pid/status" 2>/dev/null || true)
  say "  SERVER_AFFINITY actual=${server_affinity:-unavailable}"
  if [ "${HOLD_LOOPBACK_ONLY:-0}" = 1 ]; then
    if ! command -v ss >/dev/null 2>&1; then
      say "  INVALID: ss is required to verify the loopback-only listener"
      kill "$pid" 2>/dev/null || true
      wait "$pid" 2>/dev/null || true
      continue
    fi
    listeners=$(ss -H -ltn 'sport = :25565' 2>/dev/null | awk '{print $4}')
    if [ "$listeners" != "127.0.0.1:25565" ] && [ "$listeners" != "[::ffff:127.0.0.1]:25565" ]; then
      say "  INVALID: expected only IPv4 loopback; observed ${listeners:-no listener}"
      kill "$pid" 2>/dev/null || true
      wait "$pid" 2>/dev/null || true
      continue
    fi
    say "  NETWORK: Minecraft listener verified as loopback-only; observed $listeners"
  fi

  if [ "${HOLD_JVM_FLAGS_SNAPSHOT:-0}" = 1 ]; then
    flag_file="$dir/jvm-flag.txt"
    flag_output="$dir/jvm-flags-output.txt"
    if ! command -v jcmd >/dev/null 2>&1; then
      printf 'INVALID: jcmd is unavailable\n' > "$flag_file"
    else
      jcmd "$pid" VM.flags -all > "$flag_output" 2>&1
      jcmd_status=$?
      flag_line=$(grep -aE '^[[:space:]]*bool[[:space:]]+ParallelRefProcEnabled[[:space:]]*=' "$flag_output" | tail -1 || true)
      region_line=$(grep -aE '^[[:space:]]*size_t[[:space:]]+G1HeapRegionSize[[:space:]]*=' "$flag_output" | tail -1 || true)
      if [ -n "$flag_line" ]; then
        printf '%s\n' "$flag_line" > "$flag_file"
        say "  JVM_FLAG: $flag_line"
        if [ -n "$region_line" ]; then
          printf '%s\n' "$region_line" >> "$flag_file"
          say "  JVM_FLAG: $region_line"
        fi
      else
        jcmd_detail=$(tail -5 "$flag_output" | tr '\n' ' ' | cut -c1-400)
        printf 'INVALID: jcmd status=%s; ParallelRefProcEnabled line missing; detail=%s\n' "$jcmd_status" "${jcmd_detail:-no jcmd output}" > "$flag_file"
        say "  INVALID: jcmd did not report ParallelRefProcEnabled (status=$jcmd_status)"
      fi
      rm -f "$flag_output"
    fi
  fi

  # --- hold with mineflayer ---------------------------------------------
  # The holder is a FILE IN THE REPO, not a heredoc inside a workflow. It used
  # to be written by the workflow into /tmp/bot, so any job that did not run
  # that exact step -- including fetch.yml, which is the only workflow GitHub
  # dispatch actually registered -- ran `node hold.js` against a directory with
  # no hold.js in it. Node exited with a stack trace, the receipt said "botul
  # n-a scris nimic", and the server was blamed for a missing file.
  # NODE_PATH HAS TO POINT AT THE node_modules, NOT AT ITS PARENT.
  #
  # The workflow installs mineflayer into /tmp/bot/node_modules and exports
  # NODE_PATH=/tmp/bot. Node resolves modules by walking up from the script's
  # own directory looking for a *node_modules* folder, and NODE_PATH entries
  # are searched the same way -- an entry that is one level too high finds
  # nothing, and the runner reports "Cannot find module 'mineflayer'" while the
  # module sits one directory away. Three servers booted, three bot launches
  # died on that, and the receipt recorded it as "the bot said nothing".
  if [ -z "${NODE_PATH:-}" ] && [ -d /tmp/bot/node_modules ]; then
    export NODE_PATH=/tmp/bot/node_modules
  fi
  # A VERDICT SAYS WHERE IT BREAKS. THIS SAYS WHAT IT COSTS.
  #
  # Until now every receipt had one kind of number -- how many bots stayed
  # connected -- and no CPU and no memory. "Lower CPU, lower memory, more
  # players" cannot be answered from a player count, and GC pause totals are
  # not CPU: a server can burn four cores and pause 200 ms, or use one core and
  # pause three seconds. sample_proc.sh reads the kernel's own accounting for
  # this pid; resource_stats.py reports the median of the steady-state window.
  bash tools/ci/sample_proc.sh "$pid" "$dir/resource.tsv" &
  samp_pid=$!

  # ONE NODE PROCESS PER HANDFUL OF BOTS.
  # -------------------------------------
  # A hundred mineflayer clients in a single Node process is one thread doing a
  # hundred handshakes, a hundred keepalives and a hundred chunk reads. That
  # process was competing with the server for cores and, worse, could not use
  # more than one core itself -- so the client side was a bottleneck being
  # reported as a server limit.
  #
  # BOT_PROCS splits the population across processes that each own one core of
  # the bot core set. Default 4, and it is capped so a small population does
  # not pay for process startup it cannot use.
  procs="${BOT_PROCS:-4}"
  [ "$procs" -gt 1 ] || procs=1
  if [ "$PLAYERS" -lt "$procs" ]; then procs="$PLAYERS"; fi
  if [ -n "${RAMP:-}" ]; then
    # A ladder is one run per rung and must be split the same way as a single
    # hold, otherwise the two are not comparable.
    :
  fi
  # THE LADDER BELONGS TO THE WHOLE POPULATION, NOT TO EACH PROCESS.
  #
  # The first sharded run handed the full rung to every shard: four processes
  # times a hundred bots is "ceruți 400" in the receipt, against a server asked
  # for a hundred. Each process gets its own share of each rung instead, and the
  # per-shard ramp is what hold.js is given.
  shard_ramp() { # k -> comma list of that shard's share of every rung
    printf '%s' "$1" | awk -F, -v k="$2" -v n="$3" '{
      out = ""
      for (i = 1; i <= NF; i++) {
        t = $i + 0
        if (t <= 0) continue
        lo = int(t * k / n) + 1
        hi = int(t * (k + 1) / n)
        share = hi - lo + 1
        if (share < 0) share = 0
        out = out (out == "" ? "" : ",") share
      }
      print out
    }' <<< "$1"
  }

  say "  boți: $PLAYERS în $procs procese"
  : > "$dir/hold.raw.txt"
  # BANDWIDTH (horizon protocol, owner's criteria): loopback bytes before the
  # bots join. The bench runs every bot on this host, so `lo` carries exactly
  # the player traffic -- sampled here and again when the hold ends.
  lo0=$(awk '/^lo:/ {print $2+$10}' /proc/net/dev 2>/dev/null || echo 0)
  t0=$(date +%s)
  hold_pids=""
  for k in $(seq 0 $((procs - 1))); do
    lo=$(( PLAYERS * k / procs + 1 ))
    hi=$(( PLAYERS * (k + 1) / procs ))
    n=$(( hi - lo + 1 ))
    [ "$n" -gt 0 ] || continue
    # Each shard gets its own slice of the bot core set when there are enough
    # cores; otherwise they share the set and the OS schedules them.
    # Every shard must stay inside the declared bot CPU set even when fewer
    # cores than shards are available. Previously the empty default silently
    # let all four Node processes run on the server's cores as well.
    shard_pin=""
    if [ -n "${BOT_CPUS:-}" ] && command -v taskset >/dev/null 2>&1; then
      shard_pin="taskset -c $BOT_CPUS"
      set -- $BOT_CPUS
      bcpus=$(echo "$BOT_CPUS" | awk -F- '{print $2-$1+1}')
      if [ "${bcpus:-0}" -ge "$procs" ]; then
        b_first=$(echo "$BOT_CPUS" | awk -F- '{print $1}')
        b_last=$(echo "$BOT_CPUS" | awk -F- '{print $2}')
        span=$(( (b_last - b_first + 1) / procs ))
        [ "$span" -lt 1 ] && span=1
        c_lo=$(( b_first + k * span ))
        c_hi=$(( c_lo + span - 1 ))
        [ "$c_hi" -gt "$b_last" ] && c_hi=$b_last
        shard_pin="taskset -c $c_lo-$c_hi"
      fi
    fi
    # The shard's own ladder, and a name prefix so no two processes claim the
    # same username. Both are the difference between "the server refused" and
    # "the harness was wrong", and only one of those is worth a receipt line.
    if [ -n "${RAMP:-}" ]; then
      shard_ladder=$(shard_ramp "$RAMP" "$k" "$procs")
    else
      shard_ladder="$n"
    fi
    bot_script=hold.js
    if [ "${HOLD_DIAG_CLIENT:-mineflayer}" = protocol ]; then bot_script=protocol_hold.js; fi
    (
      cd tools/ci/bot && NODE_PATH="${NODE_PATH:-}" BOT_SHARD="s$k" MOTION="${MOTION:-idle}" \
        $shard_pin node "$bot_script" 127.0.0.1 25565 \
        "$n" "$SECONDS_TO_HOLD" "${name}-s$k" "$shard_ladder"
    ) >> "$dir/hold.raw.txt" 2>&1 &
    hold_pids="$hold_pids $!"
  done
  mcmt_dump_pid=""
  if [ "${HOLD_DIAG_MCMT_ENTITY_ONLY:-0}" = 1 ]; then
    ( sleep 50; timeout 15 jcmd "$pid" Thread.print > "$dir/mcmt-threads.txt" 2>&1 || true ) &
    mcmt_dump_pid=$!
  fi
  # THREAD DUMPS DURING A STALL.
  # The 6-second load run showed the server at 0% CPU while the bots reported a
  # 28 s keep_alive gap: the server thread is waiting, not computing, and
  # per-tick timing cannot say on what. Two dumps during the hold show the
  # Server thread's frame when it is not in a tick. Off unless requested.
  if [ "${HOLD_DIAG_STALL:-0}" = 1 ]; then
    ( sleep 40; timeout 15 jcmd "$pid" Thread.print > "$dir/stall-40.txt" 2>&1 || true
      sleep 50; timeout 15 jcmd "$pid" Thread.print > "$dir/stall-90.txt" 2>&1 || true ) &
  fi
  region_save_pid=""
  if [ "${HOLD_DIAG_REGION_AUTOSAVE:-0}" = 1 ]; then
    # Same deliberately save-heavy workload in both arms. Commands are issued
    # at 35s, 60s and 85s after bot launch, not during boot or shutdown.
    ( sleep 35; for n in 1 2 3; do
        printf 'save-all flush\n' >&8 || exit 1
        [ "$n" = 3 ] || sleep 25
      done ) &
    region_save_pid=$!
  fi
  profile_pid=""
  if [ "${PROFILE_STEADY:-0}" = "1" ]; then
    python3 tools/ci/steady_profile.py "$pid" "$dir" "$PLAYERS" "$procs" &
    profile_pid=$!
  fi
  # TRIGGERED DUMP: the fixed 40 s / 90 s dumps kept catching a healthy
  # server, because the silence lasts ~30 s inside a window nobody can
  # predict. The bots already print keepalive_gap_max_ms every 5 s; the first
  # line that crosses 20 s fires two thread dumps 8 s apart and stops. This
  # is the instrument that catches the moment instead of guessing it.
  trigger_pid=""
  if [ "${HOLD_DIAG_STALL:-0}" = 1 ]; then
    (
      for _ in $(seq 1 180); do
        if grep -aEq '"keepalive_gap_max_ms":([2-9][0-9]{4}|[0-9]{6})' "$dir/hold.raw.txt" 2>/dev/null; then
          say "  TRIGGERED dump: keepalive gap a trecut 20s"
          timeout 15 jcmd "$pid" Thread.print > "$dir/stall-triggered.txt" 2>&1 || true
          sleep 8
          timeout 15 jcmd "$pid" Thread.print > "$dir/stall-triggered-2.txt" 2>&1 || true
          break
        fi
        sleep 2
      done
    ) &
    trigger_pid=$!
  fi
  for hp in $hold_pids; do wait "$hp" 2>/dev/null || true; done
  [ -z "$trigger_pid" ] || wait "$trigger_pid" 2>/dev/null || true
  if [ -n "$mcmt_dump_pid" ]; then wait "$mcmt_dump_pid" 2>/dev/null || true; fi
  if [ -n "$region_save_pid" ]; then
    wait "$region_save_pid" 2>/dev/null || say "  INVALID: save command scheduling failed"
    exec 8>&-
    rm -f "$dir/region-console.fifo"
  fi
  if [ -n "$profile_pid" ]; then
    wait "$profile_pid" 2>/dev/null || true
    [ ! -f "$dir/steady-profile.txt" ] || cat "$dir/steady-profile.txt" | tee -a "$RECEIPT"
  fi
  lo1=$(awk '/^lo:/ {print $2+$10}' /proc/net/dev 2>/dev/null || echo 0)
  t1=$(date +%s)
  printf '%s %s %s %s\n' "$lo0" "$t0" "$lo1" "$t1" > "$dir/bw.txt"
  # The shards report independently; concatenating them keeps one HOLD_JSON per
  # shard so the numbers add up without pretending they were one population.
  cp -f "$dir/hold.raw.txt" "$dir/hold.txt"
  grep -a '^HOLD_JSON' "$dir/hold.txt" | sed 's/^HOLD_JSON //' > "$dir/hold.jsonl" || true

  # THE TICK, READ FROM WHAT THE SERVER ALREADY PRINTS.
  #
  # Every receipt until now carried boot time, CPU cores and RSS, and none of
  # those is what a player feels. A server can sit at 1.0 cores and still be at
  # 8 TPS because one thread IS the tick. "HELD all 100" says the sockets were
  # open, not that the world was running.
  #
  # Two signals need no console, no RCON, no plugin, and no FIFO that can hang:
  #   1. Bukkit forks (Arclight, CatServer) print "Can't keep up!" when the tick
  #      overruns. Its presence is a fact; its absence is a fact.
  #   2. Every bot's login time. A slow tick shows up as a slow login before it
  #      shows up anywhere else, and hold.js already records join_ms per rung.
  {
    echo "  == tick health (from the server's own log and the login times):"
    lag=$(grep -ac "Can't keep up" "$dir/stdout.log" 2>/dev/null || echo 0)
    if [ "$lag" -gt 0 ]; then
      echo "    Can't keep up: $lag occurrence(s) -- cumulative scheduling delay"
      # THE WORST ONE, NOT THE LAST ONE. The receipt printed tail -1 while the
      # parser below reported the maximum; in the 2G run tail -1 said 2030 ms
      # and the maximum was 29692 ms, so the two lines contradicted each other
      # and the receipt looked broken. Show both, each labelled.
      grep -a "Can't keep up" "$dir/stdout.log" | tail -1 | cut -c1-160 | sed 's/^/      ultima: /'
      grep -a "Can't keep up" "$dir/stdout.log" | sed -E 's/.*Running ([0-9]+)ms.*/\1 &/' \
        | sort -rn | head -1 | cut -c1-170 | sed 's/^/      cea mai rea: /'
    else
      echo "    Can't keep up: 0 -- absence of warnings does not prove no lag"
    fi
    # THE NUMBER THAT ACTUALLY DECIDES WHETHER PLAYERS FEEL LAG.
    # ---------------------------------------------------------
    # "Can't keep up: 0" is a count of complaints, not a measurement. The public
    # Paper test cited in docs/PLAN-O-ZI.md shows why that matters: TPS stayed
    # 20.0 at forty sprinting bots while single ticks spiked to 81.5 ms, and
    # players feel those spikes as rubber-banding. A server reporting 20 TPS and
    # a server that feels smooth are not the same claim.
    #
    # Bukkit forks print the overrun itself ("Running 2386ms or 47 ticks
    # behind"), which gives the ACTUAL lag in ms. Take the worst one and the
    # median of all of them. Vanilla/Forge print "Can't keep up!" without the
    # number, so the fallback is the count and the biggest single tick delay
    # parsed out of the text where a number exists.
    python3 - "$dir/stdout.log" <<'PY3'
import re,sys
worst,vals=0.0,[]
try:
    for line in open(sys.argv[1],errors="replace"):
        if "Can't keep up" not in line: continue
        m=re.search(r"Running (\d+)ms",line)
        if m:
            v=float(m.group(1)); vals.append(v); worst=max(worst,v)
        m2=re.search(r"(\d+) ticks behind",line)
        if m2 and not m:
            v=float(m2.group(1))*50.0; vals.append(v); worst=max(worst,v)
except Exception:
    pass
if vals:
    vals.sort()
    med=vals[len(vals)//2]
    print("    intarziere acumulata in avertismente: maxim %.0f ms, mediana %.0f ms, %d avertismente"
          % (worst, med, len(vals)))
    print("    Aceasta este intarziere acumulata, NU durata unui tick sau o pauza GC.")
else:
    print("    nicio avertizare cu intarziere numerica; nu dovedeste lipsa lagului")
PY3
    python3 - "$dir/hold.jsonl" <<'PY2'
import json,sys,statistics
vals=[]
try:
    for line in open(sys.argv[1]):
        line=line.strip()
        if not line: continue
        try: d=json.loads(line)
        except Exception: continue
        for r in d.get("rungs",[]):
            for v in (r.get("join_ms") or []):
                if isinstance(v,(int,float)) and v>=0: vals.append(v)
except Exception:
    pass
if vals:
    vals.sort()
    p95=vals[min(len(vals)-1,int(len(vals)*0.95))]
    print(f"    login: n={len(vals)} median={statistics.median(vals):.0f}ms p95={p95:.0f}ms")
else:
    print("    login: nemăsurat (niciun join_ms în hold.jsonl)")
PY2
  } | tee -a "$RECEIPT"

  kill "$samp_pid" 2>/dev/null; wait "$samp_pid" 2>/dev/null
  if [ -s "$dir/resource.tsv" ]; then
    python3 tools/ci/resource_stats.py "$dir/resource.tsv" "$RECEIPT"
  else
    say "  consum: nemăsurat (fără eșantioane /proc)"
  fi
  # Per-shard verdicts, then one merged verdict for the row. A row whose
  # shards disagree is not a row: three shards holding and one collapsing is a
  # fact about the server that a single average would erase.
  grep -a '^VERDICT' "$dir/hold.txt" | sed 's/^/  shard /' | tee -a "$RECEIPT" >/dev/null || true
  # THE BOT'S OWN HEALTH, FROM THE STATUS LINE THAT ALREADY EXISTS.
  # loop_lag p99 says this Node process could not read; keepalive_gap says the
  # server sent nothing. Both were printed every 5 s and thrown away, and they
  # are the two halves of every "Timed out" this project has chased.
  if grep -aq '^HOLD_STATUS' "$dir/hold.txt"; then
    grep -a '^HOLD_STATUS' "$dir/hold.txt" | sed 's/^HOLD_STATUS //' \
      | python3 -c '
import json, sys
lag, gap = [], []
for line in sys.stdin:
    try:
        d = json.loads(line)
    except Exception:
        continue
    if "loop_lag_p99_ms" in d:
        lag.append(d["loop_lag_p99_ms"])
    if "keepalive_gap_max_ms" in d:
        gap.append(d["keepalive_gap_max_ms"])
if lag or gap:
    print("  bot health: loop_lag p99 max %s ms | keepalive gap max %s ms (esantioane la 5s)"
          % (max(lag) if lag else "?", max(gap) if gap else "?"))
' | tee -a "$RECEIPT"
  fi
  if [ -s "$dir/hold.jsonl" ]; then
    # SHARDS, SUMMED HONESTLY.
    #
    # The population is split across processes and each writes its own report.
    # Summing them is correct for counts and wrong for everything else: an RTT
    # median of medians is not the median, so the worst shard's RTT is reported
    # instead of an average that would hide a shard that could not keep up.
    # Errors are concatenated and truncated, because the reason a bot was
    # kicked is worth three lines and not a hundred.
    python3 - "$dir/hold.jsonl" <<'PY' | tee -a "$RECEIPT"
import json, sys

rows = []
for line in open(sys.argv[1], encoding="utf-8", errors="replace"):
    line = line.strip()
    if not line:
        continue
    try:
        rows.append(json.loads(line))
    except ValueError:
        continue
if not rows:
    print("  consum: niciun raport de la boți")
    sys.exit()

req       = sum(int(r.get("requested", 0) or 0) for r in rows)
joined    = sum(int(r.get("joined", 0) or 0) for r in rows)
connected = sum(int(r.get("still_connected", 0) or 0) for r in rows)
print(f"  ceruți {req}, intrați {joined}, încă conectați {connected}"
      + (f"  ({len(rows)} procese)" if len(rows) > 1 else ""))
rtts = [r["rtt_median_ms"] for r in rows if r.get("rtt_median_ms") is not None]
if rtts:
    # Worst shard, not median of medians: see the note in mf_hold.sh.
    print(f"  rtt cel mai slab proces {max(rtts)} ms" if len(rtts) > 1
          else f"  rtt median {rtts[0]} ms")
errs = [e for r in rows for e in (r.get("errors") or [])]
if errs:
    seen, uniq = set(), []
    for e in errs:
        k = str(e)[:60]
        if k not in seen:
            seen.add(k)
            uniq.append(e)
    for e in uniq[:3]:
        print(f"  bot: {e}")
    if len(uniq) > 3:
        print(f"  bot: ... încă {len(uniq) - 3} feluri de eroare")
PY
  else
    say "  botul n-a scris nimic -- nu e o măsurare"
    # THE WHOLE ERROR, not the last three lines. A Node stack trace ends with
    # a version banner, so tail -3 kept the banner and threw away the message
    # -- twice. Whatever went wrong is named at the top of the trace.
    say "  ce a spus node (primele 20 de linii):"
    head -20 "$dir/hold.txt" 2>/dev/null | cut -c1-170 | sed 's/^/    /' | tee -a "$RECEIPT"
  fi

  # THE SERVER THREAD'S OWN FRAME, WHEN THE HOLD WENT WRONG.
  # stall-*.txt exists only when HOLD_DIAG_STALL=1 and the runner dies with it:
  # the artifact is unreachable from here. The Server thread's stack is the one
  # thing a "Timed out" kick cannot say -- waiting on WHAT? The dump goes into
  # the receipt, the receipt into the step summary, and that is the only channel
  # which has ever reached this repo.
  # THREE EXTRACTS, BECAUSE ONE THREAD NEVER EXPLAINED A 30 s SILENCE.
  # Server thread: is the tick loop waiting or working. Lock waits: is
  # something holding a monitor the tick needs. Eventloop: the netty threads
  # that actually flush bytes -- the rust hook lives there, and a stall in
  # native code leaves the Server thread happily parked while the wire goes
  # quiet. Each extract is capped; the receipt must stay readable.
  for sf in "$dir/stall-40.txt" "$dir/stall-90.txt" \
            "$dir/stall-triggered.txt" "$dir/stall-triggered-2.txt"; do
    [ -s "$sf" ] || continue
    say "  --- $(basename "$sf") :: Server thread ---"
    awk '/^"Server thread"/{f=1} f{print; n++} f && n>25{exit}' "$sf" \
      | cut -c1-170 | sed 's/^/    /' | tee -a "$RECEIPT"
    if grep -aq "waiting to lock" "$sf"; then
      say "  --- $(basename "$sf") :: blocate ---"
      grep -a -A6 "waiting to lock" "$sf" | cut -c1-170 | sed 's/^/    /' \
        | tee -a "$RECEIPT"
    fi
    if grep -aqE '"(epoll|nioEventLoop)' "$sf"; then
      say "  --- $(basename "$sf") :: eventloop ---"
      grep -a -A5 -E '"(epoll|nioEventLoop)' "$sf" | head -40 \
        | cut -c1-170 | sed 's/^/    /' | tee -a "$RECEIPT"
    fi
  done

  # No per-player cost or extrapolated capacity: population, startup and
  # server/bot CPU may vary. They require a controlled, measured comparison.

  server_health "$dir"

  # DID RUST ACTUALLY RUN? A row named "oxihybrid" claims the kernel is on the
  # server, and the mod logs its own verdict: "OxiHybrid backend: native ..."
  # when the .so files loaded and answered the ABI, or a named failure mode.
  # Without this line in the receipt the row is a claim, not a measurement --
  # a jar that did not load looks identical to a jar that loaded and helped.
  # THREE LINES, AND THE THIRD IS THE ONLY ONE THAT IS A MEASUREMENT.
  # `backend:` says the library loaded. `kernel:` says a real call went through it
  # and getTicked against the Java answer. `hook:` says the mixin applied.
  # The receipt printed only the first for a day, which is how a server that
  # loaded a kernel and a server that ran one looked identical in every file.
  # ANSI ESCAPES, AND THE LINE THAT WAS NEVER PRINTED.
  # ------------------------------------------------------------------
  # Two defects, one line, both found in mf-2026-12-10T06-16-46Z:
  #
  #   1. The three lines came out as `[m[0m[06:11:12] [modloading-worker-0/...`
  #      -- ANSI colour codes from the server's own console were carried into
  #      the receipt and every line looked like a log dump rather than a
  #      verdict. The mod's verdict is the TEXT AFTER the last `]: `, so that is
  #      what is kept.
  #   2. `head -3` with three matching lines of the SAME class (there are two
  #      "backend:" lines because stdout.log and latest.log are both grepped)
  #      dropped the fourth. The hook summary is printed by a shutdown hook and
  #      was therefore never in the receipt at all -- the one line that says
  #      whether the mixin applied. It is cut from a de-duplicated list now.
  # THE REASON IS AT THE END OF THE LINE, AND IT WAS BEING CUT OFF.
  # ------------------------------------------------------------------
  # This was `cut -c1-200`, and the one line that matters -- "fired and
  # declined every time: <reason>" -- carries its reason after 200 characters
  # of counters. The 2026-12-14 receipt ends at "fires=" on the packet-compress
  # line, so the run said `native=0` on 2.9 billion packets and the receipt
  # could not say why. A truncation that removes the diagnosis is worse than a
  # long line. Counter lines keep 200; any line that names a cause keeps 400.
  be=$(grep -ahE "OxiHybrid (backend|kernel|hook):" "$dir/stdout.log" "$dir/logs/latest.log" 2>/dev/null \
       | sed -e 's/\x1b\[[0-9;]*m//g' -e 's/^.*\]: //' \
       | awk '!seen[$0]++' \
       | awk '{ if (index($0,"declined") || index($0,"NEVER FIRED") || index($0,"MIXIN DID NOT APPLY") || index($0,"NoSuchMethodError") || index($0,"unreadable")) printf "%s\n", substr($0,1,400); else printf "%s\n", substr($0,1,200) }')
  if [ -n "$be" ]; then
    printf '%s\n' "$be" | sed 's/^/  rust: /' | tee -a "$RECEIPT"
  else
    say "  rust: nemăsurat (modul nu a scris niciun verdict)"
  fi

  # WHY A MIXIN DID NOT APPLY -- Mixin prints the reason ONCE to the console
  # (InvalidInjectionException / could not find target / apply failed) and the
  # receipt only carried "NOT APPLIED": a verdict without its cause. This is
  # the line that names the door (2026-12-22 hunt, run 51143953333).
  #
  # v2 (run 51147160894): the first version matched "mixin" anywhere, so the
  # boot's "Downloading file mixin-0.8.4.jar" noise filled all four slots and
  # the real reason -- if it was printed later -- never reached the receipt.
  # Strong markers first; downloads excluded; six lines, not four.
  mx=$( { grep -aiE "InvalidInjection|could not find|apply failed|MixinTransformer|IllegalClassLoad|spongepowered\.asm.*(error|fail)|@Inject.*fail|Redirect.*not found" "$dir/stdout.log" "$dir/logs/latest.log" 2>/dev/null
          grep -aiE "mixin|injection|transformer" "$dir/stdout.log" "$dir/logs/latest.log" 2>/dev/null \
            | grep -aiE "error|fail|could not|refused|invalid" ; } \
       | grep -avE "OxiHybrid|Downloading file|Download finished|Downloaded |mixin-0\.8\.4\.jar" \
       | sed -e 's/\x1b\[[0-9;]*m//g' -e 's/^.*\]: //' \
       | awk '!seen[$0]++' | head -6)
  if [ -n "$mx" ]; then
    printf '%s\n' "$mx" | sed 's/^/  mixin-err: /' | tee -a "$RECEIPT"
  fi

  # THE SHUTDOWN COUNTER DECIDES, NOT THE BOOT LINE. CompressLevelHook prints
  # "packet compression level: N Deflater(s) at level 1" only when the process
  # exits cleanly; N>0 = NetworkCompressMixin's handler ran, N=0 = it never
  # did. The boot-time "compression=NOT APPLIED" fires before any connection
  # exists and cannot tell the two apart (2026-12-22).
  pc=$(grep -ah "packet compression level" "$dir/stdout.log" "$dir/logs/latest.log" 2>/dev/null \
       | sed -e 's/\x1b\[[0-9;]*m//g' -e 's/^.*\]: //' | awk '!seen[$0]++' | head -2)
  if [ -n "$pc" ]; then
    printf '%s\n' "$pc" | sed 's/^/  compress: /' | tee -a "$RECEIPT"
  else
    say "  compress: absent din log (procesul n-a ajuns la shutdown summary)"
  fi

  # THE OWN ASM GATE: does the premain run and did it swap? This sits AFTER the
  # compress if/fi -- inside it, the whole gate report vanished exactly when the
  # compress summary was absent, which is every run so far.
  oxig=$(grep -a 'OxiAgent: ' "$dir/stdout.log" 2>/dev/null | head -3 | tr '\n' '|' | cut -c1-400)
  if [ -n "$oxig" ]; then
    printf '%s\n' "$oxig" | sed 's/|/\n  OxiAgent: /g; s/^/  OxiAgent: /' | tee -a "$RECEIPT"
  else
    echo "  OxiAgent: ABSENT din log (premain nefolosit sau javaagent neflip)" | tee -a "$RECEIPT"
  fi

  # DOOR 2 (static_store): the off-heap byte count of the RUNNING server. The
  # self-test writes "static_store: used=N bytes ..." at boot; without this
  # grep the number stayed in stdout.log and RAPORT never carried it.
  stline=$(grep -a 'static_store: ' "$dir/stdout.log" 2>/dev/null | head -2 | tr '\n' '|' | cut -c1-400)
  if [ -n "$stline" ]; then
    printf '%s\n' "$stline" | sed 's/|/\n  static_store: /g; s/^/  static_store: /' | tee -a "$RECEIPT"
  else
    echo "  static_store: absent din log (self-test n-a rulat?)" | tee -a "$RECEIPT"
  fi

  # ms/tick from the agent's CSV -- the number the owner asked to prove on
  # the CURRENT build, not the old A/B.
  _ta=$(grep -a 'TICK_AGENT matched' "$dir/stdout.log" 2>/dev/null | head -1 | cut -c1-160)
  [ -n "$_ta" ] && say "  $_ta"
  if [ -s "$TICKCSV" ]; then
    say "  tick: $(python3 -c 'import csv,sys
rows=[]
try:
    rows=sorted(int(r["duration_ns"]) for r in csv.DictReader(open(sys.argv[1])))
except Exception:
    pass
n=len(rows)
print("n=0 (csv gol)" if n==0 else "p50=%.3fms p99=%.3fms max=%.3fms n=%d"%(rows[n//2]/1e6, rows[min(n-1,(n*99)//100)]/1e6, rows[-1]/1e6, n))' "$TICKCSV")"
  else
    say "  tick: absent (agentul n-a scris csv)"
  fi

  # KB/s per player over the hold window (horizon protocol metric 4).
  if [ -s "$dir/bw.txt" ]; then
    read -r _lo0 _t0 _lo1 _t1 < "$dir/bw.txt"
    _dt=$((_t1 - _t0)); [ "$_dt" -gt 0 ] || _dt=1
    _bots=${RAMP##*,}
    say "  bandwidth: $(awk -v d="$((_lo1 - _lo0))" -v dt="$_dt" -v b="$_bots" 'BEGIN{printf "%.1f KB/s per player (total %.0f KB / %d s / %d bots)", d/1024/dt/b, d/1024, dt, b}')"
  else
    say "  bandwidth: absent (nu s-a putut citi /proc/net/dev)"
  fi

  if [ -s "$dir/gc.log" ]; then
    say "  GC: $(python3 tools/ci/gc_parse.py "$dir/gc.log" 2>&1 | head -2 | tr '\n' ' ')"
  else
    say "  GC: nemăsurat (fără gc.log)"
  fi
  say ""

  kill "$pid" 2>/dev/null
  for _ in $(seq 1 20); do kill -0 "$pid" 2>/dev/null || break; sleep 1; done
  kill -9 "$pid" 2>/dev/null; wait "$pid" 2>/dev/null

  # Preserve initial MCMT transformer / JVM markers for the experiment, while
  # retaining the existing bound for every normal run.
  log_max=2000000
  if [ "${HOLD_DIAG_MCMT_ENTITY_ONLY:-0}" = 1 ]; then log_max=20000000; fi
  for f in stdout.log gc.log; do
    [ -f "$dir/$f" ] && [ "$(stat -c%s "$dir/$f")" -gt "$log_max" ] && {
      tail -c 400000 "$dir/$f" > "$dir/$f.tail"; mv "$dir/$f.tail" "$dir/$f"; }
  done
done

say "================ NOTĂ ================"
say "Boții sunt mineflayer 4.20.1, nu clientul scris de mână: acela avea cinci"
say "bug-uri de protocol, fiecare arătând ca un server stricat."
say "Un rând SERVER-REFUSED înseamnă că serverul n-a primit jucătorii."
say "Un rând BOTS-DIED înseamnă că procesul de boți a crăpat; nu spune nimic"
say "despre server. Doar HELD, citit împreună cu linia serverului, e o măsurătoare."
