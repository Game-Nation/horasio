#!/usr/bin/env bash
# Sample one process's CPU and RSS into a TSV until it dies.
#
#   sample_proc.sh PID OUT.tsv
#
# Format: elapsed_ms <TAB> cpu_percent_of_one_core <TAB> rss_kb <TAB> cores <TAB> epoch_ms
#
# WHY /proc AND NOT ps OR jcmd: ps is a second process that samples at its own
# interval and rounds; jcmd needs the same JVM to cooperate and returns after
# the hold is over. /proc/<pid>/stat is the kernel's own accounting, updated on
# every context switch, and reading it costs nothing measurable.
#
# Field positions are 1-based and the second field (comm) may contain spaces
# and parentheses, so the split starts after the last ')' on the line. That
# detail has broken every naive parser of this file, including one in this repo.
set -uo pipefail
PID="${1:?usage: sample_proc.sh PID OUT.tsv}"
OUT="${2:?usage: sample_proc.sh PID OUT.tsv}"

clk=$(getconf CLK_TCK 2>/dev/null || echo 100)
cores=$(nproc 2>/dev/null || echo 1)
: > "$OUT"
t0=$(date +%s%N)
prev_ticks=""
prev_t="$t0"
prev_st=""
prev_total=""

while kill -0 "$PID" 2>/dev/null; do
  stat=$(cat "/proc/$PID/stat" 2>/dev/null) || break
  rest=${stat##*\) }
  # shellcheck disable=SC2086  # deliberate word split of the remaining fields
  set -- $rest
  # After the split, $12 is utime and $13 is stime (fields 14 and 15 of the
  # original line, minus comm and state that the split consumed).
  ticks=$(( ${12} + ${13} ))
  rss=$(awk '/^VmRSS:/{print $2; exit}' "/proc/$PID/status" 2>/dev/null)
  t1=$(date +%s%N)
  el=$(( (t1 - t0) / 1000000 ))
  pct=0
  interval_ms=$(( (t1 - prev_t) / 1000000 ))
  if [ -n "$prev_ticks" ] && [ "$interval_ms" -gt 0 ] && [ "$ticks" -ge "$prev_ticks" ]; then
    pct=$(( (ticks - prev_ticks) * 100000 / clk / interval_ms ))
  fi
  # THE VM'S OWN LOSS, NOT THE PROCESS'S. A shared runner can be starved by a
  # neighbour while this process sits at 30% CPU, and the bots then miss a
  # keep-alive for a reason that has nothing to do with the server. /proc/stat
  # field 8 (steal) over the same interval, as hundredths of a percent of the
  # machine's total time -- the number `top` prints as `st`.
  st_now=""
  total_now=""
  # $9 is steal ($8 is softirq -- getting this wrong once measured softirq as
  # if the neighbour had taken the machine, and the field is exactly why the
  # comment names positions instead of trusting the eye).
  if sline=$(awk 'NR==1{print $9, $2+$3+$4+$5+$6+$7+$8+$9}' /proc/stat 2>/dev/null) \
       && [ -n "$sline" ]; then
    # shellcheck disable=SC2086  # two fields by design
    set -- $sline
    st_now=$1
    total_now=$2
  fi
  steal_pct=0
  if [ -n "$prev_st" ] && [ -n "$st_now" ] && [ -n "$prev_total" ] \
       && [ "$total_now" -gt "$prev_total" ] && [ "$st_now" -ge "$prev_st" ]; then
    steal_pct=$(( (st_now - prev_st) * 10000 / (total_now - prev_total) ))
  fi
  [ -n "$st_now" ] && prev_st=$st_now
  [ -n "$total_now" ] && prev_total=$total_now
  prev_ticks="$ticks"
  prev_t="$t1"
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$el" "$pct" "${rss:-0}" "$cores" "$((t1 / 1000000))" "$steal_pct" >> "$OUT"
  sleep 2
done
