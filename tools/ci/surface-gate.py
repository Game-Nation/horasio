#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Cat din server e in mana Rust, numarat din cod, nu din discurs.

Nu cauta nume de fisier asemanatoare: citeste SIMBOLURILE JNI. Un simbol
`Java_ro_oxihybrid_net_PacketCompressHook_packetDeflate` spune exact ce clasa
Java si ce metoda cheama Rust-ul, deci „montat” inseamna ca exista clasa
respectiva in repo si ca cineva cheama metoda respectiva.

Regulile:
  SCRIS    = nucleul scoate macar un simbol JNI;
  PUNTE    = clasa Java respective exista in `mods/oxihybrid-core`;
  CHEMAT   = metoda de pe punte e apelata din alt fisier decat fisierul ei;
  MONTAT   = PUNTE + CHEMAT;
  PRIN POARTA = clasa de punte e tinta unui transformer inregistrat in agent.

Iese mereu cu 0: e inventar, nu nota de inspectie.
"""
import os
import re

RADACINA = os.environ.get("GITHUB_WORKSPACE") or os.getcwd()
NUCLEE = os.path.join(RADACINA, "native", "kernels")
JAVA = os.path.join(RADACINA, "mods", "oxihybrid-core", "src", "main", "java")
AGENT = os.path.join(JAVA, "ro", "oxihybrid", "core", "agent", "OxiAgent.java")


def citeste(cale):
    try:
        with open(cale, encoding="utf-8", errors="replace") as f:
            return f.read()
    except OSError:
        return ""


def desface(simbol):
    rest = simbol[len("Java_"):]
    parti = rest.split("_")
    if len(parti) < 3:
        return None, None
    return "/".join(parti[:-1]), parti[-1]


def main():
    carti = {}
    for rad, _, fisiere in os.walk(JAVA):
        for f in fisiere:
            if f.endswith(".java"):
                cale = os.path.join(rad, f)
                carti[cale] = citeste(cale)
    agent = citeste(AGENT)
    inregistrate = re.findall(r"addTransformer\(\s*new\s+([A-Za-z0-9_]+)", agent)
    tinte = re.findall(r'(?:TARGET|HOOK_OWNER)\s*=\s*"([^"]+)"', agent)

    randuri = []
    if not os.path.isdir(NUCLEE):
        print("NU EXISTA %s" % NUCLEE)
        return 0
    for d in sorted(os.listdir(NUCLEE)):
        if not os.path.isdir(os.path.join(NUCLEE, d)):
            continue
        text = citeste(os.path.join(NUCLEE, d, "src", "jni.rs"))
        simboluri = sorted(set(re.findall(r"Java_[A-Za-z0-9_]+", text))) if text else []
        punte = chemat = in_agent = 0
        for s in simboluri:
            cls, met = desface(s)
            if not cls or not met:
                continue
            cale = os.path.join(JAVA, cls + ".java")
            if not os.path.isfile(cale):
                continue
            punte += 1
            if cls in tinte:
                in_agent += 1
            for alta, continut in carti.items():
                if alta == cale:
                    continue
                if re.search(r"\b" + re.escape(met) + r"\s*\(", continut):
                    chemat += 1
                    break
        if not simboluri:
            stare = "FARA JNI (nu poate atinge nimic)"
        elif punte == 0:
            stare = "SIMBOL JNI, FARA CLASA PUNTE"
        elif chemat == 0:
            stare = "PUNTE, NIMENI N-O CHEAMA"
        elif in_agent:
            stare = "MONTAT PRIN POARTA DE AGENT"
        else:
            stare = "MONTAT DIN JAVA (mixin/hook direct)"
        randuri.append((d, len(simboluri), punte, chemat, in_agent, stare))

    total = len(randuri) or 1
    montate = [x for x in randuri if x[5].startswith("MONTAT")]
    cu_jni = [x for x in randuri if x[1] > 0]
    cu_punte = [x for x in randuri if x[2] > 0]
    print("INVENTAR RUST — numarat din simbolurile JNI")
    print("  nuclee: %d | cu JNI: %d | cu punte: %d | MONTATE: %d"
          % (len(randuri), len(cu_jni), len(cu_punte), len(montate)))
    print("  intrari JNI: %d | punti: %d | chemari: %d | prin poarta de agent: %d"
          % (sum(x[1] for x in randuri), sum(x[2] for x in randuri),
             sum(x[3] for x in randuri), sum(x[4] for x in randuri)))
    print("  portile inregistrate in agent (%d): %s"
          % (len(set(inregistrate)), ", ".join(sorted(set(inregistrate))) or "niciuna"))
    print("  tinte ASM/HOOK citite din agent: %d" % len(set(tinte)))
    for d, j, p, c, a, s in randuri:
        print("  %-15s jni=%-3d punte=%-3d chemat=%-2d agent=%-2d %s" % (d, j, p, c, a, s))
    print("SUPRAFATA: %d/%d nuclee montate = %.0f%% | %d/%d punti chemate = %.0f%%"
          % (len(montate), total, 100.0 * len(montate) / total,
             len(montate), max(1, len(cu_punte)), 100.0 * len(montate) / max(1, len(cu_punte))))
    rest = [x for x in randuri if not x[5].startswith("MONTAT") and x[1] > 0]
    print("URMATORII LANTURI DE MONTAT (dupa intrari JNI):")
    for d, j, p, c, a, s in sorted(rest, key=lambda x: -x[1])[:10]:
        print("  %-15s %s | %d intrari | %d punti" % (d, s, j, p))
    dead = [x[0] for x in randuri if x[1] == 0]
    if dead:
        print("NU POT ATINGE NIMIC pina nu au jni.rs: %s" % ", ".join(dead))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
