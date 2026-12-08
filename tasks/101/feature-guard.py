"""Resolve independent evidence concern with explicit before/after guarded replays."""
from pathlib import Path
import hashlib,json,subprocess,sys,os,tempfile,shutil,datetime
R=Path(__file__).resolve().parents[2];E=R/'tasks/101/evidence/20261208-guidance-01';sys.path.insert(0,str(R/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();source=evidence_identity.source_identity(R);rows=[]
for config in ['all','tls','ssh','kex','combined']:
 binary=R/('target/task101-binaries/final5-'+config+'-build');before=sha(binary);build=json.loads((E/(config+'-build-final5.json')).read_text());assert before==build['binaryAfter']
 temp=Path(tempfile.mkdtemp(prefix='q101-feature-guard-',dir='/private/var/tmp'));dest=temp/'report'
 args=[str(binary),'scan',str(E/'focused-inputs'),'--rules-dir',str(R/'rules'),'--kb-dir',str(R/'knowledge'),'--format','all','--inventory-json','--repository-scope','owned-static','--lang','en','--out-dir',str(dest)]
 start=datetime.datetime.now(datetime.timezone.utc).isoformat();result=subprocess.run(args,cwd=R,env=dict(os.environ,XDG_CACHE_HOME=str(R/'target/task101-knowledge-cache')),capture_output=True,text=True,timeout=180);after=sha(binary);assert result.returncode==0 and before==after
 comparisons={}
 for filename in ['report.json','report.sarif','cbom.json','dependency-sbom.json']:
  a=json.loads((E/f'reports/focused-final5-{config}'/filename).read_text());b=json.loads((dest/filename).read_text())
  if filename=='report.json':a['generated_at']=b['generated_at']=None
  assert a==b,filename;comparisons[filename]='exact except report generated_at'
 assert evidence_identity.same_source(source,evidence_identity.source_identity(R))
 rows.append(dict(configuration=config,startedAt=start,command=args,cwd=str(R),environment={'XDG_CACHE_HOME':str(R/'target/task101-knowledge-cache')},binaryBefore=before,binaryAfter=after,buildReceipt=config+'-build-final5.json',exit=result.returncode,stdout=result.stdout,stderr=result.stderr,outputHashes={p.name:sha(p) for p in dest.iterdir() if p.is_file()},comparisons=comparisons,cleanup='Only this newly created run-owned temporary directory removed after process exit and receipt data secured'))
 shutil.rmtree(temp);print(config,'guarded PASS',flush=True)
with (E/'feature-cli-binary-guard-final5.json').open('x') as f:json.dump(dict(source=source,rows=rows),f,indent=2);f.write('\n')
