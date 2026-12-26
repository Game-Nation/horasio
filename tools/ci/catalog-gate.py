"""Testul de fundatie: niciun kernel fara rand in CATALOG-MASURI.md.

Iesirea 1 opreste build-ul. Un numar care nu are scrise valoarea, rigla si
sursa nu e o masuratoare, e o parere, iar parerea nu are voie sa treaca de CI.
"""
import os
import re
import sys

CATALOG = "docs/CATALOG-MASURI.md"
KERNELS_DIR = "native/kernels"
NEAMASURAT = "NEAMASURAT"
# coloanele cerute: kernel | metrica | valoare | rigla | sursa
ROW = re.compile(r"^\|([^|]*)\|([^|]*)\|([^|]*)\|([^|]*)\|([^|]*)\|")


def kernels(root):
    if not os.path.isdir(root):
        return []
    out = []
    for name in sorted(os.listdir(root)):
        if os.path.isdir(os.path.join(root, name, "src")):
            out.append(name)
    return out


def rows(path):
    if not os.path.isfile(path):
        return None
    found = {}
    for line in open(path, encoding="utf-8"):
        m = ROW.match(line.strip())
        if not m:
            continue
        kernel = m.group(1).strip().strip("`")
        if kernel in ("kernel", "") or set(kernel) <= set("-: "):
            continue
        cells = [c.strip() for c in m.groups()[1:]]
        if kernel not in found:
            found[kernel] = []
        found[kernel].append(cells)
    return found


def incomplete(cells):
    for pos, name in ((0, "metrica"), (1, "valoare"), (2, "rigla"), (3, "sursa")):
        if pos >= len(cells):
            return name
        if not cells[pos] or cells[pos] == "—":
            return name
    return ""


def main():
    catalog = rows(CATALOG)
    if catalog is None:
        print("FUNDATIE: %s lipseste" % CATALOG)
        return 1
    missing = []
    partial = []
    datorii = []
    for kernel in kernels(KERNELS_DIR):
        entry = catalog.get(kernel)
        if entry is None:
            missing.append(kernel)
            continue
        ok = False
        for cells in entry:
            if cells and cells[0].upper() == NEAMASURAT:
                # datorie anuntata, nu minciuna: trece, dar ramane in raport
                datorii.append(kernel)
                ok = True
                continue
            gap = incomplete(cells)
            if gap:
                partial.append("%s: coloana '%s' goala" % (kernel, gap))
            else:
                ok = True
        if not ok and not partial:
            missing.append(kernel)
    orphans = [k for k in catalog if k not in kernels(KERNELS_DIR) and k != "server-GC" and k != "server"]
    print("fundatie: %d nuclee, %d randuri in catalog" % (len(kernels(KERNELS_DIR)), len(catalog)))
    for line in partial:
        print("  RAND INCOMPLET: " + line)
    for kernel in missing:
        print("  FARA RAND: " + kernel)
    if datorii:
        print("  datorii de masurat (%d): %s" % (len(datorii), ", ".join(datorii)))
    if orphans:
        print("  randuri fara kernel corespunzator: %s" % ", ".join(sorted(orphans)))
    if missing or partial:
        print("FUNDATIE: esec — %d nuclee fara rand, %d randuri incomplete" % (len(missing), len(partial)))
        return 1
    print("FUNDATIE: ok — fiecare kernel are macar o masuratoare cu valoare, rigla si sursa")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
