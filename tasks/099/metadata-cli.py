"""Final actual-binary KB compatibility and rule export checks; no input execution."""
from pathlib import Path
import hashlib,json,subprocess,sys
R=Path(__file__).resolve().parents[2];E=R/'tasks/099/evidence/20261207-middleware-01'
sys.path.insert(0,str(R/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
B=R/'target/task099-binaries/final8-default';OLD=R/'target/task098-binaries/final-default';K=R/'knowledge';PREV=R/'target/task098-final-final5/knowledge'
source=evidence_identity.source_identity(R);rows=[]
for name,binary,args,success in [
 ('kb-info',B,['kb','info'],True),
 ('kb-validate',B,['kb','validate',str(K),'--publishable'],True),
 ('kb-diff',B,['kb','diff',str(PREV),str(K)],True),
 ('rules-export',B,['kb','export-rules','--kb-dir',str(K),'--out-dir',str(E/'rules-export-final8')],True),
 ('old-engine-reject',OLD,['kb','validate',str(K),'--publishable'],False),
]:
 before=sha(binary);argv=[str(binary),*args];r=subprocess.run(argv,cwd=R,capture_output=True,text=True,timeout=90)
 log=E/(name+'-final8.log')
 with log.open('x') as f:f.write(r.stdout+'\nSTDERR:\n'+r.stderr)
 rows.append(dict(name=name,command=argv,exit=r.returncode,expectedSuccess=success,binaryBefore=before,binaryAfter=sha(binary),log=log.name,logSha256=sha(log)))
 assert (r.returncode==0)==success and sha(binary)==before,name
 if name=='kb-info':
  d=json.loads(r.stdout);assert d['records']['verified']==3740 and d['publication_admission']=='verified'
 if name=='old-engine-reject':assert 'unsupported' in r.stderr.lower(),r.stderr
expected={p.name:sha(p) for p in (R/'rules/default').glob('*.yml')}
actual={p.name:sha(p) for p in (E/'rules-export-final8/default').glob('*.yml')}
assert actual==expected,'Default rule projection changed'
assert evidence_identity.same_source(source,evidence_identity.source_identity(R))
with (E/'metadata-cli-final8.json').open('x') as f:json.dump(dict(status='PASS',source=source,commands=rows,rules=actual,schemaHashes={str(p.relative_to(R)):sha(p) for p in (R/'schemas').glob('*.json')}),f,indent=2);f.write('\n')
print('PASS actual KB validation/diff/default-rule export/old-engine rejection')
