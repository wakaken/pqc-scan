"""Freeze source-bound checks and explicit unchanged-evidence reuse without cycles."""
from pathlib import Path
import ast,datetime,hashlib,json,re,shutil,subprocess,sys
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/097/evidence/20261207-signatures-01'
sys.path.insert(0,str(ROOT/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
def write(name,value):
 with (OUT/name).open('x') as f:json.dump(value,f,indent=2,ensure_ascii=False);f.write('\n')
source=evidence_identity.source_identity(ROOT);cap=load(OUT/'capture-v3.json');assert source==cap['source']
assert all(sha(ROOT/p)==h and sha(Path(cap['destination'])/p)==h for p,h in cap['bindings'].items())
checks=['all-compile-tests-v3','all-workspace-v3','all-clippy-v3','all-build-v3','default-workspace-v2','default-affected-v3','default-core-stable-v3','default-knowledge-stable-v3','default-clippy-v3','default-build-v3','fmt-v3']
for name in checks:
 d=load(OUT/(name+'.json'));assert d['exit']==0 and d['contentUnchanged'];assert sha(OUT/(name+'.log'))==d['logSha256']
for name in ['python-positive-v3','dotnet-positive-v3','python-unsupported-v3','dotnet-unsupported-v2','python-provider-unavailable-v2','python-unittest-final-v1']:
 d=load(OUT/(name+'.json'));assert d['passed'];assert sha(OUT/(name+'.stdout'))==d['stdoutSha256'] and sha(OUT/(name+'.stderr'))==d['stderrSha256']
feature=load(OUT/'feature-cli-v3.json');assert feature['complete'] and feature['source']==source and len(feature['commands'])==14
for row in feature['commands']:assert row['exit']==0 and row['binaryBefore']==row['binaryAfter']
assert load(OUT/'cli-acceptance.json')['status']=='PASS';assert load(OUT/'browser-acceptance.json')['status']=='PASS'
assert load(OUT/'old-engine-new-kb.json')['passed'];diff=load(OUT/'kb-diff-final-v3.stdout');assert len(diff['changes'])==28 and all(r['change']=='added' for r in diff['changes'])
base=load(OUT/'baseline.json')['files'];current={str(p.relative_to(ROOT)):sha(p) for scope in evidence_identity.PRODUCT for p in ([ROOT/scope] if (ROOT/scope).is_file() else (ROOT/scope).rglob('*')) if p.is_file()}
assert not set(base)-set(current)
write('final-preservation.json',{'source':source,'baselineSha256':sha(OUT/'baseline.json'),'changedOrAdded':sorted(k for k,v in current.items() if base.get(k)!=v),'removed':[],'unchangedProductFiles':sum(current.get(k)==v for k,v in base.items())})
# Existing root task layout failure and unchanged JS checks are reused only in their exact scope.
old=ROOT/'tasks/096/evidence/20261207-tls-01';oldcap=load(old/'capture-v4.json');selected=Path(oldcap['destination'])
unchanged={p:h for p,h in oldcap['bindings'].items() if p.startswith(('shell/','tests/report-ui/','crates/pqc_scan_report/src/'))}
assert all(sha(ROOT/p)==h for p,h in unchanged.items())
rootcase=old/'original-task-ids-v4.json';assert load(rootcase)['exit']==101
assert sha(ROOT/'crates/pqc_scan_core/tests/task_ids.rs')==oldcap['bindings']['crates/pqc_scan_core/tests/task_ids.rs']
assert all(not (ROOT/'tasks'/id/'task.yaml').exists() for id in ['089','090'])
write('unchanged-evidence-reuse.json',{'source':source,'unchangedRendererAndJSInputs':unchanged,'reportUIReceipt':str((old/'report-ui.json').relative_to(ROOT)),'reportUIReceiptSha256':sha(old/'report-ui.json'),'reportUILogSha256':sha(old/'report-ui.log'),'scope':'Unchanged renderer/JS limited reuse only; actual final recipes have fresh CLI and browser evidence. No old full-source PASS is claimed.','originalCheckout':{'receipt':str(rootcase.relative_to(ROOT)),'sha256':sha(rootcase),'logSha256':sha(old/'original-task-ids-v4.log'),'exit':101,'cause':'Historical089/090 directories have no current direct task definitions. Test source and this layout are unchanged. This remains a failed original-root check, never a passing original-root workspace run.'},'defaultFullReuse':{'receipt':'default-workspace-v2.json','sha256':sha(OUT/'default-workspace-v2.json'),'independentAssessment':'independent-cli-reuse-v3.json','scope':'v2 to v3 changes only an equivalent Option predicate and README prose. Fresh final v3 affected/default Clippy/build/fmt plus full all-feature checks close changed paths; no fresh full-default-v3 claim.'}})
paths=sorted((ROOT/'tasks/097').glob('*.py'))+sorted((ROOT/'tasks/097/fixtures/python').glob('*.py'))
for p in paths:ast.parse(p.read_text(),filename=str(p))
write('script-syntax-final.json',{'exit':0,'command':'ast.parse only, without executing scripts','files':{str(p.relative_to(ROOT)):sha(p) for p in paths}})
# Retire only the new temporary download/cache duplicates after lossless retained artifact verification.
cache=Path('/private/var/tmp/q097-negative-build');art=OUT/'negative-artifacts';removed=[]
if cache.exists():
 assert cache.is_dir() and not cache.is_symlink()
 for p in cache.iterdir():
  assert p.is_file() and not p.is_symlink()
  if p.name!='Dockerfile':assert (art/p.name).is_file() and sha(p)==sha(art/p.name)
  else:assert sha(p)==load(OUT/'negative-build-v5.json')['dockerfileSha256']
  removed.append(str(p))
 shutil.rmtree(cache)
active=subprocess.check_output(['docker','ps','--filter','label=pqc.task=097','--format','{{.ID}} {{.Names}} {{.Status}}'],text=True);assert not active.strip()
retained=sum(p.stat().st_size for base in [ROOT/'tasks/097',ROOT/'target/task097-final-v3',ROOT/'target/task097-binaries'] for p in base.rglob('*') if p.is_file())
assert retained<180*1024**2 and shutil.disk_usage(ROOT).free>5*1024**3
write('retention-final.json',{'retainedLogicalBytes':retained,'budgetBytes':180*1024**2,'freeBytes':shutil.disk_usage(ROOT).free,'scope':['tasks/097','target/task097-final-v3','target/task097-binaries'],'archivedSnapshots':'archived-intermediates.json','removedNewDuplicateDownloads':removed,'activeFixtureContainers':active,'deliveryServer':'browser-server-delivery.json','preserved':'Pre-existing caches, historical evidence, all other task outputs and final immutable negative image remain untouched.'})
# Nonrecursive frozen technical index: later review/closeout receipts are not backfilled here.
entries=[]
for p in sorted(OUT.glob('*.json')):
 if p.name in ['validation-index.json','closeout-record-bindings.json'] or p.name.startswith(('independent-technical-final','independent-post-record')):continue
 d=load(p);row={'file':p.name,'sha256':sha(p)}
 if isinstance(d,dict):
  for k in ['exit','status','passed','complete','contentUnchanged','capture','configuration']:
   if k in d:row[k]=d[k]
 log=p.with_suffix('.log')
 if log.exists():
  row['logSha256']=sha(log)
  if isinstance(d,dict) and 'logSha256' in d:assert d['logSha256']==sha(log)
  counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',log.read_text())
  if counts:row['testTotals']={k:sum(int(c[i]) for c in counts) for i,k in enumerate(['passed','failed','ignored'])}
 entries.append(row)
write('validation-index.json',{'source':source,'frozenAt':datetime.datetime.now(datetime.timezone.utc).isoformat(),'entries':entries,'mandatoryCargoReceipts':checks,'mandatoryNativeReceipts':['python-positive-v3','dotnet-positive-v3','python-unsupported-v3','dotnet-unsupported-v2','python-provider-unavailable-v2','python-unittest-final-v1'],'interpretation':'Final v3 all-feature/full and default affected gates; v2 full-default scoped independent reuse. Earlier failed/stopped runs remain history and are not required gate successes. Original-root task_ids remains failed within the preserved historical boundary. Later technical/record closure receipts are excluded to avoid recursive hashes.'})
print('frozen index',len(entries),'receipts; retention',round(retained/1024**2,2),'MiB; source',source['snapshot'])
