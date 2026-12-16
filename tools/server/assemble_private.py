#!/usr/bin/env python3
"""Audit or assemble a private, loopback-only hybrid-server candidate.

No downloads, user worlds, mod changes, EULA acceptance, or overwrite. Hashes
identify inputs; inclusion of a jar does not establish compatibility.
"""
import argparse
import hashlib
import json
import shutil
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MOD_MANIFEST = ROOT / 'bench/lineup/modpack/CUANTIC-FULL.json'
PLUGIN_MANIFEST = ROOT / 'bench/lineup/plugins.json'
TARGET_FORGE = '36.2.42'

# Explicitly client-side graphics/visibility files, left unchanged in the
# original client pack. This is a candidate list, not compatibility evidence.
CLIENT_ONLY = {
    'TextruesRubidiumOptions-1.0.8-mc1.16.5.jar',
    'rubidium-mc1.16.5-0.2.13.jar',
    'rubidium-extra-0.4.18+mc1.16.5-build.107.jar',
    'oculus-mc1.16.5-1.4.7.jar',
    'radon-0.8.0a.jar',
    'entityculling-forge-mc1.16.5-1.5.2.jar',
    'out_of_sight-1.16.4-1.0.1.jar',
}


def digest(path, algorithm='sha1'):
    h = hashlib.new(algorithm)
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            h.update(chunk)
    return h.hexdigest()


def safe_entry(name, sha1):
    if (not isinstance(name, str) or name in ('', '.', '..') or
        Path(name).name != name or '\\' in name or not name.endswith('.jar')):
        raise ValueError('unsafe manifest filename')
    if not isinstance(sha1, str) or len(sha1) != 40 or any(c not in '0123456789abcdef' for c in sha1):
        raise ValueError('missing or invalid SHA-1')


def inventory(mod_manifest, plugin_manifest, mod_sources, plugin_sources):
    mods = json.loads(mod_manifest.read_text(encoding='utf-8'))['files']
    plugins = json.loads(plugin_manifest.read_text(encoding='utf-8'))['jars']
    indexed = {'mod': {}, 'plugin': {}}
    for kind, dirs in (('mod', mod_sources), ('plugin', plugin_sources)):
        for directory in dirs:
            if not directory.is_dir() or directory.is_symlink():
                raise ValueError(f'{kind} source is not a regular directory: {directory}')
            for path in sorted(directory.iterdir()):
                if path.name.endswith('.jar') and not path.is_symlink() and path.is_file():
                    indexed[kind].setdefault(path.name, []).append(path)
    rows, names = [], set()
    for kind, entries in (('mod', mods), ('plugin', plugins)):
        for entry in entries:
            name = entry['file'] if kind == 'mod' else entry['name']
            expected = entry['sha1']
            safe_entry(name, expected)
            if (kind, name) in names:
                raise ValueError('duplicate manifest entry: ' + name)
            names.add((kind, name))
            excluded = kind == 'mod' and name in CLIENT_ONLY
            candidates = indexed[kind].get(name, [])
            matching = [path for path in candidates if digest(path) == expected and zipfile.is_zipfile(path)]
            status = 'client-only' if excluded else ('verified' if matching else ('hash-mismatch-or-invalid' if candidates else 'missing'))
            rows.append({'kind': kind, 'name': name, 'sha1': expected, 'status': status,
                         'path': matching[0] if matching and not excluded else None})
    return rows


def engine_version(engine):
    with zipfile.ZipFile(engine) as archive:
        raw = archive.read('META-INF/MANIFEST.MF').decode('utf-8', 'replace')
    # JAR manifest continuation lines begin with one space.
    merged = raw.replace('\r\n ', '').replace('\n ', '')
    for line in merged.splitlines():
        if line.startswith('ServerLaunchArgs:') and '--fml.forgeVersion ' in line:
            return line.split('--fml.forgeVersion ', 1)[1].split()[0]
    return 'unknown (verify server logs)'


