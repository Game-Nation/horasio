#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Cat din containerul jarului e chist cod Rust, numarat din arhiva ZIP.

Foloseste campurile separate ale lui ZipInfo (compress_size / file_size), nu un
awk pe tabelul `unzip -v`: acolo coloana Size se muta in functie de metoda si de
statut, si exact asa a raportat 0 B pentru 23 de .so pe fin-uniune-5.
"""
import sys
import zipfile

jar = sys.argv[1] if len(sys.argv) > 1 else "/tmp/oxihybrid-core-0.1.0.jar"
z = zipfile.ZipFile(jar)
so = [i for i in z.infolist() if i.filename.endswith(".so")]
ocupat = sum(i.compress_size for i in so)
desfas = sum(i.file_size for i in so)
total = 0
for i in z.infolist():
    total += i.compress_size
print("RUSTC=%d" % ocupat)
print("RUSTU=%d" % desfas)
print("NOSO=%d" % len(so))
print("TOTC=%d" % total)
