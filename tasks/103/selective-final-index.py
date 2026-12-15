#!/usr/bin/env python3
"""Close final-source automated/producer evidence without overwriting earlier runs."""
import hashlib
import importlib.util
import json
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
from evidence_identity import source_identity

BASE = ROOT / 'tasks/103/evidence'
OUT = BASE / 'selective-01'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def assess():
    names = ['completed-tests-final-08', 'all-completed-tests-final-08',
             'doctests-final-08', 'all-doctests-final-08', 'clippy-final-08',
             'all-clippy-final-08', 'restored-normal-final-08',
             'node-final-08', 'helper-final-08', 'fmt-final-08']
    rows = []
    current = None
    for name in names:
        receipt = json.loads((OUT / (name + '.json')).read_text())
        assert receipt['exit_code'] == 0 and receipt['source_unchanged']
        assert receipt['source_before'] == receipt['source_after']
        assert receipt['log_sha256'] == sha(OUT / (name + '.log'))
        if current is None:
            current = source_identity(ROOT, receipt['source_after']['scopes'])
        assert current == receipt['source_after'], name + ' final source mismatch'
        log = (OUT / (name + '.log')).read_text()
        counts = [tuple(map(int, x)) for x in re.findall(r'^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;', log, re.M)]
        rows.append({'name': name, 'receipt_sha256': sha(OUT / (name + '.json')), 'argv': receipt['argv'], 'configuration': receipt['configuration'],
                     'rust_totals': [sum(c[i] for c in counts) for i in range(3)] if counts else None,
                     'exit_code': 0, 'log_sha256': receipt['log_sha256']})
    inventories = {}
    for prefix, config in [('', 'default'), ('all-', 'all')]:
        path = OUT / (prefix + 'test-inventory-final-08.json')
        inventory = json.loads(path.read_text())
        assert inventory['status'] == 'passed' and inventory['configuration'] == config
        artifacts = inventory['artifacts']
        assert len(artifacts) == len({row['path'] for row in artifacts})
        reuse = [row for row in artifacts if row['disposition'].startswith('reuse-')]
        fresh = [row for row in artifacts if row['disposition'].startswith('fresh-')]
        assert all('pqc_scan_report' not in row['package'] and row['cargo_fresh'] for row in reuse)
        assert all(row['disposition'].startswith('fresh-') for row in artifacts if 'pqc_scan_report' in row['package'])
        receipt_row = next(row for row in rows if row['name'] == prefix + 'completed-tests-final-08')
        totals = list(receipt_row['rust_totals'])
        for row in reuse:
            totals[0] += row['prior']['passed']
            totals[1] += row['prior']['failed']
            totals[2] += row['prior']['ignored']
        assert totals[1] == 0 and sum(totals) == sum(len(row['tests']) for row in artifacts)
        inventories[config] = {'sha256': sha(path), 'artifacts': len(artifacts), 'fresh_artifacts': len(fresh), 'reused_successful_artifacts': len(reuse), 'combined_totals': totals}
    producer = ROOT / 'target/task095-clarity-builds/default/debug/pqc-scan'
    expected = '7215e3bc662ff7a7c8aea5b6e390f8626e9d9195269917ab76581476bca74fb6'
    assert sha(producer) == expected, 'Normal final binary must equal canonical producer'
    build03 = json.loads((OUT / 'build-final-03.json').read_text())
    assert build03['exit_code'] == 0 and build03['source_unchanged']
    assert build03['argv'] == ['cargo', 'build', '--workspace', '--locked']
    assert sha(OUT / 'build-final-03.log') == build03['log_sha256']
    assert not (BASE / 'selective-private-01/temporary-normal-cli').exists()
    spec = importlib.util.spec_from_file_location('selective_compat', ROOT / 'tasks/103/selective-assess-compat.py')
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    assert module.assess() == json.loads((BASE / 'selective-compat-01/assessed-comparison.json').read_text())
    roots = [BASE] + [ROOT / 'target/verification' / ('remediation-' + n) for n in ('ek5bjh1k', 'm0nvktk9', 't3vwcz7_', 'x6oq1643')]
    storage = {str(p.relative_to(ROOT)): sum(f.stat().st_size for f in p.rglob('*') if f.is_file()) for p in roots}
    assert sum(storage.values()) < 170 * 1024**2
    free = shutil.disk_usage(ROOT).free
    assert free >= 5 * 1024**3
    return {'status': 'passed', 'source': current, 'checks': rows, 'workspace_artifact_coverage': inventories,
            'canonical_build_source': build03['source_after'], 'normal_restored_producer_sha256': expected,
            'producer_applicability': 'After build03 only html_report.rs, guidance_ui.rs, japanese.rs and recommendation056.rs test expectations/fixtures changed for the user-removed digest/global-plan presentation. Final04 whole commands failed old guidance_ui expectation and remain exit101. Final08 reruns all report and unexecuted artifacts in both workspace graphs, reuses only unchanged successful nonreport artifacts by complete inventory, and runs both workspace doctests. Restored normal workspace final binary is byte-identical to canonical producer. Canonical CLI/private/browser outputs remain applicable to unchanged runtime/configuration.',
            'compatibility_assessment_sha256': sha(BASE / 'selective-compat-01/assessed-comparison.json'),
            'browser_index_sha256': sha(BASE / 'selective-browser/index.json'),
            'retained_storage_bytes': storage, 'budget_mib': 170, 'free_bytes': free,
            'release': 'HOLD; no commit/push/merge/tag/publication authorized'}


if __name__ == '__main__':
    output = OUT / 'final-index.json'
    assert not output.exists(), 'Refuse historical overwrite'
    result = assess()
    output.write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps({'status': result['status'], 'checks': result['checks'], 'source': result['source']['snapshot'], 'normal_producer': result['normal_restored_producer_sha256']}, indent=2))
