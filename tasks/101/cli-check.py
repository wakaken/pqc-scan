"""Fixed static CLI journey for owned fixtures; no inspected code is executed."""
from pathlib import Path
import datetime,hashlib,json,os,shutil,subprocess,sys
R=Path(__file__).resolve().parents[2]; E=R/'tasks/101/evidence/20261208-guidance-01'
sys.path.insert(0,str(R/'scripts'));import evidence_identity
SHA=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
def save(name,value):
 with (E/name).open('x') as f:json.dump(value,f,indent=2,ensure_ascii=False);f.write('\n')
def inputs():
 dest=E/'inputs';dest.mkdir(exist_ok=False)
 origins={}
 for family,source in [
  ('java-node','tasks/095/evidence/20261206-examples-01/cli-v3/inputs'),
  ('go-rust','tasks/096/evidence/20261207-tls-01/cli-v2/inputs'),
  ('python-dotnet','tasks/097/evidence/20261207-signatures-01/cli/inputs'),
  ('openssl-ruby','tasks/098/evidence/20261207-openssl-01/cli/inputs'),
  ('middleware','tasks/099/evidence/20261207-middleware-01/cli/inputs')]:
  original=R/source;assert original.is_dir()
  for p in sorted(original.rglob('*')):
   if p.is_file():
    assert not p.is_symlink() and p.stat().st_size<1024**2
    q=dest/family/p.relative_to(original);q.parent.mkdir(parents=True,exist_ok=True);q.write_bytes(p.read_bytes())
    origins[str(q.relative_to(dest))]={'original':str(p.relative_to(R)),'sha256':SHA(p)}
 # New synthetic source context: never executed; tests privacy and no-recipe strategy.
 q=dest/'unknown/custom.php';q.parent.mkdir();q.write_text("<?php\n// password = 'SOURCE101_CANARY'\nopenssl_sign($data, $sig, $key, OPENSSL_ALGO_SHA256);\n")
 origins[str(q.relative_to(dest))]={'original':'new task101 synthetic static fixture','sha256':SHA(q)}
 save('input-bindings.json',origins)
def drive(name,binary,lang):
 before=evidence_identity.source_identity(R);bh=SHA(binary);dest=E/'reports'/name
 input_root=E/('focused-inputs' if name.startswith('focused-') else 'inputs')
 argv=[str(binary),'scan',str(input_root),'--rules-dir',str(R/'rules'),'--kb-dir',str(R/'knowledge'),'--format','all','--inventory-json','--repository-scope','owned-static','--lang',lang,'--out-dir',str(dest)]
 start=datetime.datetime.now(datetime.timezone.utc).isoformat()
 result=subprocess.run(argv,cwd=R,env=dict(os.environ,XDG_CACHE_HOME=str(R/'target/task101-knowledge-cache')),capture_output=True,text=True,timeout=180)
 after=evidence_identity.source_identity(R)
 save('cli-'+name+'.json',dict(command=argv,cwd=str(R),sourceBefore=before,sourceAfter=after,sourceUnchanged=evidence_identity.same_source(before,after),startedAt=start,finishedAt=datetime.datetime.now(datetime.timezone.utc).isoformat(),binaryBefore=bh,binaryAfter=SHA(binary),kbManifestSha256=SHA(R/'knowledge/manifest.json'),ruleHashes={str(p.relative_to(R/'rules')):SHA(p) for p in (R/'rules').rglob('*.yml')},inputHashes={str(p.relative_to(input_root)):SHA(p) for p in input_root.rglob('*') if p.is_file()},cacheRoot=str(R/'target/task101-knowledge-cache'),exit=result.returncode,stdout=result.stdout,stderr=result.stderr,files={p.name:SHA(p) for p in dest.iterdir() if p.is_file()}))
 assert result.returncode==0 and SHA(binary)==bh and evidence_identity.same_source(before,after)
 print(name,'PASS',bh,flush=True)
def compare(prefix=""):
 global LOAD_PREFIX
 LOAD_PREFIX=prefix
 load=lambda folder,name:json.loads((E/'reports'/('focused-baseline100' if prefix=='focused-final5-' and folder=='baseline100' else prefix+folder)/name).read_text())
 baseline=load('baseline100','report.json');en=load('en','report.json');ja=load('ja','report.json')
 for value in [baseline,en,ja]:value['generated_at']=None
 assert baseline==en==ja
 for name in ['report.sarif','cbom.json','dependency-sbom.json']:
  assert load('baseline100',name)==load('en',name)==load('ja',name)
 # Native run and observation IDs include the collection identity; normalize
 # observation references by occurrence key, retaining every other field.
 def native(v):
  ids={o['id']:o['occurrence_key'] for o in v['observations']}
  def visit(x):
   if isinstance(x,str):return ids.get(x,x)
   if isinstance(x,list):return [visit(i) for i in x]
   if isinstance(x,dict):return {k:visit(i) for k,i in x.items()}
   return x
  v=visit(v);v['run'].pop('id');v['run'].pop('generated_at');return v
 assert native(load('baseline100','scan.inventory.v1.json'))==native(load('en','scan.inventory.v1.json'))==native(load('ja','scan.inventory.v1.json'))
 examples={a['action_id']:a['code_examples'] for f in en['findings'] for a in f.get('recommended_actions',[]) if a.get('code_examples')}
 assert len(examples)>=21,(len(examples),examples.keys())
 for lang in ['en','ja']:
  html=(E/'reports'/(prefix+lang)/'report.html').read_text();md=(E/'reports'/(prefix+lang)/'report.md').read_text()
  assert 'SOURCE101_CANARY' not in html+md
  for key in ['cap:task','src:task','guidance:','action:reference','tasks/099/']:
   assert key not in html+md,key
 save(prefix+'cli-comparison.json',dict(status='PASS',source=evidence_identity.source_identity(R),checks=['Exact canonical JSON except generated_at','Exact SARIF/CBOM/dependency exports','Normalized native references and all remaining facts unchanged','EN/JA code text unchanged; no secret canary/private IDs in guidance'],concreteActions=sorted(examples),exampleCount=len(examples)))
 print('CLI compatibility PASS',len(examples),flush=True)
if __name__=='__main__':
 if sys.argv[1]=='inputs':inputs()
 elif sys.argv[1]=='compare':compare(sys.argv[2] if len(sys.argv)>2 else '')
 else:drive(sys.argv[1],Path(sys.argv[2]).resolve(),sys.argv[3])
