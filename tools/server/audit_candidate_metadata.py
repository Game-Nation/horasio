#!/usr/bin/env python3
"""Offline, read-only metadata audit of an isolated candidate's mods/plugins.

Python 3.11+ and PyYAML 6 are required. This is NOT a game launch, version-range
resolver, loader simulation, provenance check, or proof of compatibility. Reports
can contain private pack names: keep detailed output local and never upload it.
"""
import argparse
import json
from pathlib import Path
import sys
import tomllib
import zipfile

try:
    import yaml
except ImportError:
    yaml = None

MAX_FILES = 1024
MAX_ENTRIES = 100000
MAX_METADATA = 256 * 1024
BUILTINS = {'minecraft', 'forge'}
TARGET_FORGE = '36.2.42'


def read_descriptor(jar, name):
    with zipfile.ZipFile(jar) as archive:
        entries = archive.infolist()
        if len(entries) > MAX_ENTRIES:
            raise ValueError('too many archive entries')
        matches = [item for item in entries if item.filename == name]
        if len(matches) != 1:
            raise ValueError('descriptor missing or duplicated: ' + name)
        item = matches[0]
        if item.is_dir() or item.file_size > MAX_METADATA:
            raise ValueError('descriptor is not a bounded regular entry')
        with archive.open(item) as stream:
            content = stream.read(MAX_METADATA + 1)
        if len(content) > MAX_METADATA:
            raise ValueError('descriptor exceeds size limit')
        return content.decode('utf-8-sig', 'strict')


def string(value, field):
    if not isinstance(value, str) or not value.strip() or len(value) > 256:
        raise ValueError('invalid ' + field)
    return value


def strings(value, field):
    if value is None:
        return []
    if not isinstance(value, list) or len(value) > 4096:
        raise ValueError('invalid ' + field)
    return [string(item, field) for item in value]


def read_mod(path):
    data = tomllib.loads(read_descriptor(path, 'META-INF/mods.toml'))
    entries = data.get('mods')
    if not isinstance(entries, list) or not entries or len(entries) > 1024:
        raise ValueError('invalid mods list')
    ids = [string(entry.get('modId'), 'modId') if isinstance(entry, dict) else string(None, 'modId') for entry in entries]
    dependencies = data.get('dependencies', {})
    if not isinstance(dependencies, dict):
        raise ValueError('invalid dependency table')
    requirements = []
    for owner, entries in dependencies.items():
        string(owner, 'dependency owner')
        if owner not in ids or not isinstance(entries, list) or len(entries) > 4096:
            raise ValueError('invalid dependency owner/list')
        for entry in entries:
            if not isinstance(entry, dict): raise ValueError('invalid dependency entry')
            target = string(entry.get('modId'), 'dependency modId')
            mandatory = entry.get('mandatory')
            if not isinstance(mandatory, bool): raise ValueError('missing/invalid mandatory flag')
            side = entry.get('side', 'BOTH')
            if side not in ('CLIENT', 'SERVER', 'BOTH'): raise ValueError('invalid dependency side')
            version = entry.get('versionRange')
            if version is not None: string(version, 'versionRange')
            if mandatory and side in ('SERVER', 'BOTH'):
                requirements.append({'owner': owner, 'target': target, 'version_range': version, 'side': side})
    return {'file': path.name, 'ids': ids, 'requirements': requirements}


def read_plugin(path):
    if yaml is None: raise RuntimeError('PyYAML 6 is required for plugin metadata')
    value = yaml.safe_load(read_descriptor(path, 'plugin.yml'))
    if not isinstance(value, dict): raise ValueError('invalid plugin descriptor')
    return {'file': path.name, 'name': string(value.get('name'), 'plugin name'),
            'depend': strings(value.get('depend'), 'plugin depend'),
            'softdepend': strings(value.get('softdepend'), 'plugin softdepend'),
            'provides': strings(value.get('provides'), 'plugin provides')}


def files(directory):
    if directory.is_symlink() or not directory.is_dir(): raise ValueError('missing/unsafe input directory')
    entries = sorted(directory.iterdir())
    if len(entries) > MAX_FILES: raise ValueError('too many input directory entries')
    result = []
    for path in entries:
        if not path.name.lower().endswith('.jar'): continue
        if path.is_symlink() or not path.is_file(): raise ValueError('unsafe JAR path')
        result.append(path)
    return result


