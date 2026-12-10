#!/usr/bin/env python3
"""Static v0.6.1 guidance journey. Never execute the inspected fixture programs."""
import datetime
import argparse
import json
import os
from pathlib import Path, PurePosixPath
import shutil
import signal
import subprocess
import tempfile

from verify import ROOT, doctor, sha, source
from verify_occurrence_html import verify_html

FIXTURES = Path(__file__).resolve().parents[1] / 'fixtures/remediation'
EXPECTED = {
    'reference.java-jca', 'reference.java-bc',
    'reference.node-crypto-js', 'reference.node-crypto-ts',
    'reference.node-webcrypto-js', 'reference.node-webcrypto-ts',
    'reference.go-tls', 'reference.rustls-tls', 'reference.pyca-mldsa',
    'reference.php-openssl-mldsa', 'reference.dotnet-mldsa', 'reference.openssl-c', 'reference.openssl-cxx',
    'reference.ruby-tls', 'reference.nginx-tls', 'reference.openssh-client',
    'reference.openssh-server', 'reference.apache-server',
    'reference.haproxy-frontend', 'reference.haproxy-backend',
    'reference.envoy-downstream', 'reference.envoy-upstream',
}
CODE = {'.java', '.cjs', '.js', '.ts', '.go', '.rs', '.py', '.cs', '.c', '.cpp', '.rb', '.php'}
CONFIG = {'nginx.conf', 'httpd.conf', 'haproxy.cfg', 'envoy.yaml', 'ssh_config', 'sshd_config'}
EXPECTED_PATHS = {
    'reference.php-openssl-mldsa': {'php-native/app.php'},
    'reference.java-jca': {'java-node/standard/BeforeJca.java'},
    'reference.java-bc': {'java-node/bc/BeforeBc.java'},
    'reference.node-crypto-js': {'java-node/crypto-js/app.cjs'},
    'reference.node-crypto-ts': {'java-node/crypto-ts/app.ts'},
    'reference.node-webcrypto-js': {'java-node/webcrypto-js/app.cjs'},
    'reference.node-webcrypto-ts': {'java-node/webcrypto-ts/app.ts'},
    'reference.go-tls': {'go-rust/go-exact/client.go'},
    'reference.rustls-tls': {'go-rust/rust-exact/client.rs'},
    'reference.pyca-mldsa': {'python-dotnet/py-exact/app.py'},
    'reference.dotnet-mldsa': {'python-dotnet/cs-exact/app.cs'},
    'reference.openssl-c': {'openssl-ruby/native/app.c'},
    'reference.openssl-cxx': {'openssl-ruby/native/app.cpp'},
    'reference.ruby-tls': {'openssl-ruby/ruby-exact/app.rb'},
    'reference.nginx-tls': {'middleware/nginx/nginx.conf', 'middleware/privacy/nginx.conf'},
    'reference.openssh-client': {'middleware/ssh-client/ssh_config'},
    'reference.openssh-server': {'middleware/ssh-server/sshd_config'},
    'reference.apache-server': {'middleware/apache/httpd.conf'},
    'reference.haproxy-frontend': {'middleware/ha-front/haproxy.cfg'},
    'reference.haproxy-backend': {'middleware/ha-back/haproxy.cfg'},
    'reference.envoy-downstream': {'middleware/envoy-down/envoy.yaml'},
    'reference.envoy-upstream': {'middleware/envoy-up/envoy.yaml'},
}


def checked_fixtures(root):
    origins = json.loads((root / 'origins.json').read_text())
    if any(PurePosixPath(n).is_absolute() or '..' in PurePosixPath(n).parts or '\\' in n
           or not n.startswith('positive/') for n in origins):
        raise RuntimeError('Unsafe fixture path')
    entries = list((root / 'positive').rglob('*'))
    if (root / 'positive').is_symlink() or any(p.is_symlink() for p in entries):
        raise RuntimeError('Fixture symlinks are not allowed')
    actual = {str(p.relative_to(root)) for p in entries if p.is_file()}
    if actual != set(origins):
        raise RuntimeError('Fixture file set differs from recorded origins')
    if not all(sha(root / n) == row['sha256'] for n, row in origins.items()):
        raise RuntimeError('Fixture hash differs from recorded origin')
    return origins


