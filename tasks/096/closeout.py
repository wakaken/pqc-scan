from pathlib import Path
import hashlib,json,tarfile,datetime,sys,re
R=Path(__file__).resolve().parents[2];E=R/'tasks/096/evidence/20261207-tls-01';sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
sys.path.insert(0,str(R/'scripts'));import evidence_identity
source=evidence_identity.source_identity(R);assert source==json.loads((E/'capture-v4.json').read_text())['source']
assert (R/'tasks/096/REVIEW.md').exists()
# Only the newly copied, archived comparison binary is a disposable duplicate.
a=json.loads((E/'baseline-binary-archive.json').read_text());raw=Path(a['raw']);archive=Path(a['archive'])
assert raw==R/'target/task096-binaries/baseline-all' and sha(raw)==a['rawSha256'] and sha(archive)==a['archiveSha256']
with tarfile.open(archive,'r:gz') as t:
 m=[m for m in t.getmembers() if m.isfile()];assert len(m)==1
 assert hashlib.sha256(t.extractfile(m[0]).read()).hexdigest()==a['rawSha256']
size=raw.stat().st_size;raw.unlink()
(E/'cleanup-final.json').write_text(json.dumps(dict(removed=str(raw),bytes=size,archivedExactSha256=a['rawSha256'],archive=str(archive),archiveSha256=a['archiveSha256'],scope='Only new task096 redundant raw comparison copy; no historical output or shared cache removed.'),indent=2)+'\n')
p=R/'tasks/096/task.yaml';s=p.read_text();assert s.count('status: in-progress')==1;s=s.replace('status: in-progress','status: done',1)
s+='''\ncompletion_record:
  date: '2026-12-07'
  scope: C05 Go crypto/tls and C06 Rust rustls only
  source_revision: 1b97b179c39f4e4409e7799c5dc321e0da249717
  dirty_product_snapshot: c6feea3d50983d70b9b1ec8298e3e87061fc628c75aa1421d870049c8a4196dd
  results: tasks/096/RESULTS.md
  independent_review: tasks/096/REVIEW.md
  evidence: tasks/096/evidence/20261207-tls-01/
  verification_boundary: Full v2 workspace coverage is independently reused only for unaffected paths with fresh final v4 affected checks; original-checkout historical task_ids failure remains recorded separately.
  preservation: Original criteria, dependencies and planning record retained; no task097 onward, commit, push, merge or publication.
'''
p.write_text(s)
notes={
'ROADMAP.md':'''## 2026-12-07 task096 TLS references

[Task096 results](../../../../tasks/096/RESULTS.md) and its [independent review](../../../../tasks/096/REVIEW.md) record completion of C05 Go crypto/tls and C06 rustls for the fixed, authenticated dedicated-peer environments. Required version/provider/features and classical fallback remain explicit. This completes only096;097 onward remain unstarted. The dated095 readiness statement below remains historical, and task YAML owns current status.

''',
'ROADMAP.ja.md':'''## 2026-12-07 096のTLS参考例

[096の結果](../../../../tasks/096/RESULTS.md)と[独立評価](../../../../tasks/096/REVIEW.md)に、固定した専用環境で相手を認証して実行したC05 Go crypto/tls・C06 rustlsの完了を記録しました。必要な版・provider・featureと古典方式へのfallbackを明記しています。今回の完了は096のみで、097以降は未着手です。以下の095後の達成状況は当時の記録として保持し、現在の状態はtask.yamlを正本とします。

'''}
for name,note in notes.items():
 p=R/'docs/user/roadmap/v6.1'/name;s=p.read_text();needle='## 2026-12-06';i=s.index(needle);p.write_text(s[:i]+note+s[i:])
p=R/'tasks/096/RESULTS.md';s=p.read_text().replace('Task status\nmust remain in-progress until those receipts allow closure.','The task is complete within the recorded verification boundary; final metadata\nreconciliation remains bound by the independent closure receipt.');p.write_text(s)
assert evidence_identity.source_identity(R)==source
old=(E/'before-task.yaml').read_text();new=(R/'tasks/096/task.yaml').read_text().split('\ncompletion_record:')[0];assert old.replace('status: pending','status: done')==new
frozen=json.loads((E/'task-definitions-before-final-records.json').read_text())['definitions'];assert all(sha(R/k)==v for k,v in frozen.items() if k!='tasks/096/task.yaml')
paths=['tasks/096/task.yaml','tasks/096/RESULTS.md','tasks/096/REVIEW.md','docs/user/roadmap/v6.1/ROADMAP.md','docs/user/roadmap/v6.1/ROADMAP.ja.md']
missing=[]
for k in paths:
 p=R/k
 for link in re.findall(r'\]\(([^)]+)\)',p.read_text()):
  link=link.split('#')[0]
  if link and not re.match(r'https?://',link) and not (p.parent/link).exists():missing.append([k,link])
assert not missing
(E/'closeout-record-bindings.json').write_text(json.dumps(dict(source=source,records={k:sha(R/k) for k in paths},non096TaskDefinitionsUnchanged=True,original096CriteriaAndPlanningPreserved=True,missingLinks=missing,retainedEvidenceBytes=sum(p.stat().st_size for root in [E,R/'target/task096-binaries'] for p in root.rglob('*') if p.is_file()),scope='Author metadata reconciliation; independent final reconciliation is required separately.'),indent=2)+'\n')
print('Task096 status/paired roadmap/records updated; product unchanged. Independent final reconciliation pending.')
