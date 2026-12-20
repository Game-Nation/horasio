# Bisect control for the core login failure. Rewrites a jar in place.
#   meta_only:     keep only META-INF/mods.toml
#   classes_only:  keep every .class file and META-INF/mods.toml, drop other resources
import shutil
import sys
import zipfile

src = sys.argv[1]
mode = sys.argv[2] if len(sys.argv) > 2 else 'meta_only'
tmp = src + '.tmp'
with zipfile.ZipFile(src) as zi, zipfile.ZipFile(tmp, 'w', zipfile.ZIP_DEFLATED) as zo:
    kept = []
    for info in zi.infolist():
        name = info.filename
        if name == 'META-INF/mods.toml':
            keep = True
        elif mode == 'classes_only':
            keep = name.endswith('.class')
        else:
            keep = False
        if keep:
            zo.writestr(name, zi.read(name))
            kept.append(name)
shutil.move(tmp, src)
print('JAR MODE %s: kept %d entries (first 8: %s)' % (mode, len(kept), kept[:8]))
