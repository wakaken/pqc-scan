"""Reconcile final receipts and immutable final-build outputs; no scanned code execution."""
from pathlib import Path
import ast,copy,hashlib,json,re,sys
R=Path(__file__).resolve().parents[2];E=R/'tasks/098/evidence/20261207-openssl-01'
sys.path.insert(0,str(R/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda n:json.loads((E/n).read_text())
def save(n,d):
 if (E/n).exists():
  assert load(n)==d,n
  return
 with (E/n).open('x') as f:json.dump(d,f,indent=2,ensure_ascii=False);f.write('\n')
source=evidence_identity.source_identity(R);assert source['snapshot']=='53805b7d5a88acb6834f1470a560c347854faeae51b80a0e7be9996aa809d76b'
rows=[]
for config,tag in [('default','final5'),('all','final5all')]:
 for check in ['compile-tests','workspace','clippy','build']:
  n=f'{config}-{check}-{tag}.json';d=load(n);assert d['exit']==0 and d['contentUnchanged'] and evidence_identity.same_source(source,d['sourceBefore']);assert sha(E/n.replace('.json','.log'))==d['logSha256']
  if check=='workspace':assert d['testBinariesBefore']==d['testBinariesAfter']
  rows.append(n)
for config in ['tls','ssh','kex','combined']:
 for check in ['compile-tests','startup','remediation']:
  n=f'{config}-{check}-final5optional.json';d=load(n);assert d['exit']==0 and d['contentUnchanged'] and evidence_identity.same_source(source,d['sourceBefore']);assert sha(E/n.replace('.json','.log'))==d['logSha256']
  if check!='compile-tests':assert d['testBinariesBefore']==d['testBinariesAfter']
  rows.append(n)
for n in ['fmt-final5.json','ui-node-final5.json']:
 d=load(n);assert d['exit']==0 and d['contentUnchanged'];rows.append(n)
build=load('default-build-final5.json');binary=load('final-build-binary-final5.json');assert build['binaryAfter']==binary['sha256']==sha(R/'target/task098-binaries/final-default')
for n in ['cli-current-en-final5build.json','cli-current-ja-final5build.json','cli-old-kb-en-final5build.json']:
 d=load(n);assert d['exit']==0 and d['unchanged'] and d['binaryBefore']==d['binaryAfter']==binary['sha256'];rows.append(n)
save('binary-reconciliation-final5.json',dict(status='PASS',source=source,receipts=rows,finalBuildSha256=binary['sha256'],testedCompiledSha256=load('final-default-binary-final5.json')['sha256'],profileBoundary='cargo build output differs from test-compile output; both retained losslessly, final CLI rerun against actual build output. Test binaries unchanged across execution. No source change.'))
def normalized(p):
 d=json.loads(p.read_text());ids={o['id']:o['occurrence_key'] for o in d['observations']}
 def visit(x):
  if isinstance(x,str):return ids.get(x,x)
  if isinstance(x,list):return [visit(v) for v in x]
  if isinstance(x,dict):return {k:visit(v) for k,v in x.items()}
  return x
 d=visit(d);d['run'].pop('id');d['run'].pop('generated_at');return d
paths=[E/'cli'/p/'scan.inventory.v1.json' for p in ['baseline','reports/en','old-kb']];a,b,c=map(normalized,paths);assert a==b==c
save('native-projection-compatibility-final5build.json',dict(status='PASS',files={str(p.relative_to(E)):sha(p) for p in paths},observations=len(b['observations']),assets=len(b['assets']),normalization='Observation IDs replaced by unchanged occurrence_key across all references; only run.id and run.generated_at removed; all remaining values and ordering identical.'))
f=load('fixture-contracts-final3.json');f['source']='capture-final5.json';f['ownedFixtures']={str(p.relative_to(R)):sha(p) for p in (R/'tasks/098/fixtures').rglob('*') if p.is_file()};f['runtimeReceipts'].append('native-environment-v1.json');f['environmentEvidence']+=' native-environment-v1.json compiles and executes C and C++ checks of compiled header and linked runtime3.5.4, header hashes and pre/post executable hashes.'
for n in f['runtimeReceipts']:
 d=load(n);assert d['exit']==(1 if n=='missing-getter-v1.json' else 0)
 for p,h in d['inputs'].items():assert sha(R/p)==h
for p,h in f['upstreamFrozenInputs'].items():assert sha(R/p)==h
save('fixture-contracts-final5.json',f)
save('browser-acceptance-final5build.json',dict(status='PASS',source=source,binarySha256=binary['sha256'],reports={lang:sha(E/f'cli/reports/{lang}/report.html') for lang in ['en','ja']},freshObservations=['Reloaded actual final-build JA report at 127.0.0.1:62108, generation2026/12/07 15:43:54 JST;74 findings27 detected files','Filtered ruby-old/app.rb; expanded rule, occurrence and Source/Before/After; observed3.3.0 declaration vs4.0.0 required wrapper, backend3.5.4 and distinct peer/hostname verification in rendered full examples','Natural viewport screenshot observed; browser tab marked deliverable'],preciseReuse=['browser-acceptance-final4.json actual EN/JA desktop/mobile,keyboard,manual clipboard,loaded-offline observations','browser-acceptance-final5.json fresh final-source conflict suppression and EN/JA switch','browser-content-equivalence-final5build.json proves all final HTML except two generated times equals final5 observed version'],limits='No claim of repeated clipboard/offline/viewport actions on build output; reuse is exact full HTML/scripts/styles/localized-data equivalence. No copy button added; manual selection retained.'))
docs=['docs/user/KNOWLEDGE.md','docs/user/KNOWLEDGE.ja.md','knowledge/README.md','.agents/skills/verify-pqc-scan/features/detection.md','.agents/skills/verify-pqc-scan/features/html-report.md'];links=[]
for n in docs:
 p=R/n
 for link in re.findall(r'\]\(([^)]+)\)',p.read_text()):
  if '://' not in link and not link.startswith('#'):
   target=(p.parent/link.split('#')[0]);assert target.exists(),(n,link);links.append([n,link])
scripts={}
for p in (R/'tasks/098').glob('*.py'):ast.parse(p.read_text());scripts[str(p.relative_to(R))]=sha(p)
save('documentation-syntax-final5.json',dict(status='PASS',documents={p:sha(R/p) for p in docs},links=links,scripts=scripts,scriptSyntax='ast.parse only'))
print('PASS final source, binaries, fixtures, native projection, report applicability and docs')