def audit(candidate):
    if candidate.is_symlink() or not candidate.is_dir(): raise ValueError('candidate must be a regular directory')
    manifest_path = candidate / 'candidate.json'
    if manifest_path.is_symlink() or not manifest_path.is_file() or manifest_path.stat().st_size > 1024 * 1024:
        raise ValueError('candidate manifest missing, unsafe, or too large')
    manifest = json.loads(manifest_path.read_text(encoding='utf-8'))
    if (not isinstance(manifest, dict) or type(manifest.get('complete_inputs')) is not bool or
            type(manifest.get('runtime_copied')) is not bool or not isinstance(manifest.get('engine_reported_forge'), str)):
        raise ValueError('invalid candidate manifest')
    mods, plugins, errors = [], [], []
    for kind, paths, reader, output in (
        ('mod', files(candidate / 'mods'), read_mod, mods),
        ('plugin', files(candidate / 'plugins'), read_plugin, plugins),
    ):
        if not paths:
            errors.append({'kind': kind, 'file': None, 'error': 'no JARs found'})
        for path in paths:
            try:
                output.append(reader(path))
            except (OSError, ValueError, UnicodeError, zipfile.BadZipFile, RuntimeError, RecursionError) as exc:
                errors.append({'kind': kind, 'file': path.name, 'error': str(exc)[:250]})
            except Exception as exc:
                if yaml is not None and isinstance(exc, yaml.YAMLError):
                    errors.append({'kind': kind, 'file': path.name, 'error': 'invalid plugin YAML'})
                else:
                    raise
    def duplicate(values):
        seen, duplicates = set(), set()
        for value in values:
            if value in seen: duplicates.add(value)
            seen.add(value)
        return sorted(duplicates)
    mod_ids = [ident for mod in mods for ident in mod['ids']]
    plugin_names = [plugin['name'] for plugin in plugins]
    absent_mods = [r for mod in mods for r in mod['requirements'] if r['target'] not in set(mod_ids) | BUILTINS]
    absent_plugins = [{'owner': p['name'], 'target': dep} for p in plugins for dep in p['depend'] if dep not in set(plugin_names)]
    return {'candidate_declared_complete': manifest['complete_inputs'],
            'candidate_declared_runtime_copied': manifest['runtime_copied'],
            'candidate_reported_forge': manifest['engine_reported_forge'],
            'target_forge': TARGET_FORGE,
            'mods': mods, 'plugins': plugins, 'metadata_errors': errors,
            'duplicate_mod_ids': duplicate(mod_ids), 'duplicate_plugin_names': duplicate(plugin_names),
            'unresolved_mandatory_mod_declarations': absent_mods,
            'unresolved_hard_plugin_declarations': absent_plugins,
            'limits': ['Version ranges, aliases/provides, nested JARs and loader-injected mods are not resolved.',
                       'Candidate inputs, Forge version, bytecode, runtime behavior, EULA and client compatibility are not verified.']}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('candidate', type=Path, help='private scratch candidate containing mods/ and plugins/')
    parser.add_argument('--details', action='store_true', help='print private names and dependencies; never publish the output')
    args = parser.parse_args()
    if yaml is None: raise RuntimeError('PyYAML 6 is required; see tools/server/requirements-audit.txt')
    report = audit(args.candidate)
    if args.details:
        print(json.dumps(report, indent=2, ensure_ascii=False))
    else:
        print('Candidate declares complete inputs: %s; runtime copied: %s; Forge reported: %s (target %s)' %
              (report['candidate_declared_complete'], report['candidate_declared_runtime_copied'], report['candidate_reported_forge'], report['target_forge']))
        print('Parsed descriptors: %d mods, %d plugins; metadata errors: %d' % (len(report['mods']), len(report['plugins']), len(report['metadata_errors'])))
        print('Duplicate mod/plugin IDs: %d/%d; unresolved mandatory mod/plugin declarations: %d/%d' %
              (len(report['duplicate_mod_ids']), len(report['duplicate_plugin_names']),
               len(report['unresolved_mandatory_mod_declarations']), len(report['unresolved_hard_plugin_declarations'])))
        print('Static metadata only: this does not prove dependencies, versions, boot, compatibility, or safety.')
    if report['metadata_errors']: return 2
    if (not report['candidate_declared_complete'] or not report['candidate_declared_runtime_copied'] or
            report['candidate_reported_forge'] != TARGET_FORGE or
            any(report[key] for key in ('duplicate_mod_ids', 'duplicate_plugin_names', 'unresolved_mandatory_mod_declarations', 'unresolved_hard_plugin_declarations'))): return 1
    return 0


if __name__ == '__main__':
    try: sys.exit(main())
    except (OSError, ValueError, RuntimeError) as error:
        print('Audit failed:', error, file=sys.stderr)
        sys.exit(2)
