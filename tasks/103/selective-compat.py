#!/usr/bin/env python3
"""Fixed-root comparison: retain every raw difference before judging volatility."""
from pathlib import Path
import datetime,hashlib,json,subprocess,sys
ROOT=Path(__file__).resolve().parents[2]
BASE=ROOT/'target/verification/remediation-5uy8k5pq'
OUT=ROOT/'tasks/103/evidence/selective-compat-01'
OUT.mkdir(exist_ok=True)
binary=ROOT/'target/task095-clarity-builds/default/debug/pqc-scan'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
identity=sha(binary)
manifest=json.loads((BASE/'manifest.json').read_text())
for name,digest in manifest['inputs'].items():
 assert sha(BASE/'inputs'/name)==digest, 'Frozen input changed: '+name
commands=[]
for locale in ('en','ja','comments'):
 row=next(c for c in manifest['commands'] if c['name']=='scan-'+locale)
 argv=row['argv'][:]
 argv[0]=str(binary)
 argv[argv.index('--out-dir')+1]=str(OUT/'reports'/locale)
 assert sha(binary)==identity
 with (OUT/(locale+'.log')).open('xb') as log:
  result=subprocess.run(argv,cwd=ROOT,stdout=log,stderr=subprocess.STDOUT)
 commands.append(dict(argv=argv,exit_code=result.returncode,binary_unchanged=sha(binary)==identity))
 if result.returncode:raise SystemExit(result.returncode)

def differences(a,b,path=''):
 if type(a)!=type(b):return [dict(path=path,before=a,after=b)]
 if isinstance(a,dict):
  if a.keys()!=b.keys():return [dict(path=path,keys_before=list(a),keys_after=list(b))]
  return [d for k in a for d in differences(a[k],b[k],path+'/'+k)]
 if isinstance(a,list):
  if len(a)!=len(b):return [dict(path=path,length_before=len(a),length_after=len(b))]
  return [d for i,(x,y) in enumerate(zip(a,b)) for d in differences(x,y,path+'/'+str(i))]
 return [] if a==b else [dict(path=path,before=a,after=b)]

rows=[]
for locale in ('en','ja','comments'):
 for old in sorted((ROOT/'tasks/103/evidence/followup-compat-v6/reports'/locale).iterdir()):
  if old.suffix=='.html':continue
  new=OUT/'reports'/locale/old.name
  row=dict(locale=locale,file=old.name,before_sha256=sha(old),after_sha256=sha(new),equal=old.read_bytes()==new.read_bytes())
  if old.suffix in ('.json','.sarif'):
   row['differences']=differences(json.loads(old.read_text()),json.loads(new.read_text()))
  elif old.name=='report.md':
   import difflib
   row['diff']=list(difflib.unified_diff(old.read_text().splitlines(),new.read_text().splitlines(),n=0))
  rows.append(row)
(OUT/'raw-comparison.json').write_text(json.dumps(dict(binary_sha256=identity,baseline=str(BASE),inputs_verified=len(manifest['inputs']),input_manifest_sha256=sha(BASE/'manifest.json'),comparison_baseline=str(ROOT/'tasks/103/evidence/followup-compat-v6/reports'),commands=commands,artifacts=rows),indent=2)+'\n')
print('Raw comparison retained. Differences are unjudged until separately assessed.')
for row in rows:
 print(row['locale'],row['file'],'equal' if row['equal'] else 'DIFFERENT', [d['path'] for d in row.get('differences',[])][:20])
