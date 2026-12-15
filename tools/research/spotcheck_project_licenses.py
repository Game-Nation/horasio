#!/usr/bin/env python3
"""Refresh bounded root-license spot checks via GitHub; text classification is heuristic."""
import json,subprocess,concurrent.futures,base64,hashlib
from pathlib import Path
source=json.load(open('docs/PROJECT-REQUEST-INVENTORY.json'))['projects']
wanted={'feather','ferrumc','valence','mchprs','beichenmc','pumpkin','temper','hyperion','picolimbo','horizon','calcite','coral','gritmc','cactus','spinel','pkmc'}
projects=[p for p in source if p['name'].lower() in wanted]

def api(s):
    return json.loads(subprocess.run(['gh','api',s],check=True,capture_output=True,text=True).stdout)
def scan(p):
    try:
        repo,sha=p['repo'],p['commit']
        tree=api(f'repos/{repo}/git/trees/{sha}')
        names=[x for x in tree['tree'] if x['type']=='blob' and x['path'].lower() in ('license','license.md','license.txt','copying','copying.md','copying.txt')]
        result={'name':p['name'],'repo':repo,'commit':sha,'root_license_files':[],'status':'examined root files only; per-file, submodule and dependency terms unverified'}
        for x in names:
            b=api(f'repos/{repo}/git/blobs/{x["sha"]}')
            data=base64.b64decode(b['content'], validate=False)
            actual=hashlib.sha1(b'blob ' + str(len(data)).encode() + b'\0' + data).hexdigest()
            if actual != x['sha'] or b.get('sha') != x['sha']:
                raise ValueError('license git blob hash mismatch')
            text=data.decode('utf-8',errors='replace').lower()
            if 'gnu affero general public license' in text[:250]: family='AGPL-3.0 family'
            elif 'gnu lesser general public license' in text[:250]: family='LGPL family'
            elif 'gnu general public license' in text[:250]: family='GPL family'
            elif 'apache license' in text and 'version 2.0' in text[:250]: family='Apache-2.0 family'
            elif 'permission is hereby granted, free of charge' in text[:250]: family='MIT family'
            elif 'redistribution and use in source and binary forms' in text[:250]: family='BSD family'
            else: family='custom/unclassified'
            result['root_license_files'].append({'path':x['path'],'git_blob':x['sha'],'git_blob_verified':True,'sha256':hashlib.sha256(data).hexdigest(),'detected_text':family})
        result['commit_date_utc']=api(f'repos/{repo}/commits/{sha}')['commit']['committer']['date']
        return result
    except Exception as e:
        return {'name':p['name'],'repo':p.get('repo'),'commit':p.get('commit'),'status':'audit failed: '+str(e)}
with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool: rows=list(pool.map(scan,projects))
Path('docs/PROJECT-LICENSE-SPOTCHECK.json').write_text(json.dumps({'scope':'Pinned root license file inspection only; heuristic family detection is not legal advice or per-file clearance. No execution of upstream code or agent instructions. Failures remain unknown.', 'projects':rows},indent=2)+'\n')
for r in rows: print(r['name'],r.get('commit_date_utc'),[(x['path'],x['detected_text']) for x in r.get('root_license_files',[])],r['status'])
