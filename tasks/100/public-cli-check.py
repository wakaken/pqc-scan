"""Drive only the owned static inputs; never execute inspected source or KB text."""
from pathlib import Path
import datetime,hashlib,json,re,subprocess,sys,os
R=Path(__file__).resolve().parents[2];E=R/'tasks/100/evidence/20261208-public-guidance-01/final-build'
sys.path.insert(0,str(R/'scripts'));import evidence_identity
SHA=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
LOAD=lambda p:json.loads(p.read_text())
INPUT=R/'tasks/099/evidence/20261207-middleware-01/cli/inputs'
OLD=R/'target/task100-binaries/final1-default'
B=R/'target/task100-binaries/public6-build-default'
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
 argv=[str(binary),'scan',str(INPUT),'--rules-dir',str(R/'rules'),'--kb-dir',str(kb),'--format','all','--inventory-json','--repository-scope','owned-static','--lang',locale,'--out-dir',str(dest)]
 start=datetime.datetime.now(datetime.timezone.utc).isoformat()
 result=subprocess.run(argv,cwd=R,env=dict(os.environ,XDG_CACHE_HOME=str(R/'target/task100-knowledge-cache-public6')),capture_output=True,text=True,timeout=180)
 save('cli-'+name+'.json',dict(cacheRoot=str(R/'target/task100-knowledge-cache-public6'),command=argv,startedAt=start,finishedAt=datetime.datetime.now(datetime.timezone.utc).isoformat(),source=source,sourceUnchanged=evidence_identity.same_source(source,evidence_identity.source_identity(R)),binaryBefore=bh,binaryAfter=SHA(binary),kbManifestSha256=SHA(kb/'manifest.json'),inputHashes={str(p.relative_to(INPUT)):SHA(p) for p in INPUT.rglob('*') if p.is_file()},ruleHashes={str(p.relative_to(R/'rules')):SHA(p) for p in (R/'rules').rglob('*.yml')},exit=result.returncode,stdout=result.stdout,stderr=result.stderr,files={p.name:SHA(p) for p in dest.iterdir() if p.is_file()}))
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
 assert SHA(OLD)=='0a48085161e9cd9b5f261663ff90607ca2e70c9796db89388a04e6c75ca4dfdc'
 baseline=drive('baseline100',OLD,R/'knowledge')
 en=drive('en',B,R/'knowledge');ja=drive('ja',B,R/'knowledge','ja')
 assert stripped(LOAD(en/'report.json'))==stripped(LOAD(baseline/'report.json'))
 assert sarif_stripped(LOAD(en/'report.sarif'))==sarif_stripped(LOAD(baseline/'report.sarif'))
 assert stripped(LOAD(en/'report.json'))==stripped(LOAD(ja/'report.json'))
 left=LOAD(en/'report.json');right=LOAD(ja/'report.json');left['generated_at']=None;right['generated_at']=None;assert left==right
 assert LOAD(en/'report.sarif')==LOAD(ja/'report.sarif')
 for name in ['cbom.json','dependency-sbom.json']:
  assert LOAD(baseline/name)==LOAD(en/name)==LOAD(ja/name)
 assert native(LOAD(en/'scan.inventory.v1.json'))==native(LOAD(baseline/'scan.inventory.v1.json'))
 pattern=re.compile(r'(?i)task[0-9]{3}|tasks/[0-9]{3}/|\b(?:cap|src|guidance|action):[A-Za-z0-9_.:-]+')
 counts={}
 for locale,folder in [('en',en),('ja',ja)]:
  for name in ['report.json','report.sarif','report.html','report.rules.html','report.md','scan.knowledge.v2.json','cbom.json','dependency-sbom.json','scan.inventory.v1.json']:
   text=(folder/name).read_text();assert not pattern.search(text),(locale,name,pattern.search(text).group())
   counts[locale+'/'+name]=0
  receipt=LOAD(folder/'scan.knowledge.v2.json');assert receipt['schema_version']==2
  for name,artifact in receipt['artifacts']['files'].items():assert SHA(folder/name)==artifact['sha256']
 save('actual-cli-public6.json',dict(status='PASS',source=evidence_identity.source_identity(R),binarySha256=SHA(B),baselineBinarySha256=SHA(OLD),checks=['Canonical report fields and SARIF message/title retained','CBOM/dependency and normalized native Finding/asset links unchanged','EN/JA canonical metadata equal','No task IDs/internal graph prefixes in all 9 public artifacts','Knowledge artifact hashes exact'],internalIdCounts=counts))
 print('PASS public CLI, EN/JA, legacy fields and internal-ID audit',flush=True)
if __name__=='__main__':main()
