"""Execute fixed owned TLS fixtures only; no scanned project or KB code."""
from pathlib import Path
import datetime, hashlib, json, subprocess, sys, uuid
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / 'tasks/098/evidence/20261207-openssl-01'
FIX = ROOT / 'tasks/098/fixtures'
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
def run(name, image, script, expected=0, required=()):
    inputs = {str(p.relative_to(ROOT)): sha(p) for p in sorted(FIX.rglob('*')) if p.is_file()}
    container = 'pqc-task098-' + uuid.uuid4().hex[:12]
    argv = ['docker', 'run', '--rm', '--name', container, '--pull=never', '--network=none', '--read-only', '--cpus=2', '--memory=2g', '--pids-limit=256', '--cap-drop=ALL', '--security-opt=no-new-privileges', '--label', 'pqc.task=098', '--tmpfs', '/tmp:rw,exec,size=1g', '-e', 'PYTHONDONTWRITEBYTECODE=1', '-e', 'DOTNET_CLI_TELEMETRY_OPTOUT=1', '-e', 'DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1', '-e', 'DOTNET_CLI_HOME=/tmp/dotnet-home', '-v', str(FIX) + ':/fixtures:ro', '-i', image, 'sh', '-s']
    started = datetime.datetime.now(datetime.timezone.utc).isoformat()
    try:
        r = subprocess.run(argv, input=script.encode(), capture_output=True, timeout=240)
    except subprocess.TimeoutExpired as e:
        r = subprocess.CompletedProcess(argv, 124, e.stdout or b'', e.stderr or b'')
    finally:
        cleanup = subprocess.run(['docker','rm','-f',container],capture_output=True)
    assertion = all(s.encode() in r.stdout + r.stderr for s in required)
    for suffix, data in [('stdout',r.stdout),('stderr',r.stderr)]:
        with (OUT / (name + '.' + suffix)).open('xb') as f: f.write(data)
    record = dict(command=argv, stdin=script, stdinSha256=hashlib.sha256(script.encode()).hexdigest(), inputs=inputs, startedAt=started, finishedAt=datetime.datetime.now(datetime.timezone.utc).isoformat(), exit=r.returncode, expectedExit=expected, assertions=required, passed=r.returncode==expected and assertion, image=json.loads(subprocess.check_output(['docker','image','inspect',image]))[0]['Id'], stdoutSha256=sha(OUT/(name+'.stdout')), stderrSha256=sha(OUT/(name+'.stderr')), containerCleanupExit=cleanup.returncode)
    with (OUT/(name+'.json')).open('x') as f: json.dump(record,f,indent=2); f.write('\n')
    assert inputs == {str(p.relative_to(ROOT)):sha(p) for p in sorted(FIX.rglob('*')) if p.is_file()}
    print(name, r.returncode, record['passed'], flush=True)
    if not record['passed']: print(r.stdout.decode(),r.stderr.decode()); raise SystemExit(1)
if __name__ == '__main__':
    name=sys.argv[1]
    native='library/ruby@sha256:edf1f6e936dc8b8c82ae06dee6ff9e473867eed1768a3b9650dba9a25863242a'
    ruby='sha256:9b9dfd8a7d83b2c79deda2da35964737fb378820f8775ecf92563041ee832e9f'
    if name.startswith('native-environment'):
        run(name,native,'set -eu\ngcc -Wall -Wextra -Werror /fixtures/native/environment.c -o /tmp/env-c -lssl -lcrypto\ng++ -x c++ -Wall -Wextra -Werror /fixtures/native/environment.c -o /tmp/env-cxx -lssl -lcrypto\nsha256sum /tmp/env-c /tmp/env-cxx /usr/include/openssl/opensslv.h /usr/include/openssl/ssl.h\n/tmp/env-c\n/tmp/env-cxx\nsha256sum /tmp/env-c /tmp/env-cxx\n',required=['compiled headers: OpenSSL 3.5.4','linked runtime: OpenSSL 3.5.4'])
    elif name.startswith('environment'):
        run(name,ruby,'ruby /fixtures/environment.rb\n',required=['openssl gem 4.0.0','linked OpenSSL 3.5.4','openssl.so'])
    elif name.startswith('native-controls'):
        run(name,native,'set -eu\ngcc -Wall -Wextra -Werror /fixtures/native/controls.c -o /tmp/control-c -lssl -lcrypto\ng++ -x c++ -Wall -Wextra -Werror /fixtures/native/controls.c -o /tmp/control-cxx -lssl -lcrypto\nsha256sum /tmp/control-c /tmp/control-cxx\n/tmp/control-c\n/tmp/control-cxx\nsha256sum /tmp/control-c /tmp/control-cxx\n',required=['unavailable provider rejected','restricted backend rejected'])
    elif name.startswith('restricted-ruby'):
        run(name,ruby,'OPENSSL_CONF=/fixtures/restricted.cnf ruby /fixtures/restricted.rb\n',required=['restricted backend rejected'])
    elif name.startswith('old-wrapper'):
        run(name,native,'set -eu\nruby /fixtures/wrapper-negative.rb old\n',required=['old wrapper rejected'])
    elif name.startswith('missing-getter'):
        run(name,ruby,'ruby /fixtures/wrapper-negative.rb getter /tmp/ca 443 localhost\n',expected=1,required=['unavailable group observation'])
    else:
        family='native' if name.startswith('native') else 'ruby'
        script='set -eu\nFAMILY='+family+' ruby /fixtures/check.rb\n'
        run(name,native if family=='native' else ruby,script,required=['after-cxx/positive' if family=='native' else 'after-ruby/positive','unsupportedgroup','hostname','nonoverlap','no suitable key share'])
