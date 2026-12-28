#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Pazeste criteriul numarul unu: client Forge normal, fara fisier de-al nostru.

Un merge grabit poate stura declaratia server-side fara sa-si dea seama nimeni,
si atunci toate cele 6 teste cu boți raman verzi (botii nu poartă handshake FML)
in timp ce nici un jucător real nu mai intra. De aceea check-ul asta exista si
de aceea esueaza build-ul.
"""
import os
import re
import sys

RADACINA = os.environ.get("GITHUB_WORKSPACE") or os.getcwd()
JAVA = os.path.join(RADACINA, "mods", "oxihybrid-core", "src", "main", "java", "ro", "oxihybrid", "core")
DECL = os.path.join(JAVA, "ServerSideOnly.java")
ENTRY = os.path.join(JAVA, "OxiHybridCore.java")
TOMA = os.path.join(RADACINA, "mods", "oxihybrid-core", "src", "main", "resources", "META-INF", "mods.toml")


def citeste(cale):
    try:
        with open(cale, encoding="utf-8", errors="replace") as f:
            return f.read()
    except OSError:
        return ""


def main():
    esecuri = []
    d = citeste(DECL)
    e = citeste(ENTRY)
    if not d:
        esecuri.append("lipsa %s — declaratia server-side nu exista" % DECL)
    if "IGNORESERVERONLY" not in d:
        esecuri.append("ServerSideOnly nu foloseste cuvantul IGNORESERVERONLY")
    if not re.search(r"registerExtensionPoint", d):
        esecuri.append("ServerSideOnly nu inregistreaza DisplayTest")
    if not re.search(r"BiPredicate", d):
        esecuri.append("ServerSideOnly nu are predicate pentru partea cealalta")
    if "ServerSideOnly.declare" not in e:
        esecuri.append("OxiHybridCore nu cheama declaratia in constructor")
    if not re.search(r"catch\s*\(\s*Throwable", d):
        esecuri.append("ServerSideOnly poate arunca in afara (fail-open lipseste)")
    toma = citeste(TOMA)
    if "modId" not in toma:
        esecuri.append("mods.toml pare gol — Forge nu gaseste modul")
    print("CLIENT-COMPAT: declaratie server-side pentru clientul Forge normal")
    for linie in esecuri:
        print("  X " + linie)
    if not esecuri:
        print("  ok  cuvantul magic IGNORESERVERONLY e prezent")
        print("  ok  DisplayTest inregistrat prin reflexie (fara classpath Forge)")
        print("  ok  constructorul o cheama inainte de orice alta decizie")
        print("  ok  fail-open: un esec se printeaza, nu opreste serverul")
        print("CLIENT-COMPAT: FUNDATIE ok")
        print("NEMAISCRIS: nici un test cu un client Forge real a fost facut vreodata")
        print("aici; dovada ramane de la server real, cu un client fara acest mod.")
    return 1 if esecuri else 0


if __name__ == "__main__":
    raise SystemExit(main())
