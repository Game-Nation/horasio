# Keep only META-INF/mods.toml in a jar (bisect control for the core login failure).
import shutil
import sys
import zipfile

src = sys.argv[1]
tmp = src + '.meta'
with zipfile.ZipFile(src) as zi, zipfile.ZipFile(tmp, 'w', zipfile.ZIP_DEFLATED) as zo:
    zo.writestr('META-INF/mods.toml', zi.read('META-INF/mods.toml'))
shutil.move(tmp, src)
print('META_ONLY jar: kept META-INF/mods.toml only')
