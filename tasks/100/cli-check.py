"""Drive only the owned static inputs; never execute inspected source or KB text."""
from pathlib import Path
import datetime,hashlib,json,re,subprocess,sys
R=Path(__file__).resolve().parents[2];E=R/'tasks/100/evidence/20261207-projection-01'
sys.path.insert(0,str(R/'scripts'));import evidence_identity
SHA=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
LOAD=lambda p:json.loads(p.read_text())
INPUT=R/'tasks/099/evidence/20261207-middleware-01/cli/inputs'
OLD=R/'target/task099-binaries/final8-default'
B=R/'target/task100-binaries/final1-default'
def save(name,value):
 with (E/name).open('x') as f:json.dump(value,f,indent=2,ensure_ascii=False);f.write('\n')
def drive(name,binary,kb,locale='en'):
 source=evidence_identity.source_identity(R);bh=SHA(binary)
 dest=E/'cli'/name
 if dest.exists():
  prior=LOAD(E/('cli-'+name+'.json'))
  assert prior['exit']==0 and prior['sourceUnchanged'] and evidence_identity.same_source(source,prior['source'])
  assert prior['binaryBefore']==prior['binaryAfter']==bh and prior['kbManifestSha256']==SHA(kb/'manifest.json')
  assert prior['inputHashes']=={str(p.relative_to(INPUT)):SHA(p) for p in INPUT.rglob('*') if p.is_file()}
  assert prior['ruleHashes']=={str(p.relative_to(R/'rules')):SHA(p) for p in (R/'rules').rglob('*.yml')}
  assert prior['files']=={p.name:SHA(p) for p in dest.iterdir() if p.is_file()}
  print('REUSE applicable',name,flush=True);return dest
 argv=[str(binary),'scan',str(INPUT),'--rules-dir',str(R/'rules'),'--kb-dir',str(kb),'--format','all','--inventory-json','--repository-scope','task099/owned-static','--lang',locale,'--out-dir',str(dest)]
 start=datetime.datetime.now(datetime.timezone.utc).isoformat()
 result=subprocess.run(argv,cwd=R,capture_output=True,text=True,timeout=180)
 save('cli-'+name+'.json',dict(command=argv,startedAt=start,finishedAt=datetime.datetime.now(datetime.timezone.utc).isoformat(),source=source,sourceUnchanged=evidence_identity.same_source(source,evidence_identity.source_identity(R)),binaryBefore=bh,binaryAfter=SHA(binary),kbManifestSha256=SHA(kb/'manifest.json'),inputHashes={str(p.relative_to(INPUT)):SHA(p) for p in INPUT.rglob('*') if p.is_file()},ruleHashes={str(p.relative_to(R/'rules')):SHA(p) for p in (R/'rules').rglob('*.yml')},exit=result.returncode,stdout=result.stdout,stderr=result.stderr,files={p.name:SHA(p) for p in dest.iterdir() if p.is_file()}))
 assert result.returncode==0 and SHA(binary)==bh
 assert evidence_identity.same_source(source,evidence_identity.source_identity(R))
 return dest

def stripped(v):
 v= json.loads(json.dumps(v));v['generated_at']=None
 for f in v['findings']:
  for a in f.get('recommended_actions',[]):a.pop('remediation',None)
 return v

def sarif_stripped(v):
 v=json.loads(json.dumps(v))
 for run in v['runs']:
  for rule in run['tool']['driver']['rules']:rule.pop('help',None)
  for result in run['results']:
   result['properties'].pop('guidance',None)
 return v

def native(v):
 v=json.loads(json.dumps(v))
 ids={o['id']:o['occurrence_key'] for o in v['observations']}
 def visit(x):
  if isinstance(x,str):return ids.get(x,x)
  if isinstance(x,list):return [visit(i) for i in x]
  if isinstance(x,dict):return {k:visit(i) for k,i in x.items()}
  return x
 v=visit(v);v['run'].pop('id');v['run'].pop('generated_at')
 return v

