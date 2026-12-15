"""Final actual-binary KB compatibility and rule export checks; no input execution."""
from pathlib import Path
import hashlib,json,subprocess,sys
R=Path(__file__).resolve().parents[2];E=R/'tasks/100/evidence/20261208-public-guidance-01/final-build'
sys.path.insert(0,str(R/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
B=R/'target/task100-binaries/public6-build-default';OLD=R/'target/task098-binaries/final-default';K=R/'knowledge';PREV=R/'target/task098-final-final5/knowledge'
(E/'smoke-input/positive').mkdir(parents=True,exist_ok=False)
(E/'smoke-input/negative').mkdir(parents=True,exist_ok=False)
(E/'smoke-input/positive/app.rs').write_text('const ALGORITHM: &str = "RS256";\n')
(E/'smoke-input/negative/app.rs').write_text('fn main() { let safe_number = 3; }\n')
source=evidence_identity.source_identity(R);rows=[]
for name,binary,args,success in [
 ('help',B,['--help'],True),
 ('version',B,['--version'],True),
 ('rules-list',B,['rules','list','--rules-dir',str(R/'rules')],True),
 ('invalid-language',B,['scan',str(E/'smoke-input/positive'),'--rules-dir',str(R/'rules'),'--lang','xx','--out-dir',str(E/'invalid-lang')],False),
 ('invalid-size',B,['scan',str(E/'smoke-input/positive'),'--rules-dir',str(R/'rules'),'--max-file-size-mib','0','--out-dir',str(E/'invalid-size')],False),
 ('positive-all-cdx',B,['scan',str(E/'smoke-input/positive'),'--rules-dir',str(R/'rules'),'--format','all','--inventory-json','--cyclonedx-17','--out-dir',str(E/'cli/smoke-positive')],True),
 ('negative-all',B,['scan',str(E/'smoke-input/negative'),'--rules-dir',str(R/'rules'),'--format','all','--inventory-json','--out-dir',str(E/'cli/smoke-negative')],True),
 ('kb-info',B,['kb','info'],True),
 ('kb-validate',B,['kb','validate',str(K),'--publishable'],True),
 ('kb-diff',B,['kb','diff',str(PREV),str(K)],True),
 ('rules-export',B,['kb','export-rules','--kb-dir',str(K),'--out-dir',str(E/'rules-export-public6')],True),
 ('old-engine-reject',OLD,['kb','validate',str(K),'--publishable'],False),
]:
 before=sha(binary);argv=[str(binary),*args];r=subprocess.run(argv,cwd=R,capture_output=True,text=True,timeout=90)
 log=E/(name+'-public6.log')
 with log.open('x') as f:f.write(r.stdout+'\nSTDERR:\n'+r.stderr)
 rows.append(dict(name=name,command=argv,exit=r.returncode,expectedSuccess=success,binaryBefore=before,binaryAfter=sha(binary),log=log.name,logSha256=sha(log)))
 assert (r.returncode==0)==success and sha(binary)==before,name
 if name=='kb-info':
  d=json.loads(r.stdout);assert d['records']['verified']==3740 and d['publication_admission']=='verified'
 if name=='old-engine-reject':assert 'unsupported' in r.stderr.lower(),r.stderr
 if name=='invalid-size':assert 'max-file-size-mib' in r.stderr and 'unexpected argument' not in r.stderr
 if name=='invalid-language':assert 'invalid value' in r.stderr and 'xx' in r.stderr

positive=json.loads((E/'cli/smoke-positive/report.json').read_text())
negative=json.loads((E/'cli/smoke-negative/report.json').read_text())
assert any(f['rule_id']=='JWT_RS256' for f in positive['findings'])
assert negative['findings']==[]
for name in ['cbom.cdx-1.7.json','dependency-sbom.cdx-1.7.json']:
 cdx=json.loads((E/'cli/smoke-positive'/name).read_text());assert cdx['bomFormat']=='CycloneDX' and cdx['specVersion']=='1.7'
expected={p.name:sha(p) for p in (R/'rules/default').glob('*.yml')}
actual={p.name:sha(p) for p in (E/'rules-export-public6/default').glob('*.yml')}
assert actual==expected,'Default rule projection changed'
assert evidence_identity.same_source(source,evidence_identity.source_identity(R))
with (E/'metadata-cli-public6.json').open('x') as f:json.dump(dict(status='PASS',source=source,commands=rows,rules=actual,schemaHashes={str(p.relative_to(R)):sha(p) for p in (R/'schemas').glob('*.json')}),f,indent=2);f.write('\n')
print('PASS actual KB validation/diff/default-rule export/old-engine rejection')
