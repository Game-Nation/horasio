#!/usr/bin/env bash
# Build and test only three pinned third-party projects in disposable hosted
# scratch. Never starts a Minecraft server, accepts a EULA, uploads artifacts,
# copies sources into this repo, or touches the hybrid candidate.
set -uo pipefail
project=${1:?expected feather, ferrumc or pumpkin}
case "$project" in
  feather)
    repo=feather-rs/feather; sha=4b152224ca8308c331a00e70dea97e98f6cab9bd
    binary=feather-server; buildpkg=feather-server; testpkg=feather-protocol
    ;;
  ferrumc)
    repo=ferrumc-rs/ferrumc; sha=ce74af7ce087fbb07dc0ce18d5051daa595a4b23
    binary=ferrumc; buildpkg=ferrumc; testpkg=ferrumc-anvil
    ;;
  pumpkin)
    repo=Pumpkin-MC/Pumpkin; sha=6e03066e62c44b1e64639b3a2c2342bc43f3b967
    binary=pumpkin; buildpkg=pumpkin; testpkg=pumpkin-nbt
    ;;
  *) echo 'Unapproved project' >&2; exit 2 ;;
esac
: "${RUNNER_TEMP:?must run in hosted runner scratch}"
: "${GITHUB_STEP_SUMMARY:?must have a GitHub step summary}"
scratch=$(mktemp -d "$RUNNER_TEMP/study-${project}-XXXXXXXX") || exit 2
trap 'rm -rf -- "$scratch"' EXIT
printf 'Project: %s\nRepository: %s\nPinned SHA: %s\n' "$project" "$repo" "$sha"
rustc --version; cargo --version
{
  printf '### %s — isolated upstream study\n\n' "$project"
  printf 'Pinned source: `%s` / `%s`\n\n' "$repo" "$sha"
  printf 'Toolchain: `%s`; `%s`\n\n' "$(rustc --version)" "$(cargo --version)"
  printf 'No server launch, EULA acceptance, idle RSS measurement, private input, binary or source artifact.\n\n'
} >> "$GITHUB_STEP_SUMMARY"
git init -q "$scratch/src" || exit 2
git -C "$scratch/src" -c protocol.version=2 fetch --quiet --depth=1 "https://github.com/$repo.git" "$sha" || exit 2
git -C "$scratch/src" checkout -q --detach FETCH_HEAD || exit 2
test "$(git -C "$scratch/src" rev-parse HEAD)" = "$sha" || exit 2
cd "$scratch/src" || exit 2
if [ "$project" = feather ]; then
  # This known dependency is pinned by the Feather tree; verify after checkout.
  git submodule update --init --depth=1 minecraft-data || exit 2
  test "$(git -C minecraft-data rev-parse HEAD)" = a4fde646c6571e97ec77a57662ca3470718bfa41 || exit 2
fi
flags=()
if [ -f Cargo.lock ]; then flags=(--locked); else
  echo 'No root Cargo.lock at pinned SHA; dependency resolution is not locked.'
  echo 'No root Cargo.lock: transitive dependency resolution is not locked.' >> "$GITHUB_STEP_SUMMARY"
fi
failures=0
run() {
  label=$1; duration=$2; shift 2
  start=$(date +%s)
  echo "--- ${label} ---"
  timeout "$duration" "$@"
  rc=$?
  seconds=$(( $(date +%s) - start ))
  printf '%s exit=%s duration=%ss\n' "$label" "$rc" "$seconds"
  printf -- '- %s: exit `%s`, duration `%s` seconds%s\n' "$label" "$rc" "$seconds" "$(if [ "$rc" -eq 124 ]; then printf ' (timed out)'; fi)" >> "$GITHUB_STEP_SUMMARY"
  if [ "$rc" -ne 0 ]; then failures=$((failures + 1)); fi
}
run 'release build' 480 cargo build --release "${flags[@]}" -p "$buildpkg"
if [ -f "target/release/$binary" ]; then
  size=$(wc -c < "target/release/$binary")
  printf 'Binary bytes: %s\n' "$size"
  printf -- '- Built binary: `%s` bytes (not uploaded).\n' "$size" >> "$GITHUB_STEP_SUMMARY"
else
  echo '- Built binary size: unavailable.' >> "$GITHUB_STEP_SUMMARY"
fi
run 'selected upstream library tests' 300 cargo test --release "${flags[@]}" -p "$testpkg" --lib
case "$project" in
  ferrumc) run 'upstream anvil benchmark' 180 cargo bench "${flags[@]}" -p ferrumc-anvil --bench anvil -- --quick ;;
  pumpkin) run 'upstream NBT benchmark' 180 cargo bench "${flags[@]}" -p pumpkin-nbt --bench nbt -- --quick ;;
  feather)
    # No dedicated Feather benchmark targets in the pinned source tree.
    echo '- Benchmark: no dedicated benchmark target identified in the pinned Feather tree; not run.' >> "$GITHUB_STEP_SUMMARY"
    ;;
esac
printf '\nOnly selected crates tested; this is not a whole-workspace test or server compatibility/performance result.\n' >> "$GITHUB_STEP_SUMMARY"
if [ "$failures" -ne 0 ]; then echo "$failures command(s) failed or timed out" >&2; exit 1; fi
