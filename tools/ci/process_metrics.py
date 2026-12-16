#!/usr/bin/env python3
"""Sample a running Linux server process once per second into an auditable CSV.

Process CPU, RSS and thread count come directly from /proc/<pid>. JVM heap and
JStat GC counters are read from a long-lived `jstat -gc` sampler when present.
Stop-the-world GC pause count/time are parsed from the JVM's unified GC log via
`gc_parse.py`. Network byte counters come from /proc/<pid>/net/dev and therefore
belong to the PID's network namespace, NOT to the process alone. Put the server
in a dedicated network namespace before treating those counters as server-only.

Example (run from the server working directory):
  python3 tools/ci/process_metrics.py --pid "$PID" \
    --output metrics.csv --summary metrics-summary.txt \
    --phase-file phase.txt --gc-log gc.log --interval 1

The sampler never starts, signals, or configures the server. It stops when the
same PID exits, changes identity, or an optional duration expires. It refuses to
overwrite output files. Missing JVM/GC data is written as an empty CSV cell, not
as a measured zero.
"""
from __future__ import annotations

import argparse
import csv
import datetime as dt
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import threading
import time
from typing import Any

_TOOL_DIR = Path(__file__).resolve().parent
if str(_TOOL_DIR) not in sys.path:
    sys.path.insert(0, str(_TOOL_DIR))

try:
    from gc_parse import parse as parse_gc_log
except ImportError:  # pragma: no cover - protects direct copies of the script
    parse_gc_log = None  # type: ignore[assignment]

CSV_FIELDS = (
    "timestamp_utc",
    "elapsed_s",
    "phase",
    "pid",
    "process_starttime_ticks",
    "cpu_cores",
    "cpu_pct_one_core",
    "cpu_pct_host",
    "host_logical_cores",
    "rss_bytes",
    "jvm_heap_used_bytes",
    "gc_pause_count_total",
    "gc_pause_time_ms_total",
    "jstat_gc_events_total",
    "jstat_gc_time_ms_total",
    "jstat_status",
    "jstat_age_s",
    "threads",
    "network_scope",
    "network_status",
    "netns_inode",
    "netns_rx_bytes_total",
    "netns_tx_bytes_total",
    "netns_rx_bytes_delta",
    "netns_tx_bytes_delta",
    "gc_log_status",
)


def parse_proc_stat(text: str) -> dict[str, int]:
    """Parse CPU ticks and start time despite spaces/parentheses in comm."""
    close = text.rfind(")")
    if close < 0:
        raise ValueError("/proc stat is missing its closing comm parenthesis")
    fields = text[close + 2 :].split()  # field 3 (state) is fields[0]
    if len(fields) <= 19:
        raise ValueError("/proc stat has fewer than 22 fields")
    return {
        "cpu_ticks": int(fields[11]) + int(fields[12]),  # utime + stime
        "starttime_ticks": int(fields[19]),              # field 22
    }


def parse_proc_status(text: str) -> dict[str, int | None]:
    """Return RSS bytes and thread count, leaving absent kernel fields unknown."""
    rss_bytes: int | None = None
    threads: int | None = None
    for line in text.splitlines():
        if line.startswith("VmRSS:"):
            parts = line.split()
            if len(parts) >= 2:
                rss_bytes = int(parts[1]) * 1024  # Linux reports VmRSS in KiB.
        elif line.startswith("Threads:"):
            parts = line.split()
            if len(parts) >= 2:
                threads = int(parts[1])
    return {"rss_bytes": rss_bytes, "threads": threads}


def parse_net_dev(text: str) -> dict[str, int]:
    """Sum RX/TX bytes across interfaces in this network namespace."""
    rx_bytes = 0
    tx_bytes = 0
    for line in text.splitlines()[2:]:
        if ":" not in line:
            continue
        _interface, counters = line.split(":", 1)
        values = counters.split()
        if len(values) < 16:
            continue
        try:
            rx_bytes += int(values[0])
            tx_bytes += int(values[8])
        except ValueError:
            continue
    return {"rx_bytes": rx_bytes, "tx_bytes": tx_bytes}


