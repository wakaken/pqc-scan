"""Reconcile required receipts without relabeling historical or supplemental failures."""
from pathlib import Path
import hashlib,json,re,sys
R=Path(__file__).resolve().parents[2];E=R/'tasks/100/evidence/20261207-projection-01'
sys.path.insert(0,str(R/'scripts'));import evidence_identity
SHA=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
LOAD=lambda p:json.loads(p.read_text())
source=evidence_identity.source_identity(R);cap=LOAD(E/'capture-final1.json')
assert evidence_identity.same_source(source,cap['source'])
assert all(SHA(root/p)==h for root in [R,Path(cap['destination'])] for p,h in cap['bindings'].items())
checks=['targeted-core-report-final1','default-compile-tests-final1','default-workspace-final1','default-clippy-final1','default-build-final1','fmt-final1','all-compile-tests-final1','all-workspace-final1','all-clippy-final1','all-build-final1']
checks += [config+'-'+kind+'-final1' for config in ['tls','ssh','kex','combined'] for kind in ['compile-tests','startup','remediation','build']]
receipts={}
for name in checks:
 p=E/(name+'.json');v=LOAD(p)
 assert v['exit']==0 and v['contentUnchanged'] and evidence_identity.same_source(source,v['sourceAfter'])
 assert SHA(p.with_suffix('.log'))==v['logSha256']
 receipts[p.name]=SHA(p)
counts={}
for config in ['default','all']:
 log=(E/(config+'-workspace-final1.log')).read_text()
 results=re.findall(r'test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored;',log)
 assert results and all(r[0]=='ok' and r[2]=='0' for r in results)
 counts[config]={kind:sum(int(row[i]) for row in results) for kind,i in [('passed',1),('failed',2),('ignored',3)]}
 ignored=lambda t:sorted(re.findall(r'^test (.+) \.\.\. ignored(?:,.*)?$',t,re.M))
 historical=(R/('tasks/099/evidence/20261207-middleware-01/'+config+'-workspace-final8.log')).read_text()
 assert ignored(log)==ignored(historical)
 counts[config]['existingIgnoredNames']=ignored(log)
for name in ['cli-acceptance-final1','metadata-cli-final1','extra-checks-final2','feature-cli-final1','independent-source-assessment-final1','independent-cli-applicability-final1','schemas-features-final1']:
 p=E/(name+'.json');v=LOAD(p);assert evidence_identity.same_source(source,v['source'])
 assert v.get('status','').startswith('PASS') or v.get('assessmentStatus')=='PASS',name
 receipts[p.name]=SHA(p)
# Bind the exact driven binary to the final cargo-build cache artifact.
binary=LOAD(E/'default-binary-final1.json');assert SHA(Path(binary['path']))==SHA(Path(binary['cachePath']))==binary['sha256']
features=LOAD(E/'feature-cli-final1.json')
for config in features['configurations']:
 assert SHA(Path(config['binary']))==config['binaryBefore']==config['binaryAfter']
 build=LOAD(E/(config['configuration']+'-build-final1.json'))
 assert build['binaryAfter']==config['binaryAfter']
# Legacy rules, KB and public inventory/assessment schemas are byte-preserved.
old=LOAD(R/'tasks/099/evidence/20261207-middleware-01/capture-final8.json');unchanged={}
for name,h in old['bindings'].items():
 if name.startswith(('rules/','knowledge/','schemas/')):
  assert SHA(R/name)==h,name;unchanged[name]=h
sizes={name:{kind:(E/'cli'/kind/name).stat().st_size for kind in ['baseline099','en']} for name in ['report.json','report.sarif','report.html','report.md','cbom.json','scan.inventory.v1.json']}
value=dict(status='PASS',source=source,requiredReceipts=receipts,workspace=counts,defaultBinary=binary,featureCommands=features,unchangedMachineInputCount=len(unchanged),unchangedMachineInputDigest=hashlib.sha256(json.dumps(unchanged,sort_keys=True).encode()).hexdigest(),artifactBytes=sizes,growthExplanation='Only optional guidance metadata and full SARIF occurrence/common-help payloads grow. HTML/Markdown semantics stay equal after proven generated-at/run-bound native identifiers; inventory data/CBOM unchanged.',supplementalFailure='Unchanged migration-navigation test34 is59/1 on root and099; it is outside the affected RG15/RG16 routes. See independent-cli-applicability-final1 and supplemental-migration-baseline; never counted as required PASS.',boundary='Approved selected source includes direct task definitions/frozen inputs; original-root historical task_ids failure remains distinct.',workingExampleReuse='No KB/fixture/example/environment inputs changed;099 communication remains historical operation evidence only. Task100 actual CLI proves exact recipe/action/example/source projection for its outputs.')
with (E/'final-checks-final2.json').open('x') as f:json.dump(value,f,indent=2);f.write('\n')
print('PASS',len(receipts),'required/independent receipts',counts)
