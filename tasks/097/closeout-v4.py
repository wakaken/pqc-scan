"""Close only097 after independent final-v4 technical PASS; keep prior records."""
from pathlib import Path
import datetime,hashlib,json,re,shutil,sys
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/097/evidence/20261207-signatures-01'
sys.path.insert(0,str(ROOT/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
source=evidence_identity.source_identity(ROOT);assert source==load(OUT/'capture-v4.json')['source']
tech=OUT/'independent-technical-final-v4.json';t=load(tech);assert t['verdict']=='PASS' and t['source']==source
index=OUT/'validation-index-v4.json';d=load(index);assert d['source']==source
review=ROOT/'tasks/097/REVIEW.md';review_before=sha(review)
rows={r['file']:r for r in d['entries']};default=rows['default-workspace-v4.json']['testTotals'];allfeatures=rows['all-workspace-v4.json']['testTotals']
task=ROOT/'tasks/097/task.yaml';text=task.read_text();assert text.count('status: in-progress')==1 and 'completion_record_v4:' not in text
original=(OUT/'superseded-v3-records/tasks/097/task.yaml').read_text();prefix=text.split('\ncompletion_record:')[0];oldprefix=original.split('\ncompletion_record:')[0];assert prefix.replace('status: in-progress','status: done',1)==oldprefix
completion=f'''\ncompletion_record_v4:
  date: '2026-12-07'
  supersedes: Prior v3 completion after the independently confirmed shared-fuel regression.
  scope: C07 Python cryptography and C08 built-in C# .NET only
  source_head: {source['revision']}
  product_snapshot: {source['snapshot']}
  results: tasks/097/RESULTS.md
  independent_review: tasks/097/REVIEW.md
  technical_assessment: tasks/097/evidence/20261207-signatures-01/independent-technical-final-v4.json
  final_record_reconciliation: tasks/097/evidence/20261207-signatures-01/independent-post-record-v4.json
  validation_index: tasks/097/evidence/20261207-signatures-01/validation-index-v4.json
  verification_boundary: Fresh selected-source v4 default/all full workspace checks and affected optional configurations; original-root historical task_ids exit101 is preserved and never called PASS.
  publication: No commit, push, merge or publication performed.
'''
task.write_text(text.replace('status: in-progress','status: done',1)+completion)
preservation=load(OUT/'final-preservation-v4.json');retention=load(OUT/'retention-final-v4.json')
results=ROOT/'tasks/097/RESULTS.md';text=results.read_text();historical=text[text.index('## Superseded v3 results, retained verbatim'):]
new=f'''# Task097 final v4 results

Status: **done** for C07 Python cryptography and C08 built-in .NET only.
Final independent implementation-correctness and test-adequacy assessment: **PASS**.
The previous v3 completion remains superseded history below; no later task was started.

## Final source and resource correction

HEAD `{source['revision']}`; dirty product snapshot
`{source['snapshot']}` ({source['fileCount']} files, {source['dirtyCount']} dirty).
[Capture v4](evidence/20261207-signatures-01/capture-v4.json) binds root and
selected-source integration inputs. [Preservation](evidence/20261207-signatures-01/final-preservation-v4.json)
records {len(preservation['changedOrAdded'])} changed/added product paths, no removals and
{preservation['unchangedProductFiles']} unchanged baseline files; all092–096 edits and evidence remain.

The independent comparison found the prior C# guidance lookup consumed existing
Names fuel: budget465 lost a later detection and526 changed Complete to Truncated.
The correction records private provenance during the original resolution and only
reads it for guidance. It performs no additional shared-fuel lookup, refund or limit
increase. Factory/typed/var positives and generic, chained, alias, rebind, unknown-call
and ambiguous negatives are covered. The fixed274-byte input's4096-budget comparison
has zero legacy detection/status/diagnostic differences. The last pure raw-name
predicate leaves those factory names unchanged; its applicability is independently
assessed, not misrepresented as a newly rerun4096 comparison.

[Budget repair](evidence/20261207-signatures-01/independent-budget-fix-v4.json)
and [final static assessment](evidence/20261207-signatures-01/independent-static-final-v4.json)
close that regression. Fixed465/526/538 budgets also have observable regression tests.
Public API, detection/classification/risk, IDs/order, redaction, output formats and
resource/path/symlink limits remain preserved. No report UX redesign was resumed.

## Final integrated checks

The frozen [v4 validation index](evidence/20261207-signatures-01/validation-index-v4.json)
binds commands, source/dirty inputs, exact test/CLI binary hashes, exits and raw logs.
Rust1.93.1, locked/offline dependencies, jobs/test threads2, debug0/incremental0,
configuration-specific caches and isolated short TMPDIRs were used.

| Check | Final result |
| --- | --- |
| Fresh selected-source default full workspace |{default['passed']} passed, {default['failed']} failed, {default['ignored']} existing ignored; actual test binaries stable before/after. |
| Fresh selected-source all-feature full workspace |{allfeatures['passed']} passed, {allfeatures['failed']} failed, {allfeatures['ignored']} existing ignored; actual test binaries stable before/after. |
| Default/all Clippy, build, format |PASS; all-target warnings denied, source unchanged. |
| tls/ssh/kex/combined startup/remediation |32 tests pass,14 actual CLI startup/KB/help commands pass; no network peer probed. |
| Final actual CLI/exports |65 findings,9 intended reference files; exact EN/JA code, unchanged identity/risk/CBOM/inventory, source-negative/privacy/escaping controls, old-KB compatibility and old-engine/new-KB rejection PASS. |
| Final KB diff |Exactly28 added records, no old changed/removed records; publishable validation PASS. |
| Final actual browser |Canonical EN Python and JA .NET rendered;1280×900 light and390×844 dark, source/conditions/code, keyboard focus and loaded-origin-unavailable search/reset/locale checks PASS. |

The original checkout's historical task_ids exit101 from missing direct089/090
records remains a failure. Full-suite passes use the approved selected-source
boundary retaining direct task definitions and frozen inputs, excluding historical
evidence trees. They are not original-root full-suite PASS. No required signature
operation is replaced by an ignored test, IsSupported=false or a skipped positive.

## Native examples, admission and limited evidence reuse

C07 actually generated ML-DSA-65 keys, signed, transferred raw public bytes and
verified with a public-only verifier using Python3.12.12, cryptography48.0.0 wheel
and bundled OpenSSL4.0.0. C08 did the same using SDK10.0.100/runtime10.0.0,
Alpine3.22.2 linux/arm64 and OpenSSL3.5.4-r0, with a public-only SPKI verifier.
Both reject tampering, wrong keys, bad/truncated signatures and invalid public encodings.
Python UnsupportedAlgorithm on source-built OpenSSL3.0.18, provider configuration
InternalError, invalid-encoding errors, .NET PlatformNotSupportedException on
OpenSSL3.0.13 and CryptographicException are kept distinct.

[Explicit unchanged-evidence reuse](evidence/20261207-signatures-01/unchanged-evidence-reuse-v4.json)
verifies every consumed language fixture/lock against the native receipts and exact
local immutable image IDs. The additive unittest is not called by those fixed
commands; the Python provider run does not consume the changed .NET Before sibling.
The native examples/KB records were unchanged by the C# metadata repair. This is
scoped reuse of actual executions, not a claim of new native runs. Both Rust full
suites ran freshly. Earlier API preflight/TLS success never substitutes for signing.

Independent primary-source/API and execution assessment preceded admission of paired
EN/JA records. Existing keygen/sign/verify capabilities are reused; four SPKI/raw-key
export/import capabilities and16 sources accurately cover their own operations.
.NET10 SPKI import/export alone are experimental SYSLIB5006; the examples disclose
that qualification and acknowledge only those lines. New keys and authenticated
public-key provisioning remain deployment requirements. Declared versions, missing
runtime metadata and source references do not attest actual installed support;
unknown/conflict/wrong-library/wrong-purpose cases do not gain unsupported recipes.

[Final browser receipt](evidence/20261207-signatures-01/browser-acceptance-v4.json)
binds the final CLI binary and HTML. Entire canonical EN/JA HTML, code, localized data,
styles and scripts match the prior actual browser artifact except generated-time
metadata. Earlier native pointer/clipboard copies and other viewport combinations
are reused only under that exact equivalence; fresh final clipboard copying is not
claimed. Fresh final rendering, keyboard and origin-unavailable checks are recorded.
Screenshots are native CUA outputs in this chat. Existing navigation limits remain.
[Japanese report](http://127.0.0.1:62098/ja/report.html?theme=dark&lang=ja)
is served only on loopback by the owned quiet delivery server.

## Independent closure and retained history

[Final technical assessment](evidence/20261207-signatures-01/independent-technical-final-v4.json)
and [REVIEW.md](REVIEW.md) independently assess correctness, tests and evidence
applicability. [Final record reconciliation](evidence/20261207-signatures-01/independent-post-record-v4.json)
binds the final records after the technical verdict. The
[author closeout binding](evidence/20261207-signatures-01/closeout-record-bindings-v4.json)
records the pre-terminal REVIEW hash without introducing a recursive hash.

[Storage](evidence/20261207-signatures-01/retention-final-v4.json):
{retention['retainedLogicalBytes']/1024**2:.2f}MiB before closeout, within the explained240MiB budget,
with more than5GiB free. A pre-archive accounting check observed243.78MiB,
above the240MiB budget; the redundant new v3 source directory was then replaced
by its verified lossless archive, bringing retained storage within budget.
Prior v3 selected-source bytes were losslessly archived
and verified before retiring only their new run-owned redundant directory. All
historical failures, prior completion/reopening records, images, final binaries,
other tasks and pre-existing caches are preserved. The original v3 record set is
also bound under superseded-v3-records. No commit, push, merge or publication occurred.

'''
results.write_text(new+historical)
for filename,heading,body in [
 ('ROADMAP.md','## 2026-12-07 task097 corrected final completion','Task097 is complete after correcting and independently reassessing the C# shared-fuel regression. [Final results](../../../../tasks/097/RESULTS.md) and [independent review](../../../../tasks/097/REVIEW.md) bind fresh final-source default/all workspace checks, optional configurations, actual CLI/browser checks and explicitly limited unchanged native execution evidence. C07/C08 working ML-DSA references retain version/backend/platform and experimental SPKI qualifications. Earlier v3 completion and reopening notes below are history; task YAML owns current status. Only097 is completed;098 onward remain unstarted.'),
 ('ROADMAP.ja.md','## 2026-12-07 タスク097の修正後の完了','C#案内の判定が共有の解析予算を消費する問題を修正し、独立再評価を経て097を完了しました。[最終結果](../../../../tasks/097/RESULTS.md)と[独立評価](../../../../tasks/097/REVIEW.md)に、最終ソースでの通常・全機能の全体テスト、オプション構成、実CLI・ブラウザ検証と、変更のないネイティブ実行証跡の限定再利用を記録しています。C07/C08の動作するML-DSA例には、必要な版・backend・platformと実験的SPKIの条件を明記しています。以下のv3完了・再開記録は履歴であり、現在の状態はtask.yamlを正本とします。完了は097のみで、098以降は未着手です。')]:
 p=ROOT/'docs/user/roadmap/v6.1'/filename;s=p.read_text();assert heading not in s;at=s.index('\n## ');p.write_text(s[:at]+'\n'+heading+'\n\n'+body+'\n'+s[at:])
assert evidence_identity.source_identity(ROOT)==source
before=load(OUT/'task-definitions-before-closeout.json')['definitions'];assert all(sha(ROOT/p)==h for p,h in before.items() if p!='tasks/097/task.yaml')
paths=['tasks/097/task.yaml','tasks/097/RESULTS.md','tasks/097/REVIEW.md','docs/user/roadmap/v6.1/ROADMAP.md','docs/user/roadmap/v6.1/ROADMAP.ja.md']
scopes=['tasks/097','target/task097-final-v4','target/task097-binaries'];retained=sum(p.stat().st_size for b in scopes for p in (ROOT/b).rglob('*') if p.is_file());assert retained<240*1024**2
value=dict(source=source,validationIndexSha256=sha(index),technicalAssessmentSha256=sha(tech),reviewBeforeTerminalAppendSha256=review_before,records={p:sha(ROOT/p) for p in paths},allOtherTaskDefinitionsUnchanged=True,original097CriteriaPreserved=True,retainedBytesBeforeCloseoutReceipt=retained,budgetBytes=240*1024**2,freeBytes=shutil.disk_usage(ROOT).free,hashOrder='Frozen index excludes later technical/closeout/post-record receipts. This binds pre-terminal REVIEW; independent post-record binds its transition without rewriting prior receipts.')
with (OUT/'closeout-record-bindings-v4.json').open('x') as f:json.dump(value,f,indent=2);f.write('\n')
print('097 v4 done metadata recorded; independent terminal reconciliation pending')