def parse_jstat_sample(header_line: str, values_line: str) -> dict[str, int | float] | None:
    """Parse one `jstat -gc` header/value pair; heap values are in KiB."""
    header = header_line.split()
    values = values_line.split()
    if not header or len(header) != len(values):
        return None
    try:
        columns = {name: float(value.replace(",", ".")) for name, value in zip(header, values)}
    except ValueError:
        return None

    heap_columns = ("S0U", "S1U", "EU", "OU")
    heap_used_bytes: int | None
    if all(name in columns for name in heap_columns):
        heap_used_bytes = round(sum(columns[name] for name in heap_columns) * 1024)
    else:
        heap_used_bytes = None

    gc_count_columns = ("YGC", "FGC", "CGC")
    present_counts = [columns[name] for name in gc_count_columns if name in columns]
    gc_events_total = round(sum(present_counts)) if present_counts else None
    if "GCT" in columns:
        gc_time_ms_total = round(columns["GCT"] * 1000, 3)
    else:
        time_columns = ("YGCT", "FGCT", "CGCT")
        present_times = [columns[name] for name in time_columns if name in columns]
        gc_time_ms_total = round(sum(present_times) * 1000, 3) if present_times else None

    result: dict[str, int | float] = {}
    if heap_used_bytes is not None:
        result["jvm_heap_used_bytes"] = heap_used_bytes
    if gc_events_total is not None:
        result["jstat_gc_events_total"] = gc_events_total
    if gc_time_ms_total is not None:
        result["jstat_gc_time_ms_total"] = gc_time_ms_total
    return result


def read_proc_snapshot(pid: int, proc_root: Path = Path("/proc")) -> dict[str, Any]:
    """Read one consistent-enough point sample; caller handles process exit."""
    proc_dir = proc_root / str(pid)
    stat = parse_proc_stat((proc_dir / "stat").read_text(encoding="ascii"))
    status = parse_proc_status((proc_dir / "status").read_text(encoding="ascii", errors="replace"))
    try:
        net = parse_net_dev((proc_dir / "net/dev").read_text(encoding="ascii", errors="replace"))
        network_status = "ok"
    except (OSError, ValueError):
        # Network-namespace accounting is useful but optional; never lose the
        # process CPU/RSS sample just because this /proc view is restricted.
        net = {"rx_bytes": None, "tx_bytes": None}
        network_status = "unavailable"
    try:
        netns_link = os.readlink(proc_dir / "ns/net")
    except OSError:
        netns_link = ""
    match = re.fullmatch(r"net:\[(\d+)\]", netns_link)
    return {
        **stat,
        **status,
        **net,
        "network_status": network_status,
        "netns_inode": match.group(1) if match else "",
    }


def _jstat_header(tokens: list[str]) -> bool:
    return "S0U" in tokens and "OU" in tokens and ("YGC" in tokens or "GCT" in tokens)


