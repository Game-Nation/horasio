#!/usr/bin/env python3
"""Windowed per-thread CPU for one process, from /proc, no dependencies.

Why this exists: run 50412379662 (A3) burned 98% of a core and stalled
6759 ms on the exact configuration its two siblings ran at 41%, and every
aggregate number in the annotation stream (GC totals, LIGHTPROBE ns/call,
mean tick) said "everything on this runner was slower" without ever naming
a thread. An aggregate cannot attribute; a delta over /proc/<pid>/task can.

    thread_cpu.py PID OUTFILE WAIT_SECONDS [TOP_N]

Snapshots utime+stime of every thread twice, WAIT_SECONDS apart, and writes
ONE line: the window length, the sum of all matched thread deltas as a
percent of one core (so it can be cross-checked against CPU_PCT_ONE_CORE
from /proc/<pid>/stat), then the TOP_N threads by delta with their share.
Threads that died or were born between snapshots are ignored -- the number
being measured is "who burned the window", not "who exists".

Exit is always 0: this runs in the background next to the hold, and a
sampler that can fail a step is worse than no sampler.
"""
import os
import sys
import time


def snapshot(pid):
    """{tid: (utime+stime ticks, comm)} for every live thread of pid."""
    out = {}
    base = "/proc/%d/task" % pid
    try:
        tids = os.listdir(base)
    except OSError:
        return out
    for tid in tids:
        try:
            with open("%s/%s/stat" % (base, tid)) as f:
                raw = f.read()
            # comm sits in parentheses and may contain spaces; everything
            # after the LAST ')' starts at field 3 (state), so utime is
            # index 11 and stime index 12 of the remainder.
            rest = raw[raw.rindex(")") + 2:].split()
            ticks = int(rest[11]) + int(rest[12])
            with open("%s/%s/comm" % (base, tid)) as f:
                name = f.read().strip()
            out[tid] = (ticks, name)
        except (OSError, ValueError, IndexError):
            continue
    return out


def main(argv):
    if len(argv) < 4:
        print("usage: thread_cpu.py PID OUTFILE WAIT_SECONDS [TOP_N]",
              file=sys.stderr)
        return 2
    pid = int(argv[1])
    outfile = argv[2]
    wait = float(argv[3])
    topn = int(argv[4]) if len(argv) > 4 else 12
    try:
        hz = os.sysconf("SC_CLK_TCK")
    except (ValueError, OSError):
        hz = 100

    before = snapshot(pid)
    time.sleep(wait)
    after = snapshot(pid)

    rows = []
    total = 0
    for tid, (ticks, name) in after.items():
        if tid not in before:
            continue
        delta = ticks - before[tid][0]
        if delta <= 0:
            continue
        total += delta
        rows.append((delta, name, tid))
    rows.sort(reverse=True)

    capacity = wait * hz
    pct = lambda t: 100.0 * t / capacity if capacity else 0.0
    top = " ".join(
        "%s#%s=%dt(%.1f%%)" % (name, tid, delta, pct(delta))
        for delta, name, tid in rows[:topn]
    )
    line = (
        "window=%ds hz=%d matched=%d sum=%dt(%.1f%% of one core) %s"
        % (int(wait), hz, len(rows), total, pct(total), top or "no thread deltas")
    )
    try:
        with open(outfile, "w") as f:
            f.write(line + "\n")
    except OSError:
        pass
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
