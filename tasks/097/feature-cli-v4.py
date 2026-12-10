"""Feature-specific actual CLI startup/KB/help checks; never probe a network peer."""
from pathlib import Path
import datetime,hashlib,json,subprocess,sys
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/097/evidence/20261207-signatures-01'
sys.path.insert(0,str(ROOT/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
source=evidence_identity.source_identity(ROOT);commands=[]
for config in ['tls','ssh','kex','combined']:
 binary=ROOT/'target/task092-features'/config/'debug/pqc-scan'
 variants=[['kb','info'],['kb','validate',str(ROOT/'knowledge'),'--publishable'],['probe','tls' if config=='tls' else 'ssh-kex' if config=='kex' else 'ssh','--help']]
 if config=='combined':variants += [['probe','tls','--help'],['probe','--help']]
 for i,args in enumerate(variants):
  before=sha(binary);argv=[str(binary),*args];started=datetime.datetime.now(datetime.timezone.utc).isoformat()
  r=subprocess.run(argv,cwd=ROOT,capture_output=True,text=True,timeout=90)
  log=OUT/f'feature-{config}-{i}-v4.log';assert not log.exists();log.write_text(r.stdout+'\nSTDERR:\n'+r.stderr)
  commands.append(dict(configuration=config,command=argv,startedAt=started,exit=r.returncode,binaryBefore=before,binaryAfter=sha(binary),log=log.name,logSha256=sha(log)))
  (OUT/'feature-cli-v4-progress.json').write_text(json.dumps(dict(source=source,complete=False,commands=commands),indent=2)+'\n')
  assert r.returncode==0 and before==sha(binary)
  if args==['kb','info']:
   info=json.loads(r.stdout);assert info['structural_validation']=='passed' and info['publication_admission']=='verified' and info['records']['verified']==3651
assert evidence_identity.same_source(source,evidence_identity.source_identity(ROOT))
with (OUT/'feature-cli-v4.json').open('x') as f:json.dump(dict(source=source,complete=True,commands=commands),f,indent=2);f.write('\n')
print('PASS',len(commands),'feature CLI commands')