class JStatReader:
    """Run jstat at the requested interval and expose its freshest parsed row."""

    def __init__(self, pid: int, interval_s: float, mode: str) -> None:
        self.proc: subprocess.Popen[str] | None = None
        self._lock = threading.Lock()
        self._latest: tuple[float, dict[str, int | float]] | None = None
        self._thread: threading.Thread | None = None
        self.initial_status = "disabled" if mode == "none" else "unavailable"
        if mode == "none":
            return
        executable = shutil.which("jstat") if mode == "auto" else shutil.which(mode)
        if not executable:
            self.initial_status = "unavailable:jstat-not-found"
            return
        interval_ms = max(100, round(interval_s * 1000))
        try:
            self.proc = subprocess.Popen(
                [executable, "-gc", str(pid), str(interval_ms)],
                stdin=subprocess.DEVNULL,
                stdout=subprocess.PIPE,
                stderr=subprocess.DEVNULL,
                text=True,
                bufsize=1,
            )
        except OSError as exc:
            self.initial_status = f"unavailable:{type(exc).__name__}"
            return
        self.initial_status = "starting"
        self._thread = threading.Thread(target=self._read_rows, name="jstat-reader", daemon=True)
        self._thread.start()

    def _read_rows(self) -> None:
        assert self.proc is not None and self.proc.stdout is not None
        header: str | None = None
        try:
            for line in self.proc.stdout:
                tokens = line.split()
                if _jstat_header(tokens):
                    header = line
                    continue
                if header is None:
                    continue
                sample = parse_jstat_sample(header, line)
                if sample is not None:
                    with self._lock:
                        self._latest = (time.monotonic(), sample)
        except (OSError, ValueError):
            return

    def sample(self, now: float, interval_s: float) -> tuple[dict[str, int | float], str, float | None]:
        with self._lock:
            latest = self._latest
        if latest is None:
            if self.proc is None:
                return {}, self.initial_status, None
            if self.proc.poll() is not None:
                return {}, f"exit:{self.proc.returncode}", None
            return {}, "pending", None
        updated, data = latest
        age = max(0.0, now - updated)
        return data, ("ok" if age <= max(3 * interval_s, 3.0) else "stale"), age

    def close(self) -> None:
        if self.proc is not None and self.proc.poll() is None:
            self.proc.terminate()
            try:
                self.proc.wait(timeout=2)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait(timeout=2)
        if self._thread is not None:
            self._thread.join(timeout=2)


def _phase(path: Path | None) -> str:
    if path is None:
        return "unspecified"
    try:
        value = path.read_text(encoding="utf-8").strip()
    except OSError:
        return "unknown"
    return value or "unknown"


def _gc_sample(path: Path | None) -> tuple[int | None, float | None, str]:
    if path is None:
        return None, None, "unconfigured"
    if parse_gc_log is None:
        return None, None, "parser-unavailable"
    try:
        result = parse_gc_log(path)
    except (OSError, UnicodeError, ValueError):
        return None, None, "error"
    if result is None:
        return None, None, "missing"
    unparsed = int(result.get("by_phase", {}).get("unparsed", 0))
    if unparsed:
        return None, None, f"unparsed:{unparsed}"
    return int(result["pauses"]), float(result["total_ms"]), "ok"


