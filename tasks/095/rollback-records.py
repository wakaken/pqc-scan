"""Update only owning completion metadata after independent PASS."""
from pathlib import Path
import hashlib, json, sys

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / 'tasks/095/evidence/20261207-display-rollback-05'
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()

def main():
    review = json.loads((OUT / 'independent-final-v2.json').read_text())
    assert review['disposition'] == 'PASS'
    cap = json.loads((OUT / 'capture-v2.json').read_text())
    assert review['source']['snapshot'] == cap['source']['snapshot']
    sys.path.insert(0, str(ROOT / 'scripts'))
    import evidence_identity
    assert evidence_identity.same_source(cap['source'], evidence_identity.source_identity(ROOT))
    before = {name: sha(ROOT / 'tasks/095' / name) for name in ['task.yaml', 'RESULTS.md', 'REVIEW.md']}
    task = ROOT / 'tasks/095/task.yaml'
    old = task.read_text()
    assert old.count('status: in-progress\n') >= 1
    assert old.count('current_completion_record: concise_report_revision') == 1
    new = old.replace('status: in-progress\n', 'status: done\n', 1).replace(
        'current_completion_record: concise_report_revision',
        'current_completion_record: display_rollback_revision')
    new += '''
display_rollback_revision:
  date: '2026-12-07'
  status: done
  reason: User withdrew both03/04 report display revisions and explicitly retained the JWT overmasking fix.
  scope: Original task095 C01-C04 and source-preserving version routing plus retained JWT privacy fix; no task096-or-later execution.
  withdrawn: Report UX changes only; original acceptance, API/version routing, six executed examples and secret protection remain binding.
  source_head: 1b97b179c39f4e4409e7799c5dc321e0da249717
  product_snapshot: 79c821c01d399a560f641c025cec8a595a4425e0aece7e6460aedd9987caa309
  source_capture: tasks/095/evidence/20261207-display-rollback-05/capture-v2.json
  validation_summary: tasks/095/evidence/20261207-display-rollback-05/validation-summary.json
  independent_receipt: tasks/095/evidence/20261207-display-rollback-05/independent-final-v2.json
  results_reference: tasks/095/RESULTS.md
  default_workspace: v1 full1273 passed/0 failed/3 existing ignored; v2 affected5 passed plus Clippy/build/fmt. Only test-root naming changed; scoped reuse independently assessed.
  all_feature_workspace: Finalv2 full1339 passed/0 failed/5 existing ignored; Clippy/build passed.
  optional_configurations: TLS6+2, SSH5+2, KEX5+2, combined8+2; 15 actual feature-CLI commands passed.
  executed_examples: All6 previous exact fixture/environment executions retained and independently revalidated as applicable; no compile-only or skipped positive counted.
  privacy_and_reports: Restored02 renderer; retained03 JWT privacy. Finaldev CLI/export and ENJA browser applicability verified with distinct binary identities explicit.
  failure_history: Cancelled04 attempts and failed05v1 all-suite retained; test-only unique-directory repair verified in finalv2.
  preserved_boundary: Original-root task_ids101 and historical unrelated migration-navigation failure remain separately recorded; agreed selected-source suite boundary retained.
  remaining_task095: None within the unchanged original and authorized source-preserving acceptance.
  report_view: http://127.0.0.1:62024/ja/report.html?theme=light&lang=ja
  next_task_execution: None. No new task created.
  publication: No commit, push, merge or publication.
'''
    task.write_text(new)
    results = ROOT / 'tasks/095/RESULTS.md'
    results.write_text('''# Task095 current result — display rollback, 2026-12-07

Status: **done within the original C01–C04 and authorized source-preserving policy**.
Independent implementation correctness, factual applicability and test adequacy:
**PASS**, [independent receipt](evidence/20261207-display-rollback-05/independent-final-v2.json).
No task095 acceptance gap remains. Tasks096 onward were not started.

The user explicitly withdrew both report-display revisions03/04, retaining the
JWT overmasking correction. The renderer, supporting tests, pipeline context and
translation-alias additions were restored to fixed02 bytes. The remaining product
difference from02 is the03 JWT privacy implementation/tests and a minimal095 test
directory-name fix. Original requirements, Java/Node source-family/version selection,
KB and six executed fixtures are preserved; no new task was created. Report UX
improvement is deferred by the user, not described as completed implementation.

Final HEAD: `1b97b179c39f4e4409e7799c5dc321e0da249717`; dirty product snapshot
`79c821c01d399a560f641c025cec8a595a4425e0aece7e6460aedd9987caa309`,
538 product files /65 dirty paths. [Capture](evidence/20261207-display-rollback-05/capture-v2.json)
binds2287 selected integration inputs. [Validation summary](evidence/20261207-display-rollback-05/validation-summary.json)
records commands/configurations/exits/source and log hashes.

- Default full v1: **1273 passed,0 failed,3 existing ignored**. Finalv2 differs only
  in unique test-root naming; its5 affected tests, workspace-all-target Clippy,
  workspace build and fmt apply/check pass. This is scoped reuse, not a freshv2
  full-default execution. [Applicability](evidence/20261207-display-rollback-05/v1-v2-applicability.json).
- Finalv2 all features: **1339 passed,0 failed,5 existing ignored**; all-target
  Clippy with warnings denied and workspace build pass. Ignored existing workers/
  installed-OpenSSH tests do not replace any mandatory signature operation.
- TLS6+2, SSH5+2, KEX5+2, combined8+2 startup/remediation pass;15 actual feature-CLI
  info/publication-validation/static-scan commands pass. Node report behavior:22 pass.
- Fresh actual CLI/export comparison, six source routes,24 localized displayed
  before/after code blocks, source identity/risk/action compatibility, secret
  canaries and SARIF no-fix controls pass. [Final privacy](evidence/20261207-display-rollback-05/final-export-privacy.json).
- Actual EN/JA desktop/narrow, light/dark, Enter/Escape focus, manual copy and
  loaded-offline search/reset/details pass. The right panel contains the final
  restored report. [Browser evidence](evidence/20261207-display-rollback-05/browser-acceptance.json),
  [final reload](evidence/20261207-display-rollback-05/browser-final-reload.json).
- Six prior signature executions and two host-negative receipts remain applicable
  only to unchanged21 fixture files,120KB files and exact pinned environments/
  commands. No new primitive example or JWT/browser interoperability is inferred.
  [Explicit reuse](evidence/20261207-display-rollback-05/unchanged-fixture-reuse.json).

The all-featurev1 attempt failed with an observed temporary-directory collision,
not a cryptographic assertion failure. Clock-based names could collide between
parallel tests; the exact competing writer was not observed. A per-process atomic
sequence now makes names unique without changing any test body or expected result.
The failed receipt/log remain preserved; only the finalv2 all run is counted passing.
Cancelled04 full runs remain cancelled, never passing.

Cargo test/dev/root-smoke executables have distinct hashes. Each driven executable
is separately bound; fresh finaldev output equals observed browser HTML tokens
except generation-time text/datetime/title. [Binary applicability](evidence/20261207-display-rollback-05/binary-output-applicability.json).
Raw JSON103 findings and compact-display93 occurrences are separate measurements.

Original-root task_ids still exits101 from preserved089/090 historical layout;
selected-source task_ids passes. The unrelated old migration-navigation failure
is not fixed or relabeled. All99 other task definitions are unchanged. About232MiB
is retained under the240MiB explained budget after lossless completed-source
archiving; a temporary249.46MiB measurement and correction are recorded. Historical
evidence and unrelated dirty work remain intact. No scanned sources/dependencies
or arbitraryKB code were executed/fetched. No commit, push, merge or publication.

[Restored report](http://127.0.0.1:62024/ja/report.html?theme=light&lang=ja).

---

The following03/04 notices and older results are retained historical records,
superseded as the current decision by the rollback result above.

''' + results.read_text())
    report = ROOT / 'tasks/095/REVIEW.md'
    report.write_text('''# Current task095 independent decision — 2026-12-07

**PASS** for finalv2 product `79c821c01d399a560f641c025cec8a595a4425e0aece7e6460aedd9987caa309`.
The independent reviewer `/root/review_095` assessed rollback accuracy, retained
JWT privacy, unchanged Java/Node factual/fixture admission, required validation
and limited reuse. [Immutable assessment](evidence/20261207-display-rollback-05/independent-final-v2.json).

Both report UX revisions were explicitly withdrawn by the user. Their unfinished
UI work is not an outstanding095 acceptance condition; original C01–C04 and the
source-preserving policy remain unchanged and satisfied. No task096 onward work
was performed. Failed/cancelled runs and known original-root boundaries remain
recorded. [Current results](RESULTS.md), [validation](evidence/20261207-display-rollback-05/validation-summary.json).

Owning-record-only completion metadata requires the separate post-record source/
history reconciliation. Earlier decisions below remain historical and unmodified.

---

''' + report.read_text())
    (OUT / 'completion-metadata.json').write_text(json.dumps(dict(before=before,
        after={name: sha(ROOT / 'tasks/095' / name) for name in before},
        source=evidence_identity.source_identity(ROOT),
        change='Only095 status/current record and appended completion map; Results/Review old bytes preserved as suffix. No original acceptance/ID/dependency changed.'), indent=2)+'\n')
    print('Owning records updated after independent PASS; post-record reconciliation required.')

if __name__ == '__main__':
    main()