def assemble(rows, engine, output, allow_incomplete=False, runtime_dir=None, luckperms_plugins_dir=None):
    missing = [r for r in rows if r['status'] not in ('verified', 'client-only')]
    if missing and not allow_incomplete:
        raise ValueError(f'{len(missing)} server inputs missing or mismatched; no directory created')
    if engine.is_symlink() or not engine.is_file() or not zipfile.is_zipfile(engine):
        raise ValueError('engine must be an existing regular jar')
    output = output.parent.resolve() / output.name
    if output.exists() or output.is_symlink():
        raise ValueError('output already exists; refusing to overwrite')
    for item in rows:
        if item['path'] is not None:
            source = item['path'].resolve()
            if output in source.parents or source.parent == output or source.parent in output.parents:
                raise ValueError('output overlaps an input source')
    if output in engine.resolve().parents:
        raise ValueError('output overlaps engine')
    version = engine_version(engine)
    runtime_dirs = []
    if runtime_dir is not None:
        if runtime_dir.is_symlink() or not runtime_dir.is_dir():
            raise ValueError('runtime must be an existing regular directory')
        runtime_dir = runtime_dir.resolve()
        if output == runtime_dir or output in runtime_dir.parents or runtime_dir in output.parents:
            raise ValueError('output overlaps runtime')
        supplied_engine = runtime_dir / engine.name
        if supplied_engine.is_symlink() or not supplied_engine.is_file() or digest(supplied_engine, 'sha256') != digest(engine, 'sha256'):
            raise ValueError('runtime engine does not match supplied engine')
        for name in ('libraries', 'foxlaunch-data'):
            source = runtime_dir / name
            if source.is_symlink() or not source.is_dir():
                raise ValueError('missing runtime directory: ' + name)
            for path in source.rglob('*'):
                if path.is_symlink() or not (path.is_file() or path.is_dir()):
                    raise ValueError('runtime contains symlink or special file')
            runtime_dirs.append((name, source))
    # Optional private dependency cache only: never copy LuckPerms config,
    # database, player data, or any other plugin directory. A matching plugin
    # establishes cache association, not dependency provenance or safety.
    luckperms_cache = []
    if luckperms_plugins_dir is not None:
        plugins_dir = luckperms_plugins_dir
        if plugins_dir.is_symlink() or not plugins_dir.is_dir():
            raise ValueError('LuckPerms plugin source must be a regular directory')
        plugins_dir = plugins_dir.resolve()
        if output == plugins_dir or output in plugins_dir.parents or plugins_dir in output.parents:
            raise ValueError('output overlaps LuckPerms plugin source')
        name = 'LuckPerms-Bukkit-5.5.71.jar'
        expected = [r for r in rows if r['kind'] == 'plugin' and r['name'] == name and r['status'] == 'verified' and r['path'] is not None]
        source_plugin = plugins_dir / name
        if (len(expected) != 1 or source_plugin.is_symlink() or not source_plugin.is_file() or
                digest(source_plugin, 'sha256') != digest(expected[0]['path'], 'sha256')):
            raise ValueError('LuckPerms cache source must have the verified matching plugin jar')
        data_dir = plugins_dir / 'LuckPerms'
        cache_dir = data_dir / 'libs'
        if data_dir.is_symlink() or cache_dir.is_symlink() or not data_dir.is_dir() or not cache_dir.is_dir():
            raise ValueError('LuckPerms libs must be a regular directory')
        entries = sorted(cache_dir.iterdir())
        if not entries or len(entries) > 100:
            raise ValueError('LuckPerms cache must contain between 1 and 100 JARs')
        for path in entries:
            if (path.is_symlink() or not path.is_file() or not path.name.endswith('.jar') or
                    path.stat().st_size > 64 * 1024 * 1024 or not zipfile.is_zipfile(path)):
                raise ValueError('LuckPerms cache contains invalid or unsafe entry')
            luckperms_cache.append((path, digest(path, 'sha256')))
    output.mkdir(mode=0o700)  # parent must already exist; never clear old data
    (output / 'mods').mkdir()
    (output / 'plugins').mkdir()
    shutil.copyfile(engine, output / 'server.jar')
    copied_engine_sha256 = digest(output / 'server.jar', 'sha256')
    if copied_engine_sha256 != digest(engine, 'sha256'):
        raise ValueError('engine changed during copy; inspect incomplete output')
    for name, source in runtime_dirs:
        # Logs are neither dependencies nor needed for a fresh isolated boot.
        shutil.copytree(source, output / name, ignore=shutil.ignore_patterns('*.log'))
        for path in (output / name).rglob('*'):
            if path.is_file() and digest(path, 'sha256') != digest(source / path.relative_to(output / name), 'sha256'):
                raise ValueError('runtime changed during copy; inspect incomplete output')
    records = []
    for row in rows:
        records.append({k: row[k] for k in ('kind', 'name', 'sha1', 'status')})
        if row['path'] is None:
            continue
        target = output / ('mods' if row['kind'] == 'mod' else 'plugins') / row['name']
        shutil.copyfile(row['path'], target)
        if digest(target) != row['sha1']:
            raise ValueError('input changed during copy; inspect incomplete output: ' + row['name'])
    cache_records = []
    if luckperms_cache:
        cache_output = output / 'plugins' / 'LuckPerms' / 'libs'
        cache_output.mkdir(parents=True)
        for source, expected_sha256 in luckperms_cache:
            target = cache_output / source.name
            shutil.copyfile(source, target)
            if digest(target, 'sha256') != expected_sha256:
                raise ValueError('LuckPerms dependency changed during copy; inspect incomplete output')
            cache_records.append({'name': source.name, 'sha256': expected_sha256})
    (output / 'eula.txt').write_text('eula=false\n', encoding='utf-8')
    (output / 'server.properties').write_text(
        'server-ip=127.0.0.1\nserver-port=25565\nonline-mode=false\nwhite-list=true\n'
        'enable-rcon=false\nenable-query=false\nlevel-name=world\n', encoding='utf-8')
    (output / 'candidate.json').write_text(json.dumps({
        'complete_inputs': not missing, 'compatibility_verified': False,
        'client_target': 'Minecraft 1.16.5 / Forge 36.2.42',
        'engine_reported_forge': version, 'engine_target_matches': version == TARGET_FORGE,
        'engine_sha256': copied_engine_sha256,
        'runtime_copied': bool(runtime_dirs),
        'luckperms_cache': cache_records,
        'note': 'Private scratch candidate; no real world, no EULA acceptance, no compatibility claim.',
        'files': records,
    }, indent=2) + '\n', encoding='utf-8')
    # A network namespace confines plugin/mod sockets too, not just Minecraft's
    # TCP bind. It deliberately has no Internet access and is diagnostic only.
    guard = ''
    if missing:
        guard += 'echo "Incomplete candidate: provide missing inputs first." >&2; exit 1\n'
    if version != TARGET_FORGE:
        guard += 'echo "Forge engine version mismatch: target 36.2.42 required." >&2; exit 1\n'
    (output / 'start.sh').write_text(
        '#!/bin/sh\nset -eu\ncd "$(dirname "$0")"\n' + guard +
        '# Some hybrid engines rewrite eula.txt themselves. Never launch until the\n'
        '# operator has explicitly accepted the Minecraft EULA in this file.\n'
        'if ! grep -qx "eula=true" eula.txt; then\n'
        '  echo "Read the Minecraft EULA and set eula=true yourself before starting." >&2\n'
        '  exit 1\n'
        'fi\n'
        '# Detect changes to the assembled engine before invoking Java.\n'
        f'if ! printf "%s  %s\\n" "{copied_engine_sha256}" server.jar | sha256sum -c --status; then\n'
        '  echo "Engine SHA-256 changed; refusing to start." >&2\n'
        '  exit 1\n'
        'fi\n'
        'echo "Isolated network namespace; no public access."\n'
        'exec unshare --user --map-root-user --net sh -c '
        "'ip link set lo up; exec \"$@\"' sh "
        '"${JAVA:-java}" -Xms1G -Xmx2G -XX:ActiveProcessorCount=2 -jar server.jar nogui\n', encoding='utf-8')
    (output / 'start.sh').chmod(0o700)
    return version, len(missing)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=['audit', 'assemble'])
    parser.add_argument('--mod-source', type=Path, action='append', default=[])
    parser.add_argument('--plugin-source', type=Path, action='append', default=[])
    parser.add_argument('--engine', type=Path)
    parser.add_argument('--output', type=Path)
    parser.add_argument('--runtime-dir', type=Path, help='optional isolated engine directory with matching engine and libraries; never use live data')
    parser.add_argument('--luckperms-plugins-dir', type=Path, help='optional private plugin directory with matching LuckPerms JAR and dependency cache; copies libs only')
    parser.add_argument('--allow-incomplete-diagnostic', action='store_true', help='create labeled incomplete scratch candidate, not a release')
    args = parser.parse_args()
    if not args.mod_source or not args.plugin_source:
        parser.error('at least one --mod-source and --plugin-source are required')
    rows = inventory(MOD_MANIFEST, PLUGIN_MANIFEST, args.mod_source, args.plugin_source)
    for row in rows:
        print(f"{row['kind']:6} {row['status']:24} {row['name']}")
    missing = [r for r in rows if r['status'] not in ('verified', 'client-only')]
    print(f'Input status: {len(missing)} missing/mismatched; client-only exclusions stay in client pack.')
    if args.mode == 'audit':
        return 1 if missing else 0
    if not args.engine or not args.output:
        parser.error('assemble requires --engine and a new --output')
    version, count = assemble(rows, args.engine, args.output, args.allow_incomplete_diagnostic, args.runtime_dir, args.luckperms_plugins_dir)
    print(f'Private candidate created. Engine reports Forge {version}; client target is Forge 36.2.42.')
    print(f'Incomplete inputs: {count}. No EULA accepted; no startup or compatibility verified.')
    return 1 if count or version != TARGET_FORGE else 0


if __name__ == '__main__':
    try:
        sys.exit(main())
    except (OSError, ValueError, KeyError, zipfile.BadZipFile) as error:
        print('ERROR:', error, file=sys.stderr)
        sys.exit(2)