def _utc_now() -> str:
    return dt.datetime.now(dt.timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")


def _format(value: Any) -> Any:
    return "" if value is None else value


def _write_summary(path: Path | None, lines: list[str]) -> None:
    text = "\n".join(lines) + "\n"
    print(text, end="")
    if path is not None:
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open("x", encoding="utf-8") as stream:
            stream.write(text)


def collect(args: argparse.Namespace) -> int:
    output = Path(args.output)
    summary_path = Path(args.summary) if args.summary else None
    phase_path = Path(args.phase_file) if args.phase_file else None
    gc_path = Path(args.gc_log) if args.gc_log else None
    output.parent.mkdir(parents=True, exist_ok=True)
    if summary_path is not None and summary_path.resolve() == output.resolve():
        raise ValueError("CSV and summary output paths must differ")

    proc_root = Path(args.proc_root)
    initial = read_proc_snapshot(args.pid, proc_root)
    expected_start = initial["starttime_ticks"]
    try:
        clock_ticks = int(os.sysconf("SC_CLK_TCK"))
    except (ValueError, OSError, AttributeError):
        clock_ticks = 100
    logical_cores = max(1, os.cpu_count() or 1)
    jstat = JStatReader(args.pid, args.interval, args.jstat)

    sample_count = 0
    jstat_samples = 0
    gc_log_samples = 0
    phase_counts: dict[str, int] = {}
    previous_ticks = int(initial["cpu_ticks"])
    previous_net_rx = initial.get("rx_bytes")
    previous_net_tx = initial.get("tx_bytes")
    previous_time = time.monotonic()
    start_time = previous_time
    latest_row: dict[str, Any] | None = None
    output_existed = output.exists()
    summary_existed = summary_path.exists() if summary_path is not None else False
    if output_existed:
        jstat.close()
        raise FileExistsError(f"refusing to overwrite {output}")
    if summary_existed:
        jstat.close()
        raise FileExistsError(f"refusing to overwrite {summary_path}")

    try:
        with output.open("x", encoding="utf-8", newline="") as stream:
            writer = csv.DictWriter(stream, fieldnames=CSV_FIELDS, extrasaction="ignore")
            writer.writeheader()
            stream.flush()
            next_sample = start_time
            while True:
                now = time.monotonic()
                elapsed = now - start_time
                if args.duration is not None and elapsed >= args.duration:
                    break
                try:
                    snapshot = read_proc_snapshot(args.pid, proc_root)
                except (FileNotFoundError, ProcessLookupError, PermissionError, OSError):
                    break
                if snapshot["starttime_ticks"] != expected_start:
                    print("process identity changed; stopping sampler", file=sys.stderr)
                    break

                interval = max(0.0, now - previous_time)
                cpu_cores = None
                if interval > 0 and snapshot["cpu_ticks"] >= previous_ticks:
                    cpu_cores = (snapshot["cpu_ticks"] - previous_ticks) / clock_ticks / interval
                cpu_pct_one_core = cpu_cores * 100.0 if cpu_cores is not None else None
                cpu_pct_host = cpu_cores / logical_cores * 100.0 if cpu_cores is not None else None
                net_rx = snapshot.get("rx_bytes")
                net_tx = snapshot.get("tx_bytes")
                net_rx_delta = (
                    net_rx - previous_net_rx
                    if net_rx is not None and previous_net_rx is not None and net_rx >= previous_net_rx
                    else None
                )
                net_tx_delta = (
                    net_tx - previous_net_tx
                    if net_tx is not None and previous_net_tx is not None and net_tx >= previous_net_tx
                    else None
                )
                jstat_data, jstat_status, jstat_age = jstat.sample(now, args.interval)
                if jstat_data.get("jvm_heap_used_bytes") is not None:
                    jstat_samples += 1
                gc_pause_count, gc_pause_time_ms, gc_log_status = _gc_sample(gc_path)
                if gc_log_status == "ok":
                    gc_log_samples += 1
                phase = _phase(phase_path)
                phase_counts[phase] = phase_counts.get(phase, 0) + 1
                row = {
                    "timestamp_utc": _utc_now(),
                    "elapsed_s": f"{elapsed:.3f}",
                    "phase": phase,
                    "pid": args.pid,
                    "process_starttime_ticks": expected_start,
                    "cpu_cores": f"{cpu_cores:.4f}" if cpu_cores is not None else "",
                    "cpu_pct_one_core": f"{cpu_pct_one_core:.2f}" if cpu_pct_one_core is not None else "",
                    "cpu_pct_host": f"{cpu_pct_host:.2f}" if cpu_pct_host is not None else "",
                    "host_logical_cores": logical_cores,
                    "rss_bytes": snapshot.get("rss_bytes"),
                    "jvm_heap_used_bytes": jstat_data.get("jvm_heap_used_bytes"),
                    "gc_pause_count_total": gc_pause_count,
                    "gc_pause_time_ms_total": gc_pause_time_ms,
                    "jstat_gc_events_total": jstat_data.get("jstat_gc_events_total"),
                    "jstat_gc_time_ms_total": jstat_data.get("jstat_gc_time_ms_total"),
                    "jstat_status": jstat_status,
                    "jstat_age_s": f"{jstat_age:.3f}" if jstat_age is not None else "",
                    "threads": snapshot.get("threads"),
                    "network_scope": "pid_network_namespace",
                    "network_status": snapshot.get("network_status", "unknown"),
                    "netns_inode": snapshot.get("netns_inode", ""),
                    "netns_rx_bytes_total": net_rx,
                    "netns_tx_bytes_total": net_tx,
                    "netns_rx_bytes_delta": net_rx_delta,
                    "netns_tx_bytes_delta": net_tx_delta,
                    "gc_log_status": gc_log_status,
                }
                writer.writerow({key: _format(value) for key, value in row.items()})
                stream.flush()
                latest_row = row
                sample_count += 1
                previous_ticks = int(snapshot["cpu_ticks"])
                previous_net_rx = int(net_rx) if net_rx is not None else previous_net_rx
                previous_net_tx = int(net_tx) if net_tx is not None else previous_net_tx
                previous_time = now

                next_sample += args.interval
                delay = max(0.0, next_sample - time.monotonic())
                if delay:
                    time.sleep(delay)
    finally:
        jstat.close()

    duration = (time.monotonic() - start_time)
    def last(name: str) -> str:
        if latest_row is None or latest_row.get(name) in (None, ""):
            return "unavailable"
        return str(latest_row[name])

    summary_lines = [
        f"samples={sample_count}",
        f"requested_interval_s={args.interval:g}",
        f"observed_duration_s={duration:.3f}",
        "network_scope=PID network namespace counters; not process-local",
        "cpu_scope=process user+system ticks; cpu_pct_one_core may exceed 100",
        f"phases={','.join(f'{key}:{value}' for key, value in sorted(phase_counts.items())) or 'unavailable'}",
        f"jstat_samples_with_heap={jstat_samples}",
        f"last_jstat_status={last('jstat_status')}",
        f"last_cpu_cores={last('cpu_cores')}",
        f"last_cpu_pct_host={last('cpu_pct_host')}",
        f"last_rss_bytes={last('rss_bytes')}",
        f"last_jvm_heap_used_bytes={last('jvm_heap_used_bytes')}",
        f"last_gc_pause_count_total={last('gc_pause_count_total')}",
        f"last_gc_pause_time_ms_total={last('gc_pause_time_ms_total')}",
        f"last_threads={last('threads')}",
        f"last_network_status={last('network_status')}",
        f"last_netns_rx_bytes_total={last('netns_rx_bytes_total')}",
        f"last_netns_tx_bytes_total={last('netns_tx_bytes_total')}",
        f"gc_log_samples={gc_log_samples}",
    ]
    _write_summary(summary_path, summary_lines)
    if sample_count == 0:
        print("no process samples were written", file=sys.stderr)
        return 3
    return 0


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pid", type=int, required=True, help="server process ID")
    parser.add_argument("--output", required=True, help="new CSV output path; existing files are refused")
    parser.add_argument("--summary", help="optional new plain-text summary path")
    parser.add_argument("--phase-file", help="text file containing the current phase label")
    parser.add_argument("--gc-log", help="JDK unified GC log to parse incrementally")
    parser.add_argument("--proc-root", default="/proc", help=argparse.SUPPRESS)
    parser.add_argument("--interval", type=float, default=1.0, help="sampling interval in seconds (default: 1)")
    parser.add_argument("--duration", type=float, help="optional maximum sampling duration in seconds")
    parser.add_argument("--jstat", choices=("auto", "none"), default="auto", help="JVM telemetry source (default: auto-detect jstat)")
    return parser


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    if args.pid <= 0:
        print("--pid must be positive", file=sys.stderr)
        return 2
    if args.interval < 0.05:
        print("--interval must be at least 0.05 seconds", file=sys.stderr)
        return 2
    if args.duration is not None and args.duration <= 0:
        print("--duration must be positive", file=sys.stderr)
        return 2
    try:
        return collect(args)
    except (OSError, ValueError) as exc:
        print(f"process_metrics: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