def main():
 assert SHA(OLD)=='63d228eac01ec5cb6cde19f2b141004201e3d19e8a4d8458a732bd2d1f7fc4b5'
 baseline=drive('baseline099',OLD,R/'knowledge')
 en=drive('en',B,R/'knowledge');ja=drive('ja',B,R/'knowledge','ja')
 oldkb=drive('old-kb',B,R/'target/task098-final-final5/knowledge')
 old=json.loads(subprocess.check_output(['git','show','HEAD:knowledge/manifest.json'],cwd=R))
 # The retained098 package is v0.6.1 but lacks the later middleware context gate.
 # A genuine pre-remediation package is frozen from HEAD for legacy omission.
 legacy=E/'legacy-kb';legacy.mkdir(exist_ok=True)
 for entry in old['files']:
  path=entry['path'];dest=legacy/path;dest.parent.mkdir(parents=True,exist_ok=True)
  data=subprocess.check_output(['git','show','HEAD:knowledge/'+path],cwd=R)
  assert hashlib.sha256(data).hexdigest()==entry['sha256']
  if dest.exists():assert dest.read_bytes()==data
  else:dest.write_bytes(data)
 if (legacy/'manifest.json').exists():assert LOAD(legacy/'manifest.json')==old
 else:(legacy/'manifest.json').write_text(json.dumps(old))
 legacy_out=drive('legacy-kb',B,legacy)
 b=LOAD(baseline/'report.json');v=LOAD(en/'report.json');j=LOAD(ja/'report.json')
 assert stripped(v)==stripped(b)==stripped(j)
 v['generated_at']=None;j['generated_at']=None;assert v==j
 assert sarif_stripped(LOAD(en/'report.sarif'))==LOAD(baseline/'report.sarif')
 assert LOAD(en/'report.sarif')==LOAD(ja/'report.sarif')
 for name in ['cbom.json','dependency-sbom.json']:
  assert LOAD(baseline/name)==LOAD(en/name)==LOAD(ja/name)==LOAD(oldkb/name)==LOAD(legacy_out/name)
 assert native(LOAD(en/'scan.inventory.v1.json'))==native(LOAD(baseline/'scan.inventory.v1.json'))
 # Human report bytes are unchanged apart from generated-at timestamps; no new
 # presentation/interaction is selected and prior browser evidence is not relabeled.
 human={}
 for locale,folder in [('en',en),('ja',ja)]:
  # Baseline JA must use the old binary as well; never compare different locales.
  prior=baseline if locale=='en' else drive('baseline099-ja',OLD,R/'knowledge','ja')
  human[locale]={}
  for name in ['report.html','report.rules.html','report.md']:
   def clean(path,folder):
    text=re.sub(r'20\d\d-\d\d-\d\d[T ][0-9:.]+(?:\+00:00|Z)?','<generated-at>',path.read_text())
    inventory=LOAD(folder/'scan.inventory.v1.json')
    for observation in inventory['observations']:
     text=text.replace(observation['id'],json.dumps(observation['occurrence_key'],sort_keys=True))
    return text
   assert clean(prior/name,prior)==clean(folder/name,folder),name
   human[locale][name]='unchanged after generated-at and native-validated run-bound observation IDs are normalized'
 for f in LOAD(legacy_out/'report.json')['findings']:
  assert all('remediation' not in a for a in f.get('recommended_actions',[]))
 for folder in [en,ja,oldkb,legacy_out]:
  for p in folder.iterdir():
   if p.is_file():assert 'TASK099_SECRET_CANARY' not in p.read_text()
  for run in LOAD(folder/'report.sarif')['runs']:
   for result in run['results']:assert 'fixes' not in result and 'artifactChanges' not in result
 # Reference metadata binds the same complete action at each occurrence in SARIF.
 records={r['id']:r for path in (R/'knowledge/curated').rglob('*.yml') for r in LOAD(path)}
 count=0
 for f,r in zip(v['findings'],LOAD(en/'report.sarif')['runs'][0]['results']):
  assert f.get('recommended_actions',[])==r['properties']['guidance']
  for a in f.get('recommended_actions',[]):
   if 'remediation' in a:
    count+=1;m=a['remediation'];assert m['reference_only'] is True
    recipe=records[m['recipe_id']];message=records[m['message_id']]
    assert recipe['body']['action_ref']==message['id']
    assert message['body']['action_id']==m['message_identity'] and message['body']['language']==m['language']=='en'
    assert all(records[id]['body']['kind']=='capability' for id in m['capability_refs'])
    assert all(records[e['source_ref']]['body']['kind']=='source' for e in m['evidence'])
    assert m['kind']==message['body']['fields']['remediation.kind']
    if m['kind'] in ['code','configuration']:
     assert m['applicability']=='conditional' and m['unresolved_conditions']
     assert m['prerequisites'] and m['cautions'] and m['validation']
     assert m['role']=='primary' and m['migration']['stage']=='after_upgrade'
     for example in a['code_examples']:
      for field in ['before','after','language']:assert example[field]==message['body']['fields']['example.'+field]

 assert count>0
 save('cli-acceptance-final1.json',dict(status='PASS',source=evidence_identity.source_identity(R),metadataActions=count,findings=len(v['findings']),human=human,checks=['whole legacy JSON values and SARIF messages/titles/locations','ENJA machine equality','actual099 binary and genuine pre-remediation HEAD KB','old-engine/new-KB retained semantics','full occurrence JSON/SARIF equality','no fixes/artifactChanges','CBOM/dependency/native identity/reference/assurance preservation','secret controls','unchanged human presentation']))
 print('PASS actual CLI compatibility and additive guidance')
if __name__=='__main__':main()
