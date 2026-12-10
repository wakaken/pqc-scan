"""Reconcile existing fixed-source receipts; never execute scan inputs."""
from pathlib import Path
import hashlib, json, re, sys

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / 'tasks/095/evidence/20261207-display-rollback-05'
sys.path.insert(0, str(ROOT / 'scripts'))
import evidence_identity

load = lambda p: json.loads(p.read_text())
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()

def main():
    cap = load(OUT / 'capture-v2.json')
    assert evidence_identity.same_source(cap['source'], evidence_identity.source_identity(ROOT))
    assert all(sha(ROOT / p) == h for p, h in cap['bindings'].items())
    names = ['default-workspace-v1', 'default-policy-v2', 'default-clippy-v2',
             'default-build-v2', 'fmt-v2', 'fmt-apply-v2', 'all-workspace-v2', 'all-clippy-v2',
             'all-build-v2', 'report-js-v1', 'smoke-v2', 'original-task-ids-v2']
    names += [f'{c}-{test}-v1' for c in ['tls', 'ssh', 'kex', 'combined']
              for test in ['startup', 'remediation']]
    checks = []
    for name in names:
        receipt = OUT / (name + '.json')
        d = load(receipt)
        log = OUT / (name + '.log')
        assert sha(log) == d['logSha256'] and d['contentUnchanged']
        expected = 101 if name == 'original-task-ids-v2' else 0
        assert d['exit'] == expected, name
        rows = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored', log.read_text())
        checks.append(dict(name=name, receipt=receipt.name, sha256=sha(receipt),
                           exit=d['exit'], command=d['command'], configuration=d['configuration'],
                           testTotals=[sum(int(row[i]) for row in rows) for i in range(3)],
                           seconds=d['seconds'], source=d['sourceBefore'],
                           status='PRESERVED_BASELINE_FAILURE' if expected else 'PASS'))
    feature = load(OUT / 'feature-cli-current.json')
    assert feature['complete'] and len(feature['commands']) == 15
    assert all(c['exit'] == 0 and c['binaryBefore'] == c['binaryAfter'] for c in feature['commands'])
    assert feature['source'] == cap['source']
    evidence = {}
    for name in ['rollback.json', 'v1-v2-applicability.json', 'unchanged-fixture-reuse.json',
                 'cli-acceptance-build.json', 'binary-output-applicability.json',
                 'displayed-code-and-routes.json', 'browser-acceptance.json',
                 'browser-final-reload.json', 'feature-cli-current.json', 'smoke-binding.json',
                 'unrelated-task-preservation.json', 'documentation-and-preservation.json',
                 'cancelled-04-runs.json', 'source-v1-archive.json']:
        evidence[name] = sha(OUT / name)
    value = dict(source=cap['source'], checks=checks, evidence=evidence,
                 requiredResult='PASS within approved selected-source boundary',
                 defaultApplicability='v1 full1273/0/3 plus finalv2 changed-test5/0/0, Clippy/build/fmt; only unique test directory naming differs. Not a fresh v2 full-default execution.',
                 examples='Six previously executed programs, exact environments/commands and factual admission unchanged; explicit limited reuse checked.',
                 cancelled='03/04 report UX work withdrawn explicitly; failures/interrupted work retained as history, never counted as passing.',
                 remaining095='No implementation gap found; final independent completion assessment and owning-record reconciliation still required.',
                 boundaries=['Original checkout task_ids101 for preserved089/090 history, selected-source full suite passes.',
                             'Historical unrelated migration-navigation failure not fixed or relabeled.',
                             'No task096-or-later execution; report UX improvement deferred by user, no new task created.'])
    with (OUT / 'validation-summary.json').open('x') as f:
        json.dump(value, f, indent=2)
        f.write('\n')
    print('PASS', len(checks), 'source-bound gates and15feature CLI commands')

if __name__ == '__main__':
    main()
