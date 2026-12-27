#!/usr/bin/env bash
# Only creates a fresh ignored working copy. Never touches a world or VPS.
set -euo pipefail
repo_root="$(cd "$(dirname "$0")/../.." && pwd)"
sha=4b152224ca8308c331a00e70dea97e98f6cab9bd
minecraft_data_sha=a4fde646c6571e97ec77a57662ca3470718bfa41
parent="$repo_root/build/track-b"
src="$parent/feather"
mkdir -p "$parent"
if [ -e "$src" ]; then echo "Refusing to overwrite existing $src" >&2; exit 1; fi
git clone --no-checkout https://github.com/feather-rs/feather.git "$src"
git -C "$src" checkout --detach "$sha"
test "$(git -C "$src" rev-parse HEAD)" = "$sha"
git -C "$src" submodule update --init --recursive minecraft-data
test "$(git -C "$src/minecraft-data" rev-parse HEAD)" = "$minecraft_data_sha"
python3 "$repo_root/tools/track-b/apply_overlay.py" "$src"
echo "Prepared $src (private experimental Forge overlay; no world opened)."
