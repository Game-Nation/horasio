#!/bin/bash
cd "$(dirname "$0")"
t=$(date -u +%Y-%m-%dT%H:%MZ)
lag=$(grep -c "Can't keep up" live.log 2>/dev/null | head -1 || true); lag=${lag:-0}
nj=$(pgrep -c -x java 2>/dev/null | head -1 || true); nj=${nj:-0}
rss=$(ps -eo rss=,comm= | awk '$2=="java"{s+=$1} END{print int(s/1024)}')
# Orfan = java de peste 30 min care NU e serverul viu (java.pid) si nici
# copil al watchdog-ului (pid). Acestia tineau 12 GB RSS si load 11.
live=$(cat java.pid 2>/dev/null); wp=$(cat pid 2>/dev/null)
straini=0
for orf in $(ps -eo pid=,etimes=,comm= | awk '$3=="java" && $2>1800 {print $1}'); do
  [ "$orf" = "$live" ] && continue
  ppa=$(awk '{print $4}' /proc/$orf/stat 2>/dev/null || echo 0)
  [ "$ppa" = "$wp" ] && continue
  u=$(stat -c %U /proc/$orf 2>/dev/null || echo dispus)
  if [ "$u" = "$(id -un)" ]; then
    kill -9 "$orf" 2>/dev/null && echo "$t omor_orfan_java $orf" >> lag-history.txt
  else
    straini=$(( straini + $(ps -o rss= -p "$orf" 2>/dev/null | tr -d ' ' || echo 0) / 1024 ))
  fi
done
# GC, in aceeasi rigla cu lag_total: contori cumulative din gc.log.
# Diferenta a doua linii = ce s-a intamplat intr-o ora.
gcn=0; gtot=0; gmax=0; greal=0
if [ -s gc.log ]; then
  gcn=$(grep -c "Pause" gc.log 2>/dev/null | head -1 || true); gcn=${gcn:-0}
  gtot=$(grep -oE "[0-9]+\.[0-9]+ms" gc.log 2>/dev/null | sed 's/ms//' | awk '{x+=$1} END{printf "%.0f", x+0}')
  gmax=$(grep -oE "[0-9]+\.[0-9]+ms" gc.log 2>/dev/null | sed 's/ms//' | sort -g | tail -1 || true); gmax=${gmax:-0}
  greal=$(grep -oE "[0-9]+M->[0-9]+M" gc.log 2>/dev/null | sed 's/M->/ /;s/M//;s/[^0-9 ]//g' | awk '{a=$1-$2; if(a>0) s+=a} END{printf "%d", s+0}')
fi
mspt=$(grep -oE "Mean tick time: [0-9]+\\.[0-9]+ ms" live.log 2>/dev/null | tail -1 | grep -oE "[0-9]+\\.[0-9]+" | head -1 || true); mspt=${mspt:-0}
# RSS doar al meu, ca sa nu plateasca serverul nostru pentru JVM-urile altcuiva
# de pe aceiasi masina (masurat: mcrunner=2047MB, pteroda+=12524MB).
rsalm=$(ps -eo user=,rss=,comm= | awk -v me="$(id -un)" '$3=="java" && $1==me {s+=$2} END{printf "%d", s/1024}')
ramt=$(awk '/^MemTotal:/{print int($2/1024)}' /proc/meminfo 2>/dev/null || echo 0)
swapu=$(free -m 2>/dev/null | awk '/^Swap:/{print $3}' || echo 0)
echo "$t lag_total=$lag java=$nj rss_mb=${rss:-0} straini_externi_mb=$straini load=$(cut -d' ' -f1 /proc/loadavg) gc_pauze_nr=$gcn gc_pauze_ms=$gtot gc_pauza_maxa_ms=$gmax gc_recoltat_mb=$greal ram_total_mb=$ramt swap_used_mb=${swapu:-0} mspt=$mspt rss_al_mei_mb=${rsalm:-0}" >> lag-history.txt
tail -n 400 lag-history.txt > lag-history.tmp 2>/dev/null && mv -f lag-history.tmp lag-history.txt || true
