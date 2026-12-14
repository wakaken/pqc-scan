"""Record only task097 completion after independent technical PASS."""
from pathlib import Path
import hashlib,json,re,shutil,sys
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/097/evidence/20261207-signatures-01'
sys.path.insert(0,str(ROOT/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
source=evidence_identity.source_identity(ROOT);assert source==json.loads((OUT/'capture-v3.json').read_text())['source']
technical=OUT/'independent-technical-final-v3.json';assert sha(technical)=='d54c5e173ed6e53880c25fb488965077d3b6327a5c614045d0d67e0c01eeff1d'
review=ROOT/'tasks/097/REVIEW.md';review_before=sha(review);assert review_before=='108804313f04c195e2e52bfe673bb45d0dc1eca703dc0341c81b317ab4b48b0c'
index=OUT/'validation-index.json';assert sha(index)=='1741d5dc75726002fde7b3e2dee0b95310e60954eaaa30758ae8d8f3dedb5ac3'
task=ROOT/'tasks/097/task.yaml';original=(ROOT/'target/task096-final-v4/tasks/097/task.yaml').read_text();current=task.read_text();assert current.replace('status: in-progress','status: pending',1)==original
completion='''\ncompletion_record:
  date: '2026-12-07'
  scope: C07 Python cryptography and C08 built-in C# .NET only
  source_head: 1b97b179c39f4e4409e7799c5dc321e0da249717
  product_snapshot: 3bb5d4a1028721ee61965016b3dde6c1089c1fca7b7f09c4f1ec30298c88e042
  results: tasks/097/RESULTS.md
  independent_review: tasks/097/REVIEW.md
  technical_assessment: tasks/097/evidence/20261207-signatures-01/independent-technical-final-v3.json
  final_record_reconciliation: tasks/097/evidence/20261207-signatures-01/independent-post-record-v3.json
  validation_index: tasks/097/evidence/20261207-signatures-01/validation-index.json
  verification_boundary: Final selected-source v3 all-feature full checks and affected default checks; independently approved limited reuse of v2 full default. Original-root historical task_ids failure remains recorded.
  publication: No commit, push, merge or publication performed.
'''
task.write_text(current.replace('status: in-progress','status: done',1)+completion)
results=ROOT/'tasks/097/RESULTS.md';s=results.read_text();a=s.index('Status:');b=s.index('\nOnly task097 is owned;',a);s=s[:a]+'''Status: **done** for C07 and C08 within the verification boundary below.
Independent implementation-correctness and test-adequacy assessment: **PASS**.
Final metadata is separately bound by the post-record reconciliation receipt.'''+s[b:]
a=s.index('## Independent final closure');s=s[:a]+'''## Independent final closure

[Final technical assessment](evidence/20261207-signatures-01/independent-technical-final-v3.json)
**PASS** and [REVIEW.md](REVIEW.md) confirm implementation correctness, test adequacy,
source/evidence applicability, admission and preservation without technical blockers.
The reviewer checked the source, actual outputs and browser observation bindings;
independent visual/browser replay is not claimed.

[Post-record reconciliation](evidence/20261207-signatures-01/independent-post-record-v3.json)
binds final task status, results, paired roadmap notes, review transition, frozen
validation index and unchanged final product source. The nonrecursive
[author closeout binding](evidence/20261207-signatures-01/closeout-record-bindings.json)
retains the technical-review hash before the terminal review append.
This closes only097;098 onward remain unstarted. No commit, push, merge or publication.
''';results.write_text(s)
for filename,heading,paragraph,anchor in [
 ('ROADMAP.md','## 2026-12-07 task097 signature references','[Task097 results](../../../../tasks/097/RESULTS.md) and its [independent review](../../../../tasks/097/REVIEW.md) record completion of C07 Python cryptography and C08 built-in .NET ML-DSA-65 signature references. Both fixed environments actually generated, signed and verified with public-only verifiers and rejected tampering, wrong keys, invalid encodings and unsupported backends. Required versions/backend/platform and experimental .NET SPKI conditions remain explicit. This completes only097;098 onward remain unstarted. Dated earlier completion/readiness notes are preserved history; task YAML owns current status.','## 2026-12-07 task096 TLS references'),
 ('ROADMAP.ja.md','## 2026-12-07 タスク097の署名参照例','[タスク097の結果](../../../../tasks/097/RESULTS.md)と[独立評価](../../../../tasks/097/REVIEW.md)に、C07 Python cryptography・C08 .NET標準APIのML-DSA-65署名参照例の完了を記録しました。\\\n両固定環境で鍵生成・署名・公開鍵だけの検証と、改ざん・別鍵・不正な形式・未対応backendの拒否を実行しました。\\\n必要な版・backend・platformと.NETの実験的SPKI条件を明示しています。\\\n完了したのは097のみで、098以降は未着手です。\\\n以前の日付の完了・準備状況は履歴として保持し、現在の状態はtask.yamlを正本とします。','## 2026-12-07 タスク096のTLS参照例')]:
 p=ROOT/'docs/user/roadmap/v6.1'/filename;text=p.read_text();assert heading not in text
 if anchor not in text:
  # Preserve the exact historical Japanese heading instead of changing it.
  anchor=next(line for line in text.splitlines() if line.startswith('## ') and '096' in line)
 p.write_text(text.replace(anchor,heading+'\n\n'+paragraph+'\n\n'+anchor,1))
assert evidence_identity.source_identity(ROOT)==source
before=json.loads((OUT/'task-definitions-before-closeout.json').read_text())['definitions'];assert all(sha(ROOT/p)==h for p,h in before.items() if p!='tasks/097/task.yaml')
# Local Markdown references are checked after the terminal receipt is created.
paths=['tasks/097/task.yaml','tasks/097/RESULTS.md','tasks/097/REVIEW.md','docs/user/roadmap/v6.1/ROADMAP.md','docs/user/roadmap/v6.1/ROADMAP.ja.md']
value={'source':source,'validationIndexSha256':sha(index),'technicalAssessmentSha256':sha(technical),'reviewBeforeTerminalAppendSha256':review_before,'records':{p:sha(ROOT/p) for p in paths},'original097DefinitionSha256':hashlib.sha256(original.encode()).hexdigest(),'allOtherTaskDefinitionsUnchanged':True,'retainedBytesBeforeCloseoutReceipt':sum(p.stat().st_size for base in [ROOT/'tasks/097',ROOT/'target/task097-final-v3',ROOT/'target/task097-binaries'] for p in base.rglob('*') if p.is_file()),'budgetBytes':180*1024**2,'freeBytes':shutil.disk_usage(ROOT).free,'hashOrder':'Frozen technical index excludes subsequent technical/post-record/closeout receipts. This record binds the technical REVIEW before the independent terminal append; post-record receipt binds the old-to-new review transition and these records without rewriting this file.'}
with (OUT/'closeout-record-bindings.json').open('x') as f:json.dump(value,f,indent=2);f.write('\n')
print('recorded task097 done; product source unchanged; terminal independent reconciliation pending')
