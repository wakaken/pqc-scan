"""Reconcile final-source checks and actual binaries; never execute inspected inputs."""
from pathlib import Path
import ast,collections,hashlib,json,sys
R=Path(__file__).resolve().parents[2];E=R/'tasks/099/evidence/20261207-middleware-01';TAG='final8'
sys.path.insert(0,str(R/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
def load(n):return json.loads((E/n).read_text())
def save(n,d):
 with (E/n).open('x') as f:json.dump(d,f,indent=2,ensure_ascii=False);f.write('\n')
source=evidence_identity.source_identity(R);assert source['snapshot']=='6b4fb4d3d94a63506a3bfb4017b8114ca1a1ad08b7fa96db1638f38df9b102c9'
receipts=[]
for config in ['default','all']:
 for check in ['compile-tests','workspace','build']:
  name=f'{config}-{check}-{TAG}.json';d=load(name);assert d['exit']==0 and d['contentUnchanged'] and evidence_identity.same_source(source,d['sourceBefore']),name
  assert sha(E/name.replace('.json','.log'))==d['logSha256']
  if check=='workspace':assert d['testBinariesBefore']==d['testBinariesAfter'],name
  receipts.append(name)
 name=f'{config}-clippy-preflight-{TAG}.json';d=load(name);assert d['exit']==0 and d['contentUnchanged'] and evidence_identity.same_source(source,d['sourceBefore']);assert sha(E/name.replace('.json','.log'))==d['logSha256'];receipts.append(name)
for config in ['tls','ssh','kex','combined']:
 for check in ['compile-tests','startup','remediation','build']:
  name=f'{config}-{check}-{TAG}.json';d=load(name);assert d['exit']==0 and d['contentUnchanged'] and evidence_identity.same_source(source,d['sourceBefore']),name
  assert sha(E/name.replace('.json','.log'))==d['logSha256']
  if check in ['startup','remediation']:assert d['testBinariesBefore']==d['testBinariesAfter']
  receipts.append(name)
for name in ['fmt-final8.json','node-ui-final8.json','privacy-reference-final8.json','report-privacy-final8.json','diff-check-final8.json']:
 d=load(name);assert d['exit']==0 and d['contentUnchanged'] and evidence_identity.same_source(source,d['sourceBefore']);assert sha(E/name.replace('.json','.log'))==d['logSha256'];receipts.append(name)
binary=load('final-build-binary-final8.json');assert binary['sha256']==sha(R/'target/task099-binaries/final8-default')==load('default-build-final8.json')['binaryAfter']
for name in ['cli-current-en-final8.json','cli-current-ja-final8.json','cli-old-kb-en-final8.json']:
 d=load(name);assert d['exit']==0 and d['sourceUnchanged'] and evidence_identity.same_source(source,d['source']) and d['binaryBefore']==d['binaryAfter']==binary['sha256'];receipts.append(name)
for name in ['cli-acceptance-final8.json','metadata-cli-final8.json']:
 d=load(name);assert d['status']=='PASS' and evidence_identity.same_source(source,d['source']);receipts.append(name)
d=load('feature-cli.json');assert d['complete'] and evidence_identity.same_source(source,d['source']) and len(d['commands'])==18
for command in d['commands']:
 assert command['exit']==0 and command['binaryBefore']==command['binaryAfter'] and sha(E/command['log'])==command['logSha256']
 config=command['configuration'];assert command['binaryAfter']==load(f'{config}-build-final8.json')['binaryAfter']
receipts.append('feature-cli.json')
diff=json.loads((E/'kb-diff-final8.log').read_text().split('\nSTDERR:')[0]);assert collections.Counter(x['change'] for x in diff['changes'])=={'added':64,'changed':1};assert not diff['upstream_changed'];assert diff['before']['data_version']==diff['after']['data_version']=='0.6.1';assert diff['before']['assessment_catalog_version']==diff['after']['assessment_catalog_version']=='2.0.0'
fixtures=load('fixture-contracts-final8.json');assert len(fixtures['roles'])==8 and fixtures['status']=='PASS'
for row in fixtures['roles']:
 assert sha(E/row['runtimeReceipt'])==row['runtimeReceiptSha256'];runtime=load(row['runtimeReceipt']);assert runtime['passed'] and runtime['inputsUnchanged'] and not runtime['cleanupErrors']
 for p,h in runtime['inputs'].items():assert sha(R/p)==h,p
for p in (R/'tasks/099').glob('*.py'):ast.parse(p.read_text())
assert load('browser-content-equivalence-final8.json')['status']=='PASS'
save('final-checks-final8.json',dict(status='PASS',source=source,receipts={name:sha(E/name) for name in receipts},actualDefaultBuildSha256=binary['sha256'],runtimeContractSha256=sha(E/'fixture-contracts-final8.json'),knownBoundary='Approved selected-source workspace, retaining direct task definitions/frozen integration inputs. Known original-root historical task_ids failure is not repaired or labeled passing.',preservation='No commit/push/merge/publication, no task100+, no new branch/worktree. Historical and unrelated dirty source retained.'))
print('PASS final checks, actual binaries, exports, fixtures and source correspondence')
