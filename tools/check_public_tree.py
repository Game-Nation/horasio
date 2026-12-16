#!/usr/bin/env python3
"""Reject common private game artifacts in staged or tracked paths.

This is a filename/type safeguard, not a copyright, provenance, or secret-content
audit. The three exact Minecraft-package Java paths below are project-owned
synthetic fixtures used by the tick-agent tests; they are not vanilla sources.
"""
import argparse
import subprocess
from pathlib import PurePosixPath

BLOCKED_SUFFIXES = {
    ".jar", ".class", ".mca", ".mcr", ".nbt", ".pem", ".key", ".p12",
    ".pfx", ".zip", ".gz", ".7z", ".rar", ".mrpack",
}
BLOCKED_PARTS = {
    ".git", ".ssh", ".local", "google_drive", "world", "world_nether",
    "world_the_end",
}
BLOCKED_PREFIXES = ("decompiled/", "minecraft-sources/", "mojang/")
SAFE_TEST_FIXTURES = frozenset({
    "tools/ci/tick_agent/test/net/minecraft/network/NettyCompressionEncoder.java",
    "tools/ci/tick_agent/test/net/minecraft/server/MinecraftServer.java",
    "tools/ci/tick_agent/test/net/minecraft/world/chunk/storage/RegionFileVersion.java",
})


def blocked_reason(path):
    """Return why a repository-relative path should be reviewed, if any."""
    p = PurePosixPath(path)
    lower = path.lower()
    lower_parts = tuple(part.lower() for part in p.parts)

    if p.is_absolute() or ".." in p.parts:
        return "unsafe path"
    if p.suffix.lower() in BLOCKED_SUFFIXES:
        return "possible game binary, world archive, or private key"
    if p.name.lower() == ".env" or p.name.lower().startswith(".env."):
        return "environment file"

    # Do not generalize this exception to the directory: a new file under a
    # Minecraft-looking path still needs review. Binary suffixes remain blocked.
    is_synthetic_fixture = path in SAFE_TEST_FIXTURES
    if not is_synthetic_fixture:
        if any(part in BLOCKED_PARTS for part in lower_parts):
            return "private or world directory"
        if lower.startswith(BLOCKED_PREFIXES):
            return "decompiled or Mojang-source path"
        if "/net/minecraft/" in "/" + lower:
            return "Minecraft package path"
    return None


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--all", action="store_true",
        help="inspect all tracked paths rather than staged additions",
    )
    args = parser.parse_args()
    cmd = (
        ["git", "ls-files", "-z"]
        if args.all
        else ["git", "diff", "--cached", "--name-only", "--diff-filter=ACMR", "-z"]
    )
    raw = subprocess.check_output(cmd)
    blocked = []
    for item in raw.split(b"\0"):
        if not item:
            continue
        path = item.decode("utf-8", "surrogateescape")
        reason = blocked_reason(path)
        if reason:
            blocked.append((path, reason))
    if blocked:
        print("BLOCKED: review possible game binaries, worlds, or private paths:")
        for path, reason in blocked:
            print(f"  {path} ({reason})")
        return 1
    print("No blocked paths found. This filename check cannot prove copyright or secret safety.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
