"""Bind final-source receipts without converting failed/unknown checks to passes."""
from pathlib import Path
import hashlib, json, re, subprocess, sys

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / 'tasks/095/evidence/20261206-source-preserving-02'
sys.path.insert(0, str(ROOT / 'scripts'))
import evidence_identity

sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
load = lambda p: json.loads(p.read_text())

def write(name, value):
    with (OUT / name).open('x') as f:
        json.dump(value, f, indent=2)
        f.write('\n')

def guard():
    cap = load(OUT / 'capture-v2.json')
    source = evidence_identity.source_identity(ROOT)
    assert evidence_identity.same_source(source, cap['source'])
    for root in [ROOT, Path(cap['destination'])]:
        assert all(sha(root / p) == digest for p, digest in cap['bindings'].items())
    baseline = load(OUT / 'baseline.json')
    other_tasks = {p:h for p,h in baseline['productAndTaskFiles'].items() if p.startswith('tasks/') and p.endswith('/task.yaml') and p != 'tasks/095/task.yaml'}
    assert all(sha(ROOT / p) == h for p,h in other_tasks.items())
    for filename in ['task.yaml', 'RESULTS.md', 'REVIEW.md']:
        assert sha(OUT / ('before-'+filename)) == baseline['owningRecords']['tasks/095/'+filename]
    p = subprocess.run(['git', 'diff', '--check'], cwd=ROOT, capture_output=True, text=True)
    assert p.returncode == 0, p.stdout + p.stderr
    write('source-guard-v2.json', dict(passed=True, source=source, capture='capture-v2.json', capturedInputsChecked=len(cap['bindings']), otherTaskDefinitionsPreserved=len(other_tasks), originalOwningRecordBackupsIntact=True, gitDiffCheck=dict(command=['git','diff','--check'],exit=p.returncode,stdout=p.stdout,stderr=p.stderr)))

def collect():
    source = evidence_identity.source_identity(ROOT)
    cap = load(OUT / 'capture-v2.json')
    assert evidence_identity.same_source(source, cap['source'])
    names = ['final-default-workspace-r2', 'final-fmt', 'final-default-clippy', 'final-default-build-r2', 'final-smoke', 'final-all-workspace', 'final-all-clippy', 'final-all-build']
    names += [f'final-{config}-{kind}' for config in ['tls','ssh','kex','combined'] for kind in ['startup','remediation']]
    rows = []
    for name in names:
        receipt = OUT / (name+'.json');r = load(receipt)
        assert r['exit'] == 0 and r['contentUnchanged']
        assert evidence_identity.same_source(source, r['sourceBefore']) and evidence_identity.same_source(source, r['sourceAfter'])
        log = OUT / (name+'.log');assert sha(log) == r['logSha256']
        matches = re.findall(r'test result: .*?(\d+) passed; (\d+) failed; (\d+) ignored', log.read_text())
        totals = [sum(int(m[i]) for m in matches) for i in range(3)]
        rows.append(dict(name=name,receipt=receipt.name,sha256=sha(receipt),configuration=r['configuration'],exit=0,seconds=r['seconds'],testTotals=totals,command=r['command'],binarySha256After=r['binarySha256After']))
    fixtures = []
    for name in ['java-jca','java-bc','node-crypto-js','node-crypto-ts','node-webcrypto-js','node-webcrypto-ts','host-java21','host-node22']:
        p = OUT / (name+'-v3.json');r = load(p);assert r['passed'];fixtures.append(dict(path=p.name,sha256=sha(p)))
    assert load(OUT/'cli-acceptance-v2.json')['passed']
    feature = load(OUT/'feature-cli-current.json');assert feature['complete'] and len(feature['commands']) == 15
    assert all(r['exit'] == 0 and r['binaryBefore'] == r['binaryAfter'] for r in feature['commands'])
    assert load(OUT/'factual-admission-v8.json')['disposition'] == 'PASS'
    assert load(OUT/'source-guard-v2.json')['passed']
    original = load(OUT/'final-original-task-ids.json');assert original['exit'] == 101 and original['contentUnchanged']
    assert all(not (ROOT/f'tasks/{i}/task.yaml').exists() for i in ['089','090'])
    references = ['fixture-contract-v3.json','factual-admission-v8.json','cli-acceptance-v2.json','feature-cli-current.json','browser-observations.json','browser-host.json','smoke-binding.json','final-compact-report.json','source-guard-v2.json','final-original-task-ids.json','documentation-check-final.json']
    write('validation-summary-v2.json',dict(source=source,checks=rows,fixtures=fixtures,references={p:sha(OUT/p) for p in references},expectedOriginalCheckoutFailure='Historical tasks089/090 lack definitions; selected-source boundary preserves their history and includes all direct task definitions/frozen integration inputs.',binaryBoundary='Detailed CLI v2 uses the captured-snapshot test-built binary; original-root workspace build/smoke uses another hash. Both bind the same capture-v2 product. Explicit selected KB/rules and identical legacy/feature semantics are checked; these are not called one fixed executable.',independentFinalAssessment='Separate reviewer receipt required; this collection alone is not task completion.'))
    print('Collected', len(rows), 'required passing checks', flush=True)

if __name__ == '__main__':
    {'guard':guard,'collect':collect}[sys.argv[1]]()
