#!/usr/bin/env python3
"""Run source-bound local checks; retain each command and exit status."""
import datetime
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[4]
EVIDENCE = Path(__file__).resolve().parent
ENV = dict(os.environ, CARGO_PROFILE_DEV_DEBUG='0', CARGO_PROFILE_TEST_DEBUG='0', CARGO_INCREMENTAL='0')

def snapshot():
    paths = subprocess.check_output(['git', 'ls-files', '-z', '--', 'Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', 'crates', 'rules', 'knowledge', 'schemas', 'scripts', 'examples', 'docs/quality/rules'], cwd=ROOT).decode().split('\0')
    paths.append('crates/pqc_scan_cli/tests/private_key_retirement.rs')
    return {p: hashlib.sha256((ROOT / p).read_bytes()).hexdigest() for p in sorted(set(paths)) if p and (ROOT / p).is_file()}

def run(name, command):
    out = EVIDENCE / (name + '.log')
    assert not out.exists(), out
    before = snapshot()
    revision = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
    status = subprocess.check_output(['git', 'status', '--porcelain=v1'], cwd=ROOT, text=True)
    start = datetime.datetime.now(datetime.timezone.utc).isoformat()
    with out.open('w') as log:
        result = subprocess.run(command, cwd=ROOT, env=ENV, stdout=log, stderr=subprocess.STDOUT)
    record = {'command': command, 'cwd': str(ROOT), 'head': revision, 'dirty_status': status,
              'started_at': start, 'finished_at': datetime.datetime.now(datetime.timezone.utc).isoformat(),
              'environment': {k: ENV[k] for k in ['CARGO_PROFILE_DEV_DEBUG', 'CARGO_PROFILE_TEST_DEBUG', 'CARGO_INCREMENTAL']},
              'exit_code': result.returncode, 'source_sha256': before, 'source_unchanged': before == snapshot(),
              'log_sha256': hashlib.sha256(out.read_bytes()).hexdigest()}
    (EVIDENCE / (name + '.json')).write_text(json.dumps(record, indent=2) + '\n')
    print(json.dumps({'check': name, 'exit_code': result.returncode, 'source_unchanged': record['source_unchanged']}), flush=True)
    return result.returncode

if __name__ == '__main__':
    sys.exit(run(sys.argv[1], sys.argv[2:]))