def run(binary=None):
    base = ROOT / 'target/verification'
    base.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix='remediation-', dir=base))
    scratch = Path(tempfile.mkdtemp(prefix='pqc-remediation-'))
    target = Path(os.environ.get('CARGO_TARGET_DIR', output / 'cargo-default')).resolve()
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), PQC_SCAN_NO_KB_CACHE='1')
    receipt = dict(schema_version=2, mode='remediation', status='running', source=source(),
                   started_at=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                   binary_origin='caller supplied; source is checkout context, not producer proof' if binary else 'built from recorded checkout',
                   configuration=dict(features='requires external producer receipt' if binary else 'default',
                                      profile='requires external producer receipt' if binary else 'dev', threads=2, kb_cache=False),
                   commands=[], assertions=[], artifacts={}, scope='Static selection/export proof, not crypto operation or deployment proof')

    def save():
        (output / 'manifest.json').write_text(json.dumps(receipt, indent=2) + '\n')

    def require(value, name):
        receipt['assertions'].append(dict(name=name, passed=bool(value)))
        save()
        if not value:
            raise RuntimeError(name)

    def command(name, argv, expected=0):
        record = dict(name=name, argv=[str(a) for a in argv], cwd=str(ROOT), expected_exit=expected)
        receipt['commands'].append(record)
        save()
        with (output / f'{name}.stdout.log').open('xb') as out, (output / f'{name}.stderr.log').open('xb') as err:
            child = subprocess.Popen(record['argv'], cwd=ROOT, env=env, stdout=out, stderr=err, start_new_session=True)
            try:
                record['exit_code'] = child.wait(timeout=1200)
            finally:
                try:
                    os.killpg(child.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                child.wait()
        save()
        require(record['exit_code'] == expected, f'{name}: expected exit {expected}')

    def read(folder, name):
        return json.loads((folder / name).read_text())

    try:
        doctor_round = 0
        def health(path):
            nonlocal doctor_round
            doctor_round += 1
            doctor(path, lambda argv: command(f'doctor-{doctor_round}-{Path(argv[0]).name}', argv))
        health(binary)
        if binary is None:
            command('build', ['cargo', 'build', '--locked', '--bin', 'pqc-scan', '--message-format=json'])
            artifacts = [json.loads(line) for line in (output / 'build.stdout.log').read_text().splitlines()]
            executable = [row for row in artifacts if row.get('reason') == 'compiler-artifact'
                          and row.get('target', {}).get('name') == 'pqc-scan'
                          and row.get('executable') and not row.get('profile', {}).get('test')]
            require(len(executable) == 1, 'One normal cargo-build executable artifact')
            binary = Path(executable[0]['executable'])
            receipt['configuration']['cargo_artifact_profile'] = executable[0]['profile']
            receipt['configuration']['cargo_artifact_features'] = executable[0]['features']
            health(binary)
        binary = binary.resolve()
        binary_hash = sha(binary)
        receipt['binary'] = dict(path=str(binary), sha256=binary_hash)
        receipt['environment'] = {k: env[k] for k in ['CARGO_TARGET_DIR', 'PQC_SCAN_NO_KB_CACHE']}
        for key in ['CARGO_NET_OFFLINE', 'CARGO_INCREMENTAL', 'CARGO_PROFILE_DEV_DEBUG', 'CARGO_PROFILE_TEST_DEBUG', 'CARGO_BUILD_JOBS',
                    'RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'CARGO_BUILD_TARGET', 'CARGO_PROFILE_DEV_OPT_LEVEL']:
            if key in env:
                receipt['environment'][key] = env[key]
        origins = checked_fixtures(FIXTURES)
        require(bool(origins), 'Complete owned fixture set matches recorded hashes; no links or extra files')
        positive = output / 'inputs/positive'
        negative = output / 'inputs/comments'
        shutil.copytree(FIXTURES / 'positive', positive)
        shutil.copytree(positive, negative)
        for p in negative.rglob('*'):
            if p.is_file() and (p.suffix in CODE or p.name in CONFIG):
                prefix = '# ' if p.suffix in {'.py', '.rb'} or p.name in CONFIG else '// '
                p.write_text(''.join(prefix + line + '\n' for line in p.read_text().splitlines()))
        hashes = {str(p.relative_to(output / 'inputs')): sha(p) for p in (output / 'inputs').rglob('*') if p.is_file()}
        receipt['inputs'] = hashes
        receipt['kb_manifest_sha256'] = sha(ROOT / 'knowledge/manifest.json')
        receipt['rules'] = {str(p.relative_to(ROOT / 'rules')): sha(p) for p in sorted((ROOT / 'rules').rglob('*.yml'))}
        reports = {}
        for label, lang, inputs in [('en', 'en', positive), ('ja', 'ja', positive), ('comments', 'en', negative)]:
            dest = output / 'reports' / label
            command('scan-' + label, [binary, 'scan', inputs, '--rules-dir', ROOT / 'rules', '--kb-dir', ROOT / 'knowledge',
                    '--format', 'all', '--inventory-json', '--diagnostics', '--threads', '2',
                    '--repository-scope', 'verification/remediation', '--lang', lang, '--out-dir', dest])
            require(sha(binary) == binary_hash, label + ': binary unchanged')
            report = read(dest, 'report.json')
            html_checks = verify_html((dest / 'report.html').read_text(), report)
            require(html_checks['reference_pairs'] > 0 if label != 'comments' else html_checks['reference_pairs'] == 0, label + ': HTML tabs and complete reference hunk reconstruction')
            reports[label] = report
            actions = [a for f in report['findings'] for a in f.get('recommended_actions', [])]
            concrete = [a for a in actions if a.get('code_examples')]
            ids = {a['action_id'] for a in concrete if a['action_id'].startswith('reference.')}
            require(ids == (set() if label == 'comments' else EXPECTED), label + ': exact mandatory reference set')
            if label == 'comments':
                require(not concrete, 'Comments/dependencies alone never select replacement code')
            else:
                require(all(f['location']['file'] in EXPECTED_PATHS[a['action_id']]
                            for f in report['findings'] for a in f.get('recommended_actions', [])
                            if a.get('code_examples') and a['action_id'] in EXPECTED), label + ': references stay bound to their own source family and role')
            for a in concrete:
                m = a.get('remediation', {})
                require(m.get('schema_version') == 2 and m.get('reference_only') is True and m.get('language') == 'en', 'Canonical advisory v2 metadata')
                require(m.get('applicability') == 'conditional' and m.get('unresolved_conditions'), 'Unknown deployments remain conditional')
                require(all(m.get(k) for k in ['prerequisites', 'cautions', 'validation', 'sources', 'capabilities']), 'Complete readable guidance')
                require(not any(k in m for k in ['recipe_id', 'message_id', 'capability_refs']), 'No private identity fields')
            sarif = read(dest, 'report.sarif')
            results = sarif['runs'][0]['results']
            require(len(results) == len(report['findings']), label + ': SARIF count')
            require(all(r.get('properties', {}).get('guidance') == f.get('recommended_actions', []) for r, f in zip(results, report['findings'])), label + ': complete occurrence guidance')
            require(not any('fixes' in r or 'artifactChanges' in r for r in results), label + ': no automatic patches')
            native = read(dest, 'scan.inventory.v1.json')
            require({a['legacy_id'] for a in native['legacy_associations']} == {f['finding_id'] for f in report['findings']}, label + ': native finding references')
            kb = read(dest, 'scan.knowledge.v2.json')
            require(kb['schema_version'] == 2 and kb['knowledge']['data_version'] == '0.6.1', label + ': knowledge v2 edition')
            require(all(sha(dest / name) == row['sha256'] and (dest / name).stat().st_size == row['bytes'] for name, row in kb['artifacts']['files'].items()), label + ': knowledge output hashes')
            require(not any('TASK099_SECRET_CANARY' in p.read_text() for p in dest.iterdir() if p.is_file()), label + ': synthetic source secret remains masked')
        en, ja = reports['en'].copy(), reports['ja'].copy()
        en.pop('generated_at'); ja.pop('generated_at')
        require(en == ja, 'EN/JA canonical machine equality and exact code')
        for name in ['report.sarif', 'cbom.json', 'dependency-sbom.json']:
            require(read(output / 'reports/en', name) == read(output / 'reports/ja', name), 'Locale-independent ' + name)
        command('kb-publishable', [binary, 'kb', 'validate', ROOT / 'knowledge', '--publishable'])
        command('policy-v2', [binary, 'scan', positive, '--rules-dir', ROOT / 'rules', '--kb-dir', ROOT / 'knowledge',
                '--format', 'json', '--inventory-json', '--policy-profile', 'migration-review-v2', '--threads', '2',
                '--repository-scope', 'verification/remediation', '--out-dir', output / 'reports/policy-v2'])
        require((output / 'reports/policy-v2/scan.assessment.v2.json').is_file(), 'Explicit v2 policy output')
        retired = scratch / 'retired'
        command('policy-v1-rejected', [binary, 'scan', positive, '--inventory-json', '--policy-profile', 'migration-review-v1', '--out-dir', retired], expected=1)
        require(not retired.exists(), 'Retired v1 evaluation rejected before output')
        require(hashes == {str(p.relative_to(output / 'inputs')): sha(p) for p in (output / 'inputs').rglob('*') if p.is_file()}, 'Static inputs unchanged')
        require(sha(binary) == binary_hash, 'Driven binary unchanged')
        receipt['source_after'] = source()
        require(receipt['source'] == receipt['source_after'], 'Checkout and skill sources unchanged during run')
        receipt['status'] = 'passed'
    except BaseException as error:
        receipt['status'] = 'failed'
        receipt['failure'] = f'{type(error).__name__}: {error}'
        raise
    finally:
        shutil.rmtree(scratch)
        receipt['scratch_removed'] = True
        receipt['finished_at'] = datetime.datetime.now(datetime.timezone.utc).isoformat()
        for p in sorted(output.rglob('*')):
            if p.is_file() and 'cargo-default' not in p.relative_to(output).parts and p.name != 'manifest.json':
                receipt['artifacts'][str(p.relative_to(output))] = sha(p)
        save()
        print(f'Evidence retained at {output}', flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path)
    args = parser.parse_args()
    run(args.binary.resolve() if args.binary else None)
