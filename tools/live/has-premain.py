"""Verifica daca un jar poate fi -javaagent: adica daca manifestul lui
declară Premain-Class. Fara asta, JVM-ul refuza sa porneasca:

    Failed to find Premain-Class manifest attribute ...
    Error occurred during initialization of VM / agent library failed to init

Iesire 0 = e agent, 1 = nu e agent sau jar-ul e corupt/secret.
Folosit de .github/workflows/live.yml inainte sa puna jarul pe -javaagent.
"""
import re
import sys
import zipfile

MANIFEST = "META-INF/MANIFEST.MF"
PREMAIN = re.compile(r"^Premain-Class:\s*([\w.$]+)", re.M)


def premain(path):
    with zipfile.ZipFile(path) as z:
        text = z.read(MANIFEST).decode("utf-8", "replace")
    match = PREMAIN.search(text)
    return match.group(1) if match else None


def main(argv):
    if len(argv) < 2:
        print("folosire: has-premain.py CARAREA.jar", file=sys.stderr)
        return 2
    try:
        cls = premain(argv[1])
    except (OSError, zipfile.BadZipFile, KeyError) as err:
        print("%s: nu pot citi manifestul (%s)" % (argv[1], err), file=sys.stderr)
        return 1
    if cls is None:
        return 1
    print(cls)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
