"""Source-preserving metadata closure after independent technical approval."""
from pathlib import Path
import ast,hashlib,json,os,shutil,subprocess,sys
R=Path(__file__).resolve().parents[2];E=R/'tasks/100/evidence/20261207-projection-01'
sys.path.insert(0,str(R/'scripts'));import evidence_identity
SHA=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
LOAD=lambda p:json.loads(p.read_text())
source=evidence_identity.source_identity(R);checks=LOAD(E/'final-checks-final2.json');assert evidence_identity.same_source(source,checks['source'])
approval=LOAD(E/'independent-technical-completion-final1.json');assert approval['technicalCompletionApproved'] is True and evidence_identity.same_source(source,approval['source'])
base=LOAD(E/'baseline.json');task=(R/'tasks/100/task.yaml').read_text();assert 'status: done\n' in task
original=task.partition('\nexecution_record:')[0].replace('status: done\n','status: pending\n',1)
assert hashlib.sha256(original.encode()).hexdigest()==base['authorities']['tasks/100/task.yaml']
# Original acceptance/dependencies and all authority text are kept, not rewritten.
design=(R/'docs/user/roadmap/v6.1/REMEDIATION-DESIGN.md').read_text();a=design.index('\n## 2026-12-07 task100 machine guidance');b=design.index('\n## ',a+1)
assert hashlib.sha256((design[:a]+design[b:]).encode()).hexdigest()==base['authorities']['docs/user/roadmap/v6.1/REMEDIATION-DESIGN.md']
for name in ['REQUIREMENTS.md','MIGRATION-POLICY.md']:
 rel='docs/user/roadmap/v6.1/'+name;assert SHA(R/rel)==base['authorities'][rel]
cap=LOAD(E/'capture-final1.json')
for rel,h in cap['bindings'].items():
 if rel!='tasks/100/task.yaml':assert SHA(R/rel)==h,rel
for name in ['ROADMAP','TASKS','REMEDIATION-DESIGN']:
 for locale in ['', '.ja']:
  text=(R/f'docs/user/roadmap/v6.1/{name}{locale}.md').read_text()
  for token in ['100','101','102','../../../../tasks/100/RESULTS.md','../../../../tasks/100/REVIEW.md']:assert token in text
for locale in ['', '.ja']:
 text=(R/f'docs/user/REPORTS{locale}.md').read_text()
 for token in ['remediation','properties.guidance','properties.recommended_actions','help.text','fixes','artifactChanges','../../schemas/remediation-v1.schema.json']:assert token in text
assert subprocess.run(['git','diff','--check'],cwd=R,capture_output=True).returncode==0
for p in (R/'tasks/100').glob('*.py'):ast.parse(p.read_text())
# Only this task's new Python bytecode and positively identified empty q100
# initialization scratch are disposable; no cache/history/other task is removed.
cleanup=[];bytecode=R/'tasks/100/__pycache__'
if bytecode.is_dir() and not bytecode.is_symlink():
 assert all(p.is_file() and p.suffix=='.pyc' for p in bytecode.iterdir())
 shutil.rmtree(bytecode);cleanup.append(str(bytecode))
for p in Path('/private/var/tmp').glob('q100-*'):
 if p.is_dir() and not p.is_symlink() and not any(p.iterdir()):
  p.rmdir();cleanup.append(str(p))
paths=['tasks/100/task.yaml','tasks/100/PLAN.md','tasks/100/RESULTS.md','docs/architecture.md','docs/user/REPORTS.md','docs/user/REPORTS.ja.md','.agents/skills/verify-pqc-scan/features/detection.md']
paths += [f'docs/user/roadmap/v6.1/{name}{locale}.md' for name in ['ROADMAP','TASKS','REMEDIATION-DESIGN'] for locale in ['', '.ja']]
value=dict(status='PASS',source=source,technicalApprovalSha256=SHA(E/'independent-technical-completion-final1.json'),originalTaskRestoredSha256=hashlib.sha256(original.encode()).hexdigest(),authorityPreservation='Original task except status and appended execution record; original English design reconstructed byte-for-byte after removing additive scope note; requirements/policy untouched.',postExecutionDelta='Only task100 status/execution metadata and completion prose; executable/KB/rules/fixtures/required-check inputs unchanged. task_ids consumes unchanged id/depends_on. No required check waived.',documents={p:SHA(R/p) for p in paths},harnessHashes={str(p.relative_to(R)):SHA(p) for p in (R/'tasks/100').iterdir() if p.is_file() and p.suffix in ['.py','.rs']},retainedEvidenceBytes=sum(p.stat().st_size for p in E.rglob('*') if p.is_file()),freeBytes=shutil.disk_usage(R).free,cleanup=cleanup,dirty=subprocess.check_output(['git','status','--porcelain'],cwd=R).decode(),head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=R).decode().strip())
assert value['freeBytes']>5*1024**3 and value['retainedEvidenceBytes']<100*1024**2
with (E/'metadata-closeout-final1.json').open('x') as f:json.dump(value,f,indent=2);f.write('\n')
index={str(p.relative_to(E)):SHA(p) for p in E.rglob('*') if p.is_file() and p.name not in ['evidence-index-final1.json','independent-terminal-final1.json']}
with (E/'evidence-index-final1.json').open('x') as f:json.dump(dict(files=index,source=source,excluded='Self and future terminal record avoid cycles; task/document hashes are in metadata-closeout.'),f,indent=2);f.write('\n')
print('PASS metadata preservation and evidence index',len(index))
