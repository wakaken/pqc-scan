"""Bind final prose/status and immutable evidence to independently approved executable source."""
from pathlib import Path
import datetime,hashlib,json,sys,shutil,subprocess
R=Path(__file__).resolve().parents[2];E=R/'tasks/101/evidence/20261208-guidance-01'
sys.path.insert(0,str(R/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
def save(n,v):
 if (E/n).exists(): return
 with (E/n).open('x') as f:json.dump(v,f,indent=2,ensure_ascii=False);f.write('\n')
source=evidence_identity.source_identity(R);capture=json.loads((E/'capture-final5.json').read_text());assert evidence_identity.same_source(source,capture['source'])
changed=[p for p,h in capture['bindings'].items() if sha(R/p)!=h];assert changed==['tasks/101/task.yaml'],changed
import yaml
old=yaml.safe_load((R/'target/task101-final-final5/tasks/101/task.yaml').read_text());current=yaml.safe_load((R/'tasks/101/task.yaml').read_text());assert current['status']=='done';assert {k:v for k,v in old.items() if k!='status'}=={k:v for k,v in current.items() if k not in ['status','completion_record']}
# The task-ID integration test consumes only id/depends_on. Those fields and all other task definitions remain bound.
assert old['id']==current['id'] and old['depends_on']==current['depends_on']
P=R/'target/task100-public-final-public6';files=[]
for scope in source['scopes']:
 p=P/scope
 files += [q.relative_to(P) for q in ([p] if p.is_file() else p.rglob('*')) if q.is_file()]
expected={'crates/pqc_scan_cli/tests/audit_remediation.rs','crates/pqc_scan_report/tests/compact.rs','crates/pqc_scan_report/tests/migration-navigation.test.cjs','crates/pqc_scan_report/src/compact.css','crates/pqc_scan_report/src/compact.rs','crates/pqc_scan_report/src/markdown_report.rs','crates/pqc_scan_report/src/grouping.rs','crates/pqc_scan_report/src/compact.js','crates/pqc_scan_report/src/lib.rs','crates/pqc_scan_report/src/deduplicated.rs','crates/pqc_scan_report/src/remediation.rs'}
diff={str(p) for p in files if sha(R/p)!=sha(P/p)};assert diff==expected,diff
nav=R/'crates/pqc_scan_report/tests/migration-navigation.test.cjs'
terminal=json.loads((R/'tasks/100/evidence/20261208-pre101-navigation-01/independent-terminal.json').read_text())
# Retain task100's own final records exactly.
for name,key in [('task.yaml','taskYamlSha256'),('RESULTS.md','resultsSha256'),('REVIEW.md','reviewSha256')]:assert sha(R/'tasks/100'/name)==terminal['metadataBindings'][key]
save('preservation-final5.json',dict(source=source,public6ComparedFiles=len(files),changedComparedWithPublic6=sorted(diff),unchangedPublic6Files=len(files)-len(diff),task100MetadataUnchanged=True,pre101NavigationSha256=sha(nav),task101OnlyNewProductFiles=['crates/pqc_scan_report/src/guidance_view.rs','crates/pqc_scan_report/tests/guidance_ui.rs'],meaning='Public6 plus independently approved pre101 navigation fixture correction is the incoming baseline. Only task101 scoped report/test edits were made; no detector, KB, rule, schema, manifest or other runtime changes. Task100 historical records are unchanged.'))
# Snapshot the live server log without freezing its continued operation.
if not (E/'server-final-snapshot.log').exists(): (E/'server-final-snapshot.log').write_bytes((E/'server.log').read_bytes())
excluded={'server.log','evidence-index.json','final-closeout.json','independent-terminal.json','independent-terminal.md'}
index={str(p.relative_to(E)):dict(bytes=p.stat().st_size,sha256=sha(p)) for p in sorted(E.rglob('*')) if p.is_file() and str(p.relative_to(E)) not in excluded}
save('evidence-index.json',dict(source=source,files=index,excluded=sorted(excluded),reason='Index/self and terminal records bind separately to avoid recursive hashes; active server log remains mutable, immutable snapshot included.'))
docs=['tasks/101/task.yaml','tasks/101/RESULTS.md','tasks/101/REVIEW.md','docs/architecture.md','docs/user/REPORTS.md','docs/user/REPORTS.ja.md','.agents/skills/verify-pqc-scan/features/html-report.md']+[f'docs/user/roadmap/v6.1/{stem}{suffix}.md' for stem in ['REQUIREMENTS','REMEDIATION-DESIGN','ROADMAP','TASKS'] for suffix in ['', '.ja']]
check=subprocess.run(['git','diff','--check'],cwd=R,capture_output=True,text=True);assert check.returncode==0
retained=sum(p.stat().st_size for p in E.rglob('*') if p.is_file());free=shutil.disk_usage(R).free;assert retained<100*1024**2 and free>5*1024**3
save('final-closeout.json',dict(date=datetime.datetime.now(datetime.timezone.utc).isoformat(),source=source,metadataBindings={p:sha(R/p) for p in docs},evidenceIndexSha256=sha(E/'evidence-index.json'),technicalApprovalSha256=sha(E/'independent-final5.json'),changedSnapshotBindings=changed,bindingApplicability='Only task101 status/completion metadata differs; all original fields except status retained. Task-ID test consumes unchanged id/depends_on. All executable/frozen test inputs unchanged.',retainedEvidenceBytes=retained,freeBytes=free,budgetBytes=100*1024**2,gitDiffCheck=dict(command=['git','diff','--check'],exit=check.returncode,stdout=check.stdout,stderr=check.stderr),pythonSyntax='python3 -m py_compile task-owned helper scripts exit0; generated task101 __pycache__ disposable files removed',server='127.0.0.1:62210 report-only, kept for user tab; live log excluded from index',noPublication=True))
print('Final closeout',source['snapshot'],retained,free,flush=True)
