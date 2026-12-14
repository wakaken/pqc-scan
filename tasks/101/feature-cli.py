"""Drive immutable production builds through the fixed owned static report fixture."""
from pathlib import Path
import hashlib,json,subprocess,sys,os,datetime
R=Path(__file__).resolve().parents[2];E=R/'tasks/101/evidence/20261208-guidance-01'
sys.path.insert(0,str(R/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
source=evidence_identity.source_identity(R); baseline=None; records=[]
for config in ['all','tls','ssh','kex','combined']:
 cache=R/('target/task095-clarity-builds' if config=='all' else 'target/task092-features')/config
 receipt=json.loads((E/(config+'-build-final5.json')).read_text());assert receipt['exit']==0 and receipt['contentUnchanged']
 binary=cache/'debug/pqc-scan';assert sha(binary)==receipt['binaryAfter']
 frozen=R/('target/task101-binaries/final5-'+config+'-build');frozen.write_bytes(binary.read_bytes());frozen.chmod(0o555)
 dest=E/'reports'/('focused-final5-'+config)
 args=[str(frozen),'scan',str(E/'focused-inputs'),'--rules-dir',str(R/'rules'),'--kb-dir',str(R/'knowledge'),'--format','all','--inventory-json','--repository-scope','owned-static','--lang','en','--out-dir',str(dest)]
 result=subprocess.run(args,cwd=R,env=dict(os.environ,XDG_CACHE_HOME=str(R/'target/task101-knowledge-cache')),capture_output=True,text=True,timeout=180)
 assert result.returncode==0,(config,result.stderr)
 checks=[]
 for filename in ['report.json','report.sarif','cbom.json','dependency-sbom.json']:
  a=json.loads((E/'reports/focused-final5-en'/filename).read_text());b=json.loads((dest/filename).read_text())
  if filename=='report.json':a['generated_at']=b['generated_at']=None
  assert a==b,(config,filename);checks.append(filename)
 def native(p):
  v=json.loads(p.read_text());ids={o['id']:o['occurrence_key'] for o in v['observations']}
  def visit(x):
   if isinstance(x,str):return ids.get(x,x)
   if isinstance(x,list):return [visit(i) for i in x]
   if isinstance(x,dict):return {k:visit(i) for k,i in x.items()}
   return x
  v=visit(v);v['run'].pop('id');v['run'].pop('generated_at');return v
 assert native(dest/'scan.inventory.v1.json')==native(E/'reports/focused-final5-en/scan.inventory.v1.json')
 assert evidence_identity.same_source(source,evidence_identity.source_identity(R))
 records.append(dict(configuration=config,buildReceipt=config+'-build-final5.json',binary=str(frozen),binarySha256=sha(frozen),command=args,cwd=str(R),environment={'XDG_CACHE_HOME':str(R/'target/task101-knowledge-cache')},exit=result.returncode,stdout=result.stdout,stderr=result.stderr,source=source,checks=checks+['normalized native all facts/references'],outputs={p.name:sha(p) for p in dest.iterdir() if p.is_file()}))
 print(config,'PASS',flush=True)
with (E/'feature-cli-final5.json').open('x') as f:json.dump(records,f,indent=2);f.write('\n')
