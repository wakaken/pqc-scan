"""Fixed read-only report/tool verification against actual retained artifacts."""
from pathlib import Path
import datetime,hashlib,json,subprocess,sys
R=Path(__file__).resolve().parents[2];E=R/'tasks/100/evidence/20261207-projection-01'
sys.path.insert(0,str(R/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
source=evidence_identity.source_identity(R);rows=[]
helper=R/'target/task100-schema-check';before=sha(helper)
assert before==json.loads((E/'schema-helper-build1.json').read_text())['binarySha256']
for name,args in [
 ('schemas-actual-cli',[str(helper),str(R/'schemas/remediation-v1.schema.json'),str(R/'crates/pqc_scan_report/tests/schema/sarif-schema-2.1.0.json'),str(E/'cli')]),
 ('compact-node',['node','--test','shell/compact-report.test.cjs']),
 ('doctor',['python3','.agents/skills/verify-pqc-scan/scripts/verify.py','doctor','--binary',str(R/'target/task100-binaries/final1-default')]),
]:
 start=datetime.datetime.now(datetime.timezone.utc).isoformat();result=subprocess.run(args,cwd=R,capture_output=True,text=True,timeout=180)
 log=E/(name+'-final2.log')
 with log.open('x') as f:f.write(result.stdout+'\nSTDERR:\n'+result.stderr)
 rows.append(dict(command=args,exit=result.returncode,startedAt=start,log=log.name,logSha256=sha(log)))
 assert result.returncode==0,(name,result.stderr)
 print('PASS',name,flush=True)
assert sha(helper)==before and evidence_identity.same_source(source,evidence_identity.source_identity(R))
with (E/'extra-checks-final2.json').open('x') as f:
 json.dump(dict(status='PASS',source=source,commands=rows,helperBefore=before,helperAfter=sha(helper),schemas={str(p.relative_to(R)):sha(p) for p in [R/'schemas/remediation-v1.schema.json',R/'crates/pqc_scan_report/tests/schema/sarif-schema-2.1.0.json']}),f,indent=2);f.write('\n')
