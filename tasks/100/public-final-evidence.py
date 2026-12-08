"""Close only explicit final-source receipts; failed/intermediate runs stay historical."""
from pathlib import Path
import json,hashlib,sys,re,datetime
R=Path(__file__).resolve().parents[2];BASE=R/'tasks/100/evidence/20261208-public-guidance-01';T=BASE/'final';P=BASE/'final-build';sys.path.insert(0,str(R/'scripts'));import evidence_identity
load=lambda p:json.loads(p.read_text());sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();source=evidence_identity.source_identity(R);capture=load(T/'capture-public6.json');assert evidence_identity.same_source(source,capture['source']);assert all(sha(root/path)==value for root in [R,Path(capture['destination'])] for path,value in capture['bindings'].items())
required=[f'default-{name}-public6.json' for name in ['clippy','compile-tests','workspace','build']]+['fmt-public6.json']+[f'all-{name}-public6.json' for name in ['clippy','compile-tests','workspace','build']]+[f'{config}-{name}-public6.json' for config in ['tls','ssh','kex','combined'] for name in ['compile-tests','startup','remediation','build']]
receipts={};counts={}
for name in required:
 p=T/name;row=load(p);assert row['exit']==0 and row['contentUnchanged'] and evidence_identity.same_source(source,row['sourceBefore']) and evidence_identity.same_source(source,row['sourceAfter']);assert sha(p.with_suffix('.log'))==row['logSha256'];receipts[str(p.relative_to(BASE))]=sha(p)
for config in ['default','all']:
 text=(T/f'{config}-workspace-public6.log').read_text();values=[tuple(map(int,m)) for m in re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',text)];totals=tuple(map(sum,zip(*values)));assert totals==({'default':(1323,0,3),'all':(1389,0,5)}[config]);counts[config]=dict(passed=totals[0],failed=totals[1],existingIgnored=totals[2]);old=(R/'tasks/100/evidence/20261207-projection-01'/f'{config}-workspace-final1.log').read_text();assert set(re.findall(r'test (.+?) \.\.\. ignored',text))==set(re.findall(r'test (.+?) \.\.\. ignored',old))
for name in ['actual-cli-public6.json','metadata-cli-public6.json','earlier-family-cli-public6.json','old-kb-compatibility-public6.json','saved-markdown-verified-public6.json','feature-cli-public6.json','schemas-actual-public6.json','compile-production-export-equivalence-public6.json','browser-final-public6.json','tooling-and-diff-public6.json']:
 p=P/name;row=load(p);assert row['status']=='PASS';receipts[str(p.relative_to(BASE))]=sha(p)
p=P/'independent-production-applicability-public6.json';scoped=load(p)
assert scoped['status']=='PASS for scoped production CLI/browser applicability; final all/optional execution pending'
receipts[str(p.relative_to(BASE))]=sha(p)
# Every runtime file/hash is checked, including comparison binaries and input roots.
for p in P.glob('cli-*.json'):
 row=load(p);assert row['exit']==0 and row['sourceUnchanged'] and evidence_identity.same_source(source,row['source']);assert sha(Path(row['command'][0]))==row['binaryBefore']==row['binaryAfter'];out=Path(row['command'][row['command'].index('--out-dir')+1]);assert row['files']=={f.name:sha(f) for f in out.iterdir() if f.is_file()};inp=Path(row['command'][2]);assert row['inputHashes']=={str(f.relative_to(inp)):sha(f) for f in inp.rglob('*') if f.is_file()};receipts[str(p.relative_to(BASE))]=sha(p)
features=load(P/'feature-cli-public6.json')
for row in features['configurations']:
 config=row['configuration'];build=load(T/f'{config}-build-public6.json');assert row['binaryBefore']==row['binaryAfter']==build['binaryAfter']==sha(Path(row['binary']))
binary=load(P/'binary-public6.json');assert binary['sha256']==sha(Path(binary['path']))==sha(Path(binary['cache']))==load(T/'default-build-public6.json')['binaryAfter']
aux=load(P/'auxiliary-public6.json');assert aux['sourceUnchanged'] and evidence_identity.same_source(source,aux['source'])
for row in aux['commands']:
 assert sha(P/row['log'])==row['sha256'];assert row['exit']==(1 if row['name']=='migration-node' else 0)
assert '# pass 59' in (P/'migration-node-public6.log').read_text() and '# fail 1' in (P/'migration-node-public6.log').read_text();receipts['final-build/auxiliary-public6.json']=sha(P/'auxiliary-public6.json')
for name in ['independent-public-example-admission-v1.json','independent-primary-source-naming-v1.json','independent-earlier-primary-source-naming-v1.json','applied-earlier-primary-names-v1.json','message-copy-audit-public4.json']:
 p=BASE/name;receipts[name]=sha(p)
for row in load(BASE/'message-copy-audit-public4.json')['files']:assert sha(R/row['file'])==row['sha256']
# Count separately: the fixed verifier's combined count includes receipt objects.
schemaCounts={'remediationV2Objects':0,'knowledgeV2Receipts':0,'officialSarifFiles':0}
for p in (P/'cli').rglob('*'):
 if not p.is_file():continue
 if p.name=='scan.knowledge.v2.json':schemaCounts['knowledgeV2Receipts']+=1
 if p.name=='report.json':
  for f in load(p)['findings']:schemaCounts['remediationV2Objects']+=sum(a.get('remediation',{}).get('schema_version')==2 for a in f.get('recommended_actions',[]))
 if p.name=='report.sarif':
  schemaCounts['officialSarifFiles']+=1
  for run in load(p)['runs']:
   for result in run['results']:schemaCounts['remediationV2Objects']+=sum(a.get('remediation',{}).get('schema_version')==2 for a in result.get('properties',{}).get('guidance',[]))
result=dict(status='PASS',source=source,verificationBoundary='Approved selected source with direct task definitions and frozen integration inputs. Known original-root historical task_ids failure is not relabeled as root PASS.',requiredCargoReceipts=25,tests=counts,schemaCounts=schemaCounts,productionBinarySha256=binary['sha256'],requiredReceipts=receipts,knownUnrelatedFailure=dict(test='migration-navigation test34 /Distinguish key generation/',result='59pass1fail, unchanged from final100/099',applicability='Renderer/test exact hashes unchanged; independent final assessment must confirm this is outside naming acceptance.'),limits=['Compile-context and production binaries differ and are never conflated; final production runs and rendered applicability have independent receipts.','OS download completion unobserved; actual link/click/HTTP route/name and Rust tests establish this filename change.','CSP denies external page subresource/connect traffic; machine networking not disabled.','No101+, commit, push, merge or publication.'],recordedAt=datetime.datetime.now(datetime.timezone.utc).isoformat())
(P/'final-checks-public6.json').write_text(json.dumps(result,indent=2));print('PASS final source,25Cargo receipts,actual production exports/schema/browser and preservation checks')
