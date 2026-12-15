"""Drive final built optional-feature binaries without network probes."""
from pathlib import Path
import datetime, hashlib, json, subprocess, sys

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / 'tasks/095/evidence/20261207-display-rollback-05'
sys.path.insert(0, str(ROOT / 'scripts'))
import evidence_identity

sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
load = lambda p: json.loads(p.read_text())

def run():
    source = evidence_identity.source_identity(ROOT)
    assert evidence_identity.same_source(source, load(OUT / 'capture-v2.json')['source'])
    expected = load(OUT / 'cli/reports-build/en/report.json')
    expected.pop('generated_at')
    commands = []
    for config in ['all', 'tls', 'ssh', 'kex', 'combined']:
        binary = ROOT / ('target/task095-clarity-builds' if config == 'all' else 'target/task092-features') / config / 'debug/pqc-scan'
        receipt = load(OUT / ('all-build-v2.json' if config == 'all' else config+'-startup-v1.json'))
        assert receipt['exit'] == 0 and sha(binary) == receipt['binaryAfter']
        before = sha(binary)
        for kind, args in [
            ('info', ['kb', 'info', '--kb-dir', ROOT / 'knowledge']),
            ('validate', ['kb', 'validate', ROOT / 'knowledge', '--publishable']),
            ('scan', ['scan', ROOT / 'tasks/095/evidence/20261206-report-clarity-03/cli/inputs', '--kb-dir', ROOT / 'knowledge', '--rules-dir', ROOT / 'rules', '--format', 'json', '--inventory-json', '--repository-scope', 'task095/source-preserving', '--out-dir', OUT / 'feature-cli' / config]),
        ]:
            argv = [str(binary), *map(str, args)]
            started = datetime.datetime.now(datetime.timezone.utc).isoformat()
            p = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True, timeout=120)
            finished = datetime.datetime.now(datetime.timezone.utc).isoformat()
            commands.append(dict(configuration=config, kind=kind, command=argv, startedAt=started, finishedAt=finished, exit=p.returncode, stdout=p.stdout, stderr=p.stderr, binaryBefore=before, binaryAfter=sha(binary)))
            with (OUT / 'feature-cli-current.json').open('w') as f:
                json.dump(dict(source=source, commands=commands, complete=False), f, indent=2)
            assert p.returncode == 0 and sha(binary) == before
            if kind == 'info':
                assert json.loads(p.stdout)['records']['verified'] == 3586
        actual = load(OUT / 'feature-cli' / config / 'report.json')
        actual.pop('generated_at')
        assert actual == expected, config
    assert evidence_identity.same_source(source, evidence_identity.source_identity(ROOT))
    (OUT / 'feature-cli-current.json').write_text(json.dumps(dict(source=source, commands=commands, complete=True, knowledgeManifestSha256=sha(ROOT / 'knowledge/manifest.json'), inputManifestSha256=sha(OUT / 'cli-inputs-v2.json'), identicalTo='cli-v2/reports/en/report.json except generated_at'), indent=2)+'\n')
    print('PASS', len(commands), 'feature CLI commands', flush=True)

if __name__ == '__main__':
    run()
