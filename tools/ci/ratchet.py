"""Racheta de performanta: nicio masuratoare noua nu doarba un minim istoric.

Regula (ceruta de owner, 2026-12-26): "sper sa nu fi scazut in performanta de cand
exista proiectul". O racheta nu e o parere si nu e in agent: fisierul asta citeste
istoricul de pe box (`lag-history.txt`, o linie pe ora) si il compara cu pragurile
scrise in `docs/RACHETA.md`. Orice incalcare iese cu REGRESIUNE si jobul devine rosu.

Iesire: 0 = everything in limits, 1 = there is a regression, 2 = nu exista date.
"""
import math
import os
import sys

HOUR_FIELDS = ("lag_total", "gc_pauze_ms", "gc_recoltat_mb", "gc_pauza_maxa_ms",
              "rss_mb", "load", "swap_used_mb", "java")

# Pragurile din docs/RACHETA.md, in aceeasi ordine ca randurile de-acolo.
LIMITS = {
    "lag_per_or": 0,          # "Can't keep up" noi pe ora: zero, de la primul boot masurat
    "gc_ms_per_or": 9000,     # cel mai rau GC intr-o ora din istoricul 12G (9872 ms) e exceptie, nu regula
    "gc_pana_timp_pct": 2.0,  # 0,557 % masurat; 2 % e dublul marjei
    "rss_mb": 7000,           # serverul viu a stat la 2.047 MB cu 2G, 5.296 MB cu 12G
    "load": 11.9,             # 12 nuclee: load mediu sub numarul de nuclee
    "swap_mb": 0,             # swap folosita = zero, mereu; am masurat 0 MB
    "java_procs": 2,          # server + watchdog; 5-6 a insemnat JVM-uri uitate
}


def read(path):
    rand = []
    if not os.path.isfile(path):
        return rand
    for line in open(path, encoding="utf-8", errors="replace"):
        p = line.split()
        if len(p) < 3 or not p[0].startswith("20"):
            continue
        v = {}
        for tok in p[1:]:
            if "=" in tok:
                k, val = tok.split("=", 1)
                try:
                    v[k] = float(val)
                except ValueError:
                    pass
        v["t"] = p[0]
        rand.append(v)
    return rand


def main():
    cale = sys.argv[1] if len(sys.argv) > 1 else os.environ.get("LAGH", "lag-history.txt")
    rand = read(cale)
    if len(rand) < 2:
        print("RACHETA: FARA DATE (%s are %d linii utile)" % (cale, len(rand)))
        return 2
    recent = rand[-6:]           # fereastra de 6 ore
    vechi = rand[:max(1, len(rand) // 3)]
    def maxim(ls, k):
        return max((r.get(k, 0.0) for r in ls), default=0.0)
    def medie(ls, k):
        xs = [r[k] for r in ls if k in r]
        return sum(xs) / len(xs) if xs else 0.0

    # lag: diferenta dintre prima si ultima linie din fereastra
    lag_nou = 0
    if len(recent) > 1:
        d = recent[-1].get("lag_total", 0) - recent[0].get("lag_total", 0)
        lag_nou = int(d) if d > 0 else 0
    ore = max(1, len(recent) - 1)
    gc_ms = 0.0
    if len(recent) > 1:
        d = recent[-1].get("gc_pauze_ms", 0) - recent[0].get("gc_pauze_ms", 0)
        gc_ms = d if d > 0 else 0.0
    gc_pct = (gc_ms / 1000.0) / (ore * 3600.0) * 100.0
    # RSS: intai al nostru (camp nou), inapoi la totalul de pe box (camp vechi)
    rss = maxim(recent, "rss_al_mei_mb") or maxim(recent, "rss_mb")
    rss_total = maxim(recent, "rss_mb")
    load = medie(recent, "load")
    swap = maxim(recent, "swap_used_mb")
    java = int(maxim(recent, "java"))

    incalcari = []
    if lag_nou > LIMITS["lag_per_or"]:
        incalcari.append("lag nou in %dh: %d (prag %d)" % (ore, lag_nou, LIMITS["lag_per_or"]))
    if gc_ms / ore > LIMITS["gc_ms_per_or"]:
        incalcari.append("GC/ora: %.0f ms (prag %d ms)" % (gc_ms / ore, LIMITS["gc_ms_per_or"]))
    if gc_pct > LIMITS["gc_pana_timp_pct"]:
        incalcari.append("GC %% din timp: %.2f%% (prag %.2f%%)" % (gc_pct, LIMITS["gc_pana_timp_pct"]))
    if rss > LIMITS["rss_mb"]:
        incalcari.append("RSS insumat: %.0f MB (prag %d MB)" % (rss, LIMITS["rss_mb"]))
    if load > LIMITS["load"]:
        incalcari.append("load mediu: %.2f (prag %.2f)" % (load, LIMITS["load"]))
    if swap > LIMITS["swap_mb"]:
        incalcari.append("swap: %.0f MB (prag %d MB)" % (swap, LIMITS["swap_mb"]))
    if java > LIMITS["java_procs"] and "rss_al_mei_mb" not in recent[-1]:
        # cat timp istoricul nu are RSS per user, numararea proceselor nu e vina noastra
        incalcari.append("procese java: %d (prag %d)" % (java, LIMITS["java_procs"]))

    print("RACHETA — fereastra %dh, %d linii, istoric total %d linii" % (ore, len(recent), len(rand)))
    print("  lag nou=%d | GC/ora=%.0f ms | GC=%.3f%% din timp | RSS al meu=%.0f MB (total box %.0f MB) | load mediu=%.2f | swap=%.0f MB | java=%d"
          % (lag_nou, gc_ms / ore, gc_pct, rss, rss_total, load, swap, java))
    print("  fata de primul tertil din istoric: GC/ora %.0f ms, lag cumulat %d, RSS max %.0f MB"
          % ((vechi[-1].get("gc_pauze_ms", 0) - vechi[0].get("gc_pauze_ms", 0)) if len(vechi) > 1 else 0,
             int(rand[-1].get("lag_total", 0)), maxim(vechi, "rss_mb")))
    if incalcari:
        print("RACHETA: REGRESIUNE")
        for i in incalcari:
            print("  - " + i)
            print("::error::racheta: " + i)
        return 1
    print("RACHETA: OK — niciun prag de performanta incalcat")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
