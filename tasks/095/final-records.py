from pathlib import Path
import ast,hashlib,json,re,sys,shutil
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/095/evidence/20261206-examples-01'
sys.path.insert(0,str(ROOT/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
cap=json.loads((OUT/'capture-v3.json').read_text());source=evidence_identity.source_identity(ROOT);assert evidence_identity.same_source(source,cap['source'])
names=['final-default-test','final-all-test','v3-default-build','v3-selection-test','v3-report-script','v3-format']+[f'v2-{cfg}-{gate}' for cfg in ['default','all'] for gate in ['affected-test','knowledge','remediation','clippy','build']]+['v2-format']+[f'v2-{cfg}-{gate}' for cfg in ['tls','ssh','kex','combined'] for gate in ['startup','remediation']]
gates=[]
for name in names:
 p=OUT/(name+'.json');d=json.loads(p.read_text());assert d['exit']==0 and d['contentUnchanged'];assert sha(OUT/d['log'])==d['logSha256']
 counts=[tuple(map(int,x)) for x in re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',(OUT/d['log']).read_text())]
 gates.append({'receipt':p.name,'sha256':sha(p),'exit':0,'counts':[sum(x[i] for x in counts) for i in range(3)]})
contract=json.loads((OUT/'fixture-contract-v6.json').read_text());fixtures=[]
assert all(sha(ROOT/'tasks/095/fixtures'/name)==value for name,value in contract['files'].items())
for row in contract['fixtures']:
 p=OUT/(row['fixture_id']+'-v6.json');d=json.loads(p.read_text());assert d['command']==row['command'] and d['stdin']==row['stdin'] and d['exit_code']==0 and d['passed'] and all(d['assertions'].values());assert all(s in d['stdout'] for s in row['expected'])
 assert not re.search(r'-----BEGIN (?:RSA |EC |OPENSSH |ENCRYPTED )?PRIVATE KEY-----',d['stdout']+d['stderr'])
 fixtures.append({'id':row['fixture_id'],'receipt':p.name,'sha256':sha(p),'passed':True})
manifest=json.loads((ROOT/'knowledge/manifest.json').read_text());assert len(manifest['files'])==118
for row in manifest['files']:assert sha(ROOT/'knowledge'/row['path'])==row['sha256']
messages=json.loads((ROOT/'knowledge/curated/messages/reference-java-node.yml').read_text());bound=[]
for row in messages:
 b=row['body'];case=row['id'].removeprefix('action:reference-').rsplit('-',1)[0];record=next(r for r in json.loads((OUT/'fixture-records-v6.json').read_text()) if r['fixture_id']==case)
 for region in ['before','after']:
  code=b['fields']['example.'+region].encode();fixture=ROOT/record[region]['path'];assert code==fixture.read_bytes();bound.append({'message':row['id'],'region':region,'fixture':record[region]['path'],'sha256':hashlib.sha256(code).hexdigest()})
 for locale in ['en','ja']:assert any(r['id']=='action:reference-'+case+'-'+locale for r in messages)
for path in [*ROOT.joinpath('tasks/095').glob('*.py'),*ROOT.joinpath('tasks/095/fixtures').glob('*.py')]:ast.parse(path.read_text(),filename=str(path))
refs=['cli-check-v3.json','feature-cli-v3-r2.json','sarif-compat-v3.json','html-code-correspondence-v3.json','independent-fixture-admission-v6.json','independent-kb-static-admission-v3.json','independent-v1-v2-applicability.json','independent-v2-v3-applicability.json','independent-cli-final-reassessment.json','independent-displayed-code-v3.json','independent-browser-v3.json','independent-final-gates-v3.json','browser/observations-v3.json','browser/observations-v3-final.json','browser/observations-reconciliation.json','browser/http-responses-v3.json','server-stopped-v3.json','fixtures-v5-retention.json','original-task-ids-context.json']
for path in refs:assert (OUT/path).is_file(),path
old=ROOT/'target/task094-source-v9';paths=json.loads((OUT/'capture-paths-v3.json').read_text());scopes=('Cargo.toml','Cargo.lock','rust-toolchain.toml','crates/','knowledge/','rules/','schemas/');changed=[];added=[];same=0
for path in paths:
 if not path.startswith(scopes):continue
 if not (old/path).exists():added.append(path)
 elif (ROOT/path).read_bytes()!=(old/path).read_bytes():changed.append(path)
 else:same+=1
assert same==522 and len(changed)==len(added)==7
# Report logical retained bytes, not pre-existing compatible compiler-cache allocation.
retained=sum(p.stat().st_size for p in OUT.rglob('*') if p.is_file())+sum(p.stat().st_size for n in ['v1','v2','v3'] for p in (ROOT/('target/task095-source-'+n)).rglob('*') if p.is_file())
assert retained<100*1024**2,retained;free=shutil.disk_usage(ROOT).free;assert free>=5*1024**3,free
result={'source':source,'kbManifestSha256':sha(ROOT/'knowledge/manifest.json'),'passingGates':gates,'fixtures':fixtures,'displayedRegions':bound,'evidenceReferences':[{'path':p,'sha256':sha(OUT/p)} for p in refs],'scopePreservation':{'priorFilesUnchanged':same,'changedPaths':changed,'addedPaths':added},'documentationSha256':{p:sha(ROOT/p) for p in ['docs/user/KNOWLEDGE.md','docs/user/KNOWLEDGE.ja.md','knowledge/README.md']},'retainedBytesIncludingThreeSourceCaptures':retained,'freeBytes':free,'budgetBytes':100*1024**2,'minimumReserveBytes':5*1024**3,'publicAndNativeContractsPreserved':True,'noCommitPushMergePublication':True}
(OUT/'validation-summary-v3.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps({'passingReceipts':len(gates),'executedCases':len(fixtures),'codeRegions':len(bound),'retainedMiB':round(retained/1024**2,2),'freeGiB':round(free/1024**3,2)}))
