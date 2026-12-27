#!/usr/bin/env bash
# Clean-checkout build entrypoint for the current OxiHybrid mod artifact.
# This repeats the CI build recipe; byte-for-byte reproducibility is not yet
# claimed (archive timestamps and dependency hashes need a separate gate).
#
# This is NOT a Minecraft/Forge server source build. It compiles the Rust
# workspace, compiles the Java 8-compatible OxiHybrid mod, and packages them
# together. It does not download a Mojang server jar, patch a third-party
# server/mod, accept the EULA, launch a game, or touch a private pack/world.
# The resulting mod jar still needs an independently obtained compatible
# Forge hybrid runtime; runtime/full-pack/client testing is a separate gate.
#
# Prerequisites (Linux, matching the CI build): Rust 1.88+, JDK 11+, Python 3,
# curl, unzip, zip, and sha256sum. Nothing is installed automatically.
set -euo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

fail() {
    echo "ERROR: $*" >&2
    exit 1
}

if [ "$(uname -s)" != "Linux" ]; then
    fail "this build path is validated on Linux (the mod-jar CI runner)"
fi

for cmd in cargo rustc java javac python3 curl unzip zip sha256sum; do
    command -v "$cmd" >/dev/null 2>&1 || fail "missing '$cmd' (install it yourself; this script does not install toolchains)"
done

required_rust="$(sed -n 's/^[[:space:]]*rust-version[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' native/Cargo.toml | head -1)"
[ -n "$required_rust" ] || fail "could not read rust-version from native/Cargo.toml"
actual_rust="$(rustc --version | awk '{print $2}')"
python3 - "$required_rust" "$actual_rust" <<'PY'
import re
import sys

def version(value):
    match = re.match(r"^(\d+)\.(\d+)(?:\.(\d+))?", value)
    if not match:
        raise SystemExit(f"cannot parse Rust version: {value}")
    return tuple(int(part or 0) for part in match.groups())

required, actual = map(version, sys.argv[1:3])
if actual < required:
    raise SystemExit(
        f"Rust {sys.argv[1]}+ is required by native/Cargo.toml; found {sys.argv[2]}"
    )
print(f"Rust toolchain: {sys.argv[2]} (minimum {sys.argv[1]})")
PY

java_spec="$(java -XshowSettings:properties -version 2>&1 \
    | sed -n 's/^[[:space:]]*java.specification.version[[:space:]]*=[[:space:]]*//p' \
    | head -1)"
javac_version="$(javac -version 2>&1 | awk '{print $2}')"
java_major=""
javac_major=""
if [[ "$java_spec" =~ ^1\.([0-9]+) ]]; then
    java_major="${BASH_REMATCH[1]}"
elif [[ "$java_spec" =~ ^([0-9]+) ]]; then
    java_major="${BASH_REMATCH[1]}"
fi
if [[ "$javac_version" =~ ^1\.([0-9]+) ]]; then
    javac_major="${BASH_REMATCH[1]}"
elif [[ "$javac_version" =~ ^([0-9]+) ]]; then
    javac_major="${BASH_REMATCH[1]}"
fi
[[ "$java_major" =~ ^[0-9]+$ ]] || fail "cannot determine Java runtime version"
[[ "$javac_major" =~ ^[0-9]+$ ]] || fail "cannot determine javac version"
[ "$java_major" -ge 11 ] || fail "JDK 11+ required; found Java $java_spec"
[ "$java_major" = "$javac_major" ] || fail "java is major $java_major but javac is major $javac_major"

echo "Java runtime: $java_spec"
echo "Java compiler: $javac_version"
echo "Cargo: $(cargo --version)"

# The annotation jar is a compile-time dependency only. Prefer an explicit,
# already-present local jar; otherwise fetch the pinned Mixin annotations using
# the existing multi-host verifier. No game/server jar is downloaded.
if [ -z "${MIXIN_SERVER_JAR:-}" ]; then
    MIXIN_SERVER_JAR="$ROOT/build/mixin-annotations.jar"
    mkdir -p "$ROOT/build"
    bash tools/ci/fetch_mixin_jar.sh "" "$MIXIN_SERVER_JAR"
fi
[ -f "$MIXIN_SERVER_JAR" ] || fail "MIXIN_SERVER_JAR does not exist: $MIXIN_SERVER_JAR"
if ! unzip -Z1 "$MIXIN_SERVER_JAR" 2>/dev/null \
    | grep -Fx 'org/spongepowered/asm/mixin/Mixin.class' >/dev/null; then
    fail "MIXIN_SERVER_JAR lacks the real Mixin annotation class: $MIXIN_SERVER_JAR"
fi
export MIXIN_SERVER_JAR

echo
echo "== Rust workspace: tests, strict Clippy, release libraries =="
cargo test --manifest-path native/Cargo.toml --workspace --all-targets
cargo clippy --manifest-path native/Cargo.toml --workspace --lib -- -D warnings
cargo build --manifest-path native/Cargo.toml --workspace --release

# Keep the ABI source contract adjacent to the two independently built halves.
python3 bench/verify_abi_contract.py

# OUT is the existing, gitignored mod artifact directory. Callers may override
# it, but it is always interpreted from the repository root.
OUT="${OUT:-mods/oxihybrid-core/build/libs}"
export OUT

echo
echo "== Java mod: compile, prove packet compression, package, inspect jar =="
bash tools/ci/build_mod.sh

JAR="$OUT/oxihybrid-core-0.1.0.jar"
[ -s "$JAR" ] || fail "build_mod.sh did not produce the expected artifact: $JAR"
if [[ "$JAR" = /* ]]; then
    JAR_PATH="$JAR"
else
    JAR_PATH="$ROOT/$JAR"
fi

echo
echo "== local artifact =="
echo "path:   $JAR_PATH"
echo "size:   $(wc -c < "$JAR" | tr -d ' ') bytes"
echo "sha256: $(sha256sum -- "$JAR" | awk '{print $1}')"
echo
echo "BUILD PASS: Rust kernels and OxiHybrid mod jar built and inspected."
echo "NOT TESTED: a full hybrid server, private owner pack, real Forge client,"
echo "            live plugins, 24-hour stability, or production performance."
echo "No Mojang jar was downloaded and no server was launched."
