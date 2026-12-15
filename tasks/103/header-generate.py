#!/usr/bin/env python3
"""Generate the one final EN/JA HTML-only report pair from frozen static inputs."""
import hashlib
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BASE = ROOT / 'target/verification/remediation-5uy8k5pq'
OUT = ROOT / 'tasks/103/evidence/header-01'
binary = ROOT / 'target/task095-clarity-builds/default/debug/pqc-scan'
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
identity = sha(binary)
old = json.loads((BASE / 'manifest.json').read_text())
for name, digest in old['inputs'].items():
    assert sha(BASE / 'inputs' / name) == digest
commands = []
for locale in ('en', 'ja'):
    argv = next(row['argv'] for row in old['commands'] if row['name'] == 'scan-' + locale)[:]
    argv[0] = str(binary)
    argv[argv.index('--format') + 1] = 'html'
    argv.remove('--diagnostics')
    folder = OUT / 'reports' / locale
    assert not folder.exists()
    argv[argv.index('--out-dir') + 1] = str(folder)
    assert sha(binary) == identity
    with (OUT / ('scan-' + locale + '-final.log')).open('xb') as log:
        result = subprocess.run(argv, cwd=ROOT, stdout=log, stderr=subprocess.STDOUT)
    assert result.returncode == 0 and sha(binary) == identity
    commands.append({'argv': argv, 'exit_code': result.returncode, 'producer_sha256': identity})
manifest = {'producer_sha256': identity, 'build_receipt': 'build-final-01.json',
            'build_receipt_sha256': sha(OUT / 'build-final-01.json'),
            'fixed_input_manifest_sha256': sha(BASE / 'manifest.json'),
            'commands': commands,
            'artifacts': {str(p.relative_to(OUT)): sha(p) for p in (OUT / 'reports').rglob('*') if p.is_file()}}
(OUT / 'reports-manifest.json').write_text(json.dumps(manifest, indent=2) + '\n')
print('Generated final report pair with unchanged normal producer', identity)
