"""Freeze final v4 source checks and explicitly scoped unchanged evidence."""
from pathlib import Path
import ast,datetime,hashlib,json,re,shutil,subprocess,sys
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/097/evidence/20261207-signatures-01'
sys.path.insert(0,str(ROOT/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
def write(name,v):
 with (OUT/name).open('x') as f:json.dump(v,f,indent=2,ensure_ascii=False);f.write('\n')
source=evidence_identity.source_identity(ROOT);cap=load(OUT/'capture-v4.json');assert source==cap['source']
assert all(sha(ROOT/p)==h and sha(Path(cap['destination'])/p)==h for p,h in cap['bindings'].items())
checks=[f'{c}-{n}-v4' for c in ['default','all'] for n in ['compile','workspace','clippy','build']]+['fmt-v4']
checks += [f'{c}-{n}-v4' for c in ['tls','ssh','kex','combined'] for n in ['compile-tests','startup','remediation']]
for n in checks:
 d=load(OUT/(n+'.json'));assert d['exit']==0 and d['contentUnchanged'] and d['sourceAfter']==source
 assert sha(OUT/(n+'.log'))==d['logSha256']
 if n.endswith('workspace-v4'):assert d['testBinariesBefore']==d['testBinariesAfter'],n
native=['python-positive-v3','dotnet-positive-v3','python-unsupported-v3','dotnet-unsupported-v2','python-provider-unavailable-v2','python-unittest-final-v1']
inputs={str(p.relative_to(ROOT)):sha(p) for p in (ROOT/'tasks/097/fixtures').rglob('*') if p.is_file()}
reused=[]
for n in native:
 d=load(OUT/(n+'.json'));assert d['passed']
 language='python' if n.startswith('python') else 'dotnet'
 used={k:h for k,h in d['inputs'].items() if k.startswith('tasks/097/fixtures/'+language+'/')}
 assert all(inputs.get(k)==h for k,h in used.items()),n
 added=sorted(set(inputs)-set(d['inputs']));changed=sorted(k for k,h in d['inputs'].items() if inputs.get(k)!=h)
 assert added in [[],['tasks/097/fixtures/python/test_signature.py']]
 assert all(not k.startswith('tasks/097/fixtures/'+language+'/') for k in changed)
 assert sha(OUT/(n+'.stdout'))==d['stdoutSha256'] and sha(OUT/(n+'.stderr'))==d['stderrSha256']
 image=d['command'][d['command'].index('-i')+1];actual=load_image=subprocess.check_output(['docker','image','inspect',image],text=True)
 assert json.loads(actual)[0]['Id']==d['image']
 reused.append(dict(receipt=n+'.json',sha256=sha(OUT/(n+'.json')),image=image,imageId=d['image'],consumedLanguageFixtureInputsUnchanged=True,consumedInputs=used,unconsumedAddedInputs=added,unconsumedOtherLanguageChanges=changed))
reuse=load(OUT/'unchanged-evidence-reuse.json');assert all(sha(ROOT/p)==h for p,h in reuse['unchangedRendererAndJSInputs'].items())
old=load(ROOT/'tasks/096/evidence/20261207-tls-01/capture-v4.json')
assert sha(ROOT/'crates/pqc_scan_core/tests/task_ids.rs')==old['bindings']['crates/pqc_scan_core/tests/task_ids.rs']
assert all(not (ROOT/'tasks'/n/'task.yaml').exists() for n in ['089','090'])
write('unchanged-evidence-reuse-v4.json',dict(source=source,native=reused,scope='Native fixtures, locks, commands, exact immutable image IDs and all consumed language fixture bytes are unchanged; additive unittest is not invoked by the earlier fixed commands, and the earlier Python provider run does not consume its changed .NET Before sibling; all positive/rejection assertions remain applicable. No native signature skip is success. No previous full Rust workspace PASS is reused: both final v4 configurations ran freshly.',rendererAndOriginalRootFailure={'receipt':'unchanged-evidence-reuse.json','sha256':sha(OUT/'unchanged-evidence-reuse.json'),'scope':'Only unchanged renderer/JS and original-root historical task_ids exit101 boundary; never the old defaultFullReuse entry. Fresh final report content is separately source-bound.'},browser={'receipt':'browser-acceptance-v4.json','sha256':sha(OUT/'browser-acceptance-v4.json'),'scope':'Fresh final render/keyboard/origin-unavailable checks plus manual clipboard/remaining combinations limited reuse under exact HTML equivalence except generated timestamps.'}))
assert load(OUT/'cli-acceptance-v4.json')['status']=='PASS' and load(OUT/'browser-acceptance-v4.json')['status']=='PASS'
assert load(OUT/'old-engine-new-kb-v4.json')['passed']
feature=load(OUT/'feature-cli-v4.json');assert feature['source']==source and feature['complete'] and len(feature['commands'])==14
assert all(x['exit']==0 and x['binaryBefore']==x['binaryAfter'] and sha(OUT/x['log'])==x['logSha256'] for x in feature['commands'])
diff=load(OUT/'kb-diff-final-v4.stdout');assert len(diff['changes'])==28 and all(x['change']=='added' for x in diff['changes'])
base=load(OUT/'baseline.json')['files'];current={str(p.relative_to(ROOT)):sha(p) for scope in evidence_identity.PRODUCT for p in ([ROOT/scope] if (ROOT/scope).is_file() else (ROOT/scope).rglob('*')) if p.is_file()}
assert not set(base)-set(current)
write('final-preservation-v4.json',dict(source=source,baselineSha256=sha(OUT/'baseline.json'),changedOrAdded=sorted(k for k,v in current.items() if base.get(k)!=v),removed=[],unchangedProductFiles=sum(current.get(k)==v for k,v in base.items())))
paths=sorted((ROOT/'tasks/097').glob('*.py'))+sorted((ROOT/'tasks/097/fixtures/python').glob('*.py'))
for p in paths:ast.parse(p.read_text(),filename=str(p))
r=subprocess.run(['git','diff','--check'],cwd=ROOT,capture_output=True,text=True);assert r.returncode==0
write('script-syntax-diff-v4.json',dict(exit=0,syntax='ast.parse only, scripts not executed',files={str(p.relative_to(ROOT)):sha(p) for p in paths},diffCheck=dict(command=['git','diff','--check'],exit=r.returncode,stdout=r.stdout,stderr=r.stderr)))
active=subprocess.check_output(['docker','ps','--filter','label=pqc.task=097','--format','{{.ID}} {{.Names}} {{.Status}}'],text=True);assert not active.strip()
scopes=['tasks/097','target/task097-final-v4','target/task097-binaries'];retained=sum(p.stat().st_size for b in scopes for p in (ROOT/b).rglob('*') if p.is_file())
assert retained<240*1024**2 and shutil.disk_usage(ROOT).free>5*1024**3
write('retention-final-v4.json',dict(retainedLogicalBytes=retained,budgetBytes=240*1024**2,freeBytes=shutil.disk_usage(ROOT).free,scope=scopes,preArchiveAccounting='The accounting check observed243.78MiB including both v3/v4 raw snapshots and binaries, exceeding the explained240MiB retained budget. The new run-owned v3 raw snapshot was then losslessly archived/verified and only its redundant directory retired. Current retained total is below240MiB; no historical bytes were discarded.',priorSnapshots=['archived-intermediates.json','archived-v3-source.json'],activeFixtureContainers=active,preserved='All historical receipts, prior sources losslessly archived, final binaries, other tasks and pre-existing caches preserved.'))
entries=[]
for p in sorted(OUT.glob('*.json')):
 if p.name=='validation-index-v4.json' or p.name.startswith(('independent-technical-final-v4','independent-post-record-v4','closeout-record-bindings-v4')):continue
 d=load(p);row=dict(file=p.name,sha256=sha(p))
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
write('validation-index-v4.json',dict(source=source,frozenAt=datetime.datetime.now(datetime.timezone.utc).isoformat(),entries=entries,mandatoryCargoReceipts=checks,mandatoryNativeReceipts=native,interpretation='Final v4 default/all full fresh workspace gates and affected optional checks. Prior v3 completion/technical/post-record PASS is superseded and historical. Native/renderer/manual-copy evidence is reused only within explicit unchanged bindings. Original-root task_ids remains failed; selected-source boundary is not original-root PASS. Later technical/post-record/closeout receipts excluded to prevent recursive hashes.'))
print('Frozen v4 index:',len(entries),'entries;',round(retained/1024**2,2),'MiB;',source['snapshot'])
