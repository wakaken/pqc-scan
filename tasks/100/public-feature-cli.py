"""Isolated feature-cache binaries must preserve the actual default scan exports."""
from pathlib import Path
import hashlib,importlib.util,json,subprocess,sys
R=Path(__file__).resolve().parents[2];E=R/'tasks/100/evidence/20261208-public-guidance-01/final-build'
spec=importlib.util.spec_from_file_location('cli100',R/'tasks/100/public-cli-check.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
rows=[];baseline=E/'cli/en'
for config,cache,names in [
 ('all',R/'target/task095-clarity-builds/all',['tls','ssh','ssh-kex']),
 ('tls',R/'target/task092-features/tls',['tls']),
 ('ssh',R/'target/task092-features/ssh',['ssh']),
 ('kex',R/'target/task092-features/kex',['ssh-kex']),
 ('combined',R/'target/task092-features/combined',['tls','ssh','ssh-kex']),
]:
 binary=cache/'debug/pqc-scan';before=m.SHA(binary)
 help_commands=[]
 for name in names:
  args=[str(binary),'probe',name,'--help'];p=subprocess.run(args,cwd=R,capture_output=True,text=True,timeout=30)
  assert p.returncode==0,(config,name,p.stderr)
  help_commands.append(dict(command=args,exit=p.returncode,stdout=p.stdout,stderr=p.stderr))
 out=m.drive('feature-'+config,binary,R/'knowledge')
 assert m.stripped(m.LOAD(out/'report.json'))==m.stripped(m.LOAD(baseline/'report.json'))
 left=m.LOAD(out/'report.json');right=m.LOAD(baseline/'report.json');left['generated_at']=None;right['generated_at']=None;assert left==right
 for name in ['report.sarif','cbom.json','dependency-sbom.json']:assert m.LOAD(out/name)==m.LOAD(baseline/name)
 assert m.native(m.LOAD(out/'scan.inventory.v1.json'))==m.native(m.LOAD(baseline/'scan.inventory.v1.json'))
 assert before==m.SHA(binary)
 rows.append(dict(configuration=config,binary=str(binary),binaryBefore=before,binaryAfter=m.SHA(binary),helpCommands=help_commands,reportReceipt='cli-feature-'+config+'.json',checks='All actions/metadata, SARIF, CBOM/dependencies and normalized run-bound native references equal the default build.'))
 print('PASS feature CLI',config,flush=True)
m.save('feature-cli-public6.json',dict(status='PASS',source=m.evidence_identity.source_identity(R),configurations=rows))
