#!/usr/bin/env python3
"""Extract a compact, privacy-bounded JFR summary for the Actions check run.

The full report and recording remain in the workflow artifact. This summary
makes sample shares recoverable from check-run annotations when artifact/log
storage is unreachable. CPU sample shares are not tick time or MSPT.
"""
import argparse
import re
from pathlib import Path

COVERAGE = re.compile(
    r"During profile: minimum fresh confirmed bots=(\d+)/(\d+); coverage=(\w+)\."
)
RECORDING = re.compile(r"Recording: [^,\n]+, ([0-9]+) bytes;")
SAMPLE_ROW = re.compile(r"^\s*(\d+(?:\.\d+)?%)\s+(?:SAMP|PORT|-)\s+(.+?)\s*$")
SAMPLE_COUNT = re.compile(r"^samples:\s*(\d+)")


def summarize(text, top=5):
    """Return one-line evidence; incomplete profiles never expose ranked claims."""
    coverage = COVERAGE.search(text)
    if not coverage:
        return "INVALID JFR summary: population-coverage record is missing."

    alive, target, state = coverage.groups()
    if state != "complete" or alive != target:
        return (
            f"INVALID JFR summary: coverage {alive}/{target} ({state}); "
            "no hotspot attribution."
        )

    recording = RECORDING.search(text)
    if not recording:
        return "INVALID JFR summary: completed recording size is missing."

    sections = {"all threads": {"rows": [], "samples": None},
                "Server thread": {"rows": [], "samples": None}}
    current = None
    for line in text.splitlines():
        label = line.strip()
        if label == "--- all threads ---":
            current = "all threads"
            continue
        if label == "--- Server thread ---":
            current = "Server thread"
            continue
        if current is None:
            continue
        if label.startswith("--- "):
            current = None
            continue
        sample_count = SAMPLE_COUNT.match(label)
        if sample_count:
            sections[current]["samples"] = int(sample_count.group(1))
            current = None
            continue
        row = SAMPLE_ROW.match(line)
        if row:
            sections[current]["rows"].append((row.group(1), row.group(2)))

    server_rows = sections["Server thread"]["rows"]
    if not server_rows:
        return "INVALID JFR summary: no attributable Server thread sample rows."

    output = [
        f"VALID JFR CPU sample shares; bots={alive}/{target} confirmed; "
        f"recording={recording.group(1)} bytes; values are not MSPT/tick time."
    ]
    for name in ("Server thread", "all threads"):
        section = sections[name]
        rows = section["rows"][:top]
        if not rows:
            continue
        sample_text = (
            f" n={section['samples']}" if section["samples"] is not None else ""
        )
        ranked = ", ".join(f"{pct} {method}" for pct, method in rows)
        output.append(f"{name}{sample_text}: {ranked}")
    return " | ".join(output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("report", type=Path, help="steady-profile.txt from the isolated run")
    parser.add_argument("--top", type=int, default=5, choices=range(1, 11))
    args = parser.parse_args()
    try:
        text = args.report.read_text(encoding="utf-8", errors="replace")
    except OSError as exc:
        print(f"INVALID JFR summary: cannot read report ({exc.__class__.__name__}).")
        return 0
    print(summarize(text, args.top))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
