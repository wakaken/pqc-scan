"""Reviewed owned commands only; preserve every prior fixture execution."""
from pathlib import Path
import hashlib, importlib.util, json, subprocess, sys, tempfile

ROOT = Path(__file__).resolve().parents[2]
FIX = ROOT / 'tasks/095/fixtures'
OUT = ROOT / 'tasks/095/evidence/20261206-source-preserving-02'
JAVA21 = Path('/Library/Java/JavaVirtualMachines/jdk-21.jdk/Contents/Home/bin')
spec = importlib.util.spec_from_file_location('original', FIX / 'run.py')
original = importlib.util.module_from_spec(spec)
spec.loader.exec_module(original)
sha = lambda p: hashlib.sha256(Path(p).read_bytes()).hexdigest()

def write(path, value):
    with path.open('x') as f:
        json.dump(value, f, indent=2)
        f.write('\n')

def freeze():
    rows = original.commands()
    for row in rows:
        if row['fixture_id'] in ['java-jca','java-bc']:
            row['stdin'] = row['stdin'].replace('javac -cp', 'javac --release 8 -cp')
        if row['fixture_id'].startswith('node-'):
            row['expected'].append('PASS original API sign / verify / tamper')
    node = subprocess.check_output(['node', '-p', 'process.execPath'], text=True).strip()
    write(OUT / 'fixture-contract-v3.json', {
        'fixtures': rows,
        'files': {p.name: sha(p) for p in FIX.iterdir() if p.is_file()},
        'jar': {'path': str(original.JAR), 'sha256': original.JAR_HASH},
        'host': {'java': str(JAVA21 / 'java'), 'javaSha256': sha(JAVA21 / 'java'),
                 'javacSha256': sha(JAVA21 / 'javac'), 'node': node, 'nodeSha256': sha(node), 'nodeVersions': json.loads(subprocess.check_output([node, '-p', 'JSON.stringify(process.versions)'], text=True))},
        'scope': 'Six displayed before/after fixtures; additional BC execution and native-API rejection on Oracle JDK21; Node22 rejection. --release 8 proves compilation only, not a Java8 runtime execution.',
    })

def run():
    contract = json.loads((OUT / 'fixture-contract-v3.json').read_text())
    assert contract['files'] == {p.name: sha(p) for p in FIX.iterdir() if p.is_file()}
    assert sha(original.JAR) == original.JAR_HASH
    for row in contract['fixtures']:
        proc = subprocess.run(row['command'], input=row['stdin'], text=True, capture_output=True, timeout=row['timeout'])
        passed = proc.returncode == row['expected_exit'] and all(s in proc.stdout for s in row['expected'])
        write(OUT / (row['fixture_id'] + '-v3.json'), dict(row, exit=proc.returncode, stdout=proc.stdout, stderr=proc.stderr, passed=passed))
        print(row['fixture_id'], passed, flush=True)
        if not passed: raise SystemExit(1)
    assert sha(JAVA21 / 'java') == contract['host']['javaSha256']
    assert sha(JAVA21 / 'javac') == contract['host']['javacSha256']
    with tempfile.TemporaryDirectory(prefix='pqc095-java21-') as scratch:
        cp = scratch + ':' + str(original.JAR)
        commands = [
            [str(JAVA21 / 'java'), '-version'],
            [str(JAVA21 / 'javac'), '--release', '8', '-cp', str(original.JAR), '-d', scratch, *[str(FIX / p) for p in ['BeforeBc.java', 'AfterBc.java', 'TestBc.java', 'JcaUnavailable.java']]],
            [str(JAVA21 / 'java'), '-cp', cp, 'TestBc'],
            [str(JAVA21 / 'java'), '-cp', cp, 'JcaUnavailable'],
        ]
        results = []
        for argv in commands:
            proc = subprocess.run(argv, capture_output=True, text=True, timeout=90)
            results.append(dict(command=argv, exit=proc.returncode, stdout=proc.stdout, stderr=proc.stderr))
        passed = all(r['exit'] == 0 for r in results) and 'PASS JDK21 native ML-DSA unavailable' in results[-1]['stdout'] and 'PASS wrong public key' in results[-2]['stdout']
        write(OUT / 'host-java21-v3.json', dict(results=results, passed=passed))
        print('host-java21', passed, flush=True)
        if not passed: raise SystemExit(1)
    node = contract['host']['node']
    assert sha(node) == contract['host']['nodeSha256']
    proc = subprocess.run([node, str(FIX / 'node-unavailable.cjs')], capture_output=True, text=True, timeout=30)
    passed = proc.returncode == 0 and 'PASS Node22 crypto / WebCrypto ML-DSA unavailable' in proc.stdout
    write(OUT / 'host-node22-v3.json', dict(executableSha256=sha(node), versions=contract['host']['nodeVersions'], command=[node, str(FIX / 'node-unavailable.cjs')], version=subprocess.check_output([node, '--version'], text=True).strip(), exit=proc.returncode, stdout=proc.stdout, stderr=proc.stderr, passed=passed))
    print('host-node22', passed, flush=True)
    if not passed: raise SystemExit(1)

if __name__ == '__main__':
    {'freeze': freeze, 'run': run}[sys.argv[1]]()
