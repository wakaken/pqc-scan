#!/usr/bin/env python3
"""Reconcile successful unchanged full04 artifacts with final report/remaining tests."""
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONFIG = 'all' if '--all-features' in sys.argv else 'default'
BASE = ROOT / 'tasks/103/evidence/selective-01'
PREFIX = 'all-' if CONFIG == 'all' else ''
prior = json.loads((BASE / (PREFIX + 'workspace-final-04.json')).read_text())
log_path = BASE / (PREFIX + 'workspace-final-04.log')
assert prior['exit_code'] == 101 and prior['source_unchanged']
assert hashlib.sha256(log_path.read_bytes()).hexdigest() == prior['log_sha256']
completed = {}
current = None
for line in log_path.read_text().splitlines():
    running = re.match(r'^\s+Running .* \(([^)]+)\)$', line)
    if running:
        current = str((ROOT / running[1]).resolve())
    result = re.match(r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;.* (\d+) filtered out;', line)
    if result and current:
        assert current not in completed
        completed[current] = {'status': result[1], 'passed': int(result[2]), 'failed': int(result[3]), 'ignored': int(result[4]), 'filtered': int(result[5])}
        current = None
assert completed and sum(row['status'] == 'FAILED' for row in completed.values()) == 1
argv = ['cargo', 'test', '--workspace', '--locked', '--no-run', '--message-format=json-render-diagnostics'] + sys.argv[1:]
print('Build final workspace artifact graph:', argv, flush=True)
build = subprocess.run(argv, cwd=ROOT, stdout=subprocess.PIPE, text=True)
if build.returncode:
    raise SystemExit(build.returncode)
artifacts = {}
for line in build.stdout.splitlines():
    row = json.loads(line)
    if row.get('reason') == 'compiler-artifact' and row['profile']['test'] and row.get('executable'):
        path = str(Path(row['executable']).resolve())
        assert path not in artifacts
        artifacts[path] = row
assert set(completed) <= artifacts.keys(), 'Previously executed artifact disappeared'
inventory = []
failures = []
for path, artifact in artifacts.items():
    listed = subprocess.run([path, '--list'], stdout=subprocess.PIPE, text=True, check=True)
    tests = [line[:-6] for line in listed.stdout.splitlines() if line.endswith(': test')]
    assert len(tests) == len(set(tests))
    previous = completed.get(path)
    report = 'pqc_scan_report' in artifact['package_id']
    reuse = previous is not None and previous['status'] == 'ok' and not report
    if reuse:
        assert artifact['fresh'], 'Previously passed nonreport artifact was rebuilt'
        assert previous['failed'] == previous['filtered'] == 0
        assert len(tests) == previous['passed'] + previous['ignored']
    else:
        print('Run final artifact:', artifact['package_id'], artifact['target']['name'], path, flush=True)
        code = subprocess.run([path, '--test-threads=2'], cwd=ROOT).returncode
        if code:
            failures.append({'path': path, 'exit_code': code})
    inventory.append({'package': artifact['package_id'], 'target': artifact['target']['name'],
                      'path': str(Path(path).relative_to(ROOT)), 'sha256': hashlib.sha256(Path(path).read_bytes()).hexdigest(),
                      'tests': tests, 'disposition': 'reuse-full04-success-unchanged-nonreport' if reuse else 'fresh-final08-execution',
                      'prior': previous, 'cargo_fresh': artifact['fresh']})
output = BASE / (PREFIX + 'test-inventory-final-08.json')
assert not output.exists()
result = {'status': 'failed' if failures else 'passed', 'configuration': CONFIG, 'build_argv': argv, 'prior_receipt_sha256': hashlib.sha256((BASE / (PREFIX + 'workspace-final-04.json')).read_bytes()).hexdigest(),
          'reuse_scope': 'Only guidance_ui.rs, japanese.rs and recommendation056.rs tests changed after full04. All report artifacts rerun. All unexecuted artifacts run. Nonreport successful artifacts require Cargo fresh, unchanged test inventory and exact full04 counts. This is combined final workspace artifact coverage, not a successful full04 command; doctests separately required.',
          'artifacts': inventory, 'failures': failures}
output.write_text(json.dumps(result, indent=2) + '\n')
print('Complete final workspace artifact coverage:', len(inventory), 'artifacts;', sum(row['disposition'].startswith('fresh-') for row in inventory), 'freshly executed', flush=True)
raise SystemExit(1 if failures else 0)
