#!/usr/bin/env python3
"""Retained real-CLI evidence with exclusively synthetic secret fixtures."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
binary = Path(sys.argv[1]).resolve()
label = sys.argv[2]
inputs = OUT / ('inputs-' + label)
inputs.mkdir(exist_ok=False)
for name in ['id_rsa', 'id_ed25519_sk', 'server.key', 'privkey.pem', 'store.p12', 'store.PFX', 'store.bks', 'store.jks']:
    (inputs/name).write_text('-----BEGIN PRIVATE KEY-----\nRETIREMENT_CANARY_EXCLUDED\n-----END PRIVATE KEY-----\n')
(inputs/'mixed.txt').write_text('RS256\n-----BEGIN EC PRIVATE KEY-----\nRETIREMENT_CANARY_EMBEDDED\n-----END EC PRIVATE KEY-----\n')
(inputs/'api.py').write_text('from cryptography.hazmat.primitives.asymmetric import rsa\nkey = rsa.generate_private_key(public_exponent=65537, key_size=2048)\n')
(inputs/'sshd_config').write_text('HostKey /etc/ssh/ssh_host_rsa_key\n')
(inputs/'id_rsa.pub').write_text('ssh-rsa SYNTHETIC_PUBLIC_REFERENCE\n')
(inputs/'public.der').write_bytes((ROOT/'crates/pqc_scan_detectors/tests/fixtures/certificates/rsa2048.der').read_bytes())
runs = []
def run(args, name):
    command = [str(binary)] + [str(a) for a in args]
    result = subprocess.run(command, cwd=ROOT, capture_output=True)
    for stream, data in [('stdout', result.stdout), ('stderr', result.stderr)]:
        assert b'CANARY' not in data
        (OUT/(label+'-'+name+'-'+stream+'.log')).write_bytes(data)
    assert result.returncode == 0, result.stderr.decode()
    runs.append({'command':command, 'exit_code':result.returncode})
    return result
info = json.loads(run(['kb','info','--kb-dir',ROOT/'knowledge'], 'kb-info').stdout)
assert info['publication_admission'] == 'verified' and info['generated_default_rules']['digest_match']
run(['kb','validate',ROOT/'knowledge','--publishable'], 'kb-validate')
export = OUT/('exported-rules-'+label)
run(['kb','export-rules','--kb-dir',ROOT/'knowledge','--out-dir',export], 'kb-export')
assert {p.name:p.read_bytes() for p in (export/'default').glob('*.yml')} == {p.name:p.read_bytes() for p in (ROOT/'rules/default').glob('*.yml')}
for lang in ['en','ja']:
    reports = OUT/'reports'/label/lang
    run(['scan',inputs,'--format','all','--lang',lang,'--rules-dir',ROOT/'rules','--kb-dir',ROOT/'knowledge',
         '--out-dir',reports,'--diagnostics','--inventory-json','--repository-scope','synthetic/retirement',
         '--policy-profile','migration-review-v2','--cyclonedx-17','--include-non-scannable'],lang)
    for file in reports.iterdir():
        data=file.read_bytes()
        for forbidden in [b'CANARY',b'PRIVATE_KEY_RSA_HEADER',b'PRIVATE_KEY_PKCS8_HEADER',b'PRIVATE_KEY_OPENSSH_HEADER',b'CERT_P12_CONTAINER',b'private_key_marker',b'incident.private-key-rotation']:
            assert forbidden not in data, (file,forbidden)
    diag=json.loads((reports/'diagnostics.json').read_bytes())
    assert diag['coverage']['selected_files']==5 and diag['coverage']['excluded_enumerated_files']==8
    findings=json.loads((reports/'report.json').read_bytes())['findings']
    for name,rule in [('api.py','TS_PY_RSA_USAGE'),('sshd_config','SSH_CONFIG_HOSTKEY_RSA'),('id_rsa.pub','SSH_AUTHORIZED_KEYS_RSA'),('public.der','CERT_RSA_2048')]:
        assert any(f['location']['file']==name and f['rule_id']==rule for f in findings),(name,rule)
    assert len(list(reports.iterdir()))==13
single = OUT/('single-file-'+label)
run(['scan',inputs/'server.key','--rules-dir',ROOT/'rules','--out-dir',single,'--diagnostics','--require-complete','--include-non-scannable'], 'single')
diag=json.loads((single/'diagnostics.json').read_bytes())
assert diag['coverage']['selected_files']==0 and diag['coverage']['excluded_enumerated_files']==1
(OUT/('cli-acceptance-'+label+'.json')).write_text(json.dumps({'binary':str(binary),'binary_sha256':hashlib.sha256(binary.read_bytes()).hexdigest(),'commands':runs,'kb':info,'exports_byte_identical_to_rules':True,'all_exports_canary_free':True,'public_positive_controls_passed':True,'single_file_pre_read_excluded':True},indent=2)+'\n')
print(json.dumps({'variant':label,'commands_passed':len(runs),'all_exports_canary_free':True,'kb_rule_export_byte_parity':True}))
