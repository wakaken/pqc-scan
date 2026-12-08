"""Execute fixed owned signature fixtures only; no scanned project or KB code."""
from pathlib import Path
import datetime, hashlib, json, subprocess, sys, uuid
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / 'tasks/097/evidence/20261207-signatures-01'
FIX = ROOT / 'tasks/097/fixtures'
PYCA = 'sha256:35ce61e64e1d62eef8a392860521901d1bd5c84b9d9cebe25e72ede1eaca0b3d'
DOTNET = 'mcr.microsoft.com/dotnet/sdk@sha256:1c9afeabb5a1f5456a722ba5d3df679a8330958627b9e57400796fc3054e745b'
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
def run(name, image, script, expected=0, required=()):
    inputs = {str(p.relative_to(ROOT)): sha(p) for p in sorted(FIX.rglob('*')) if p.is_file()}
    container = 'pqc-task097-' + uuid.uuid4().hex[:12]
    argv = ['docker', 'run', '--rm', '--name', container, '--pull=never', '--network=none', '--read-only', '--cpus=2', '--memory=2g', '--pids-limit=256', '--cap-drop=ALL', '--security-opt=no-new-privileges', '--label', 'pqc.task=097', '--tmpfs', '/tmp:rw,exec,size=1g', '-e', 'PYTHONDONTWRITEBYTECODE=1', '-e', 'DOTNET_CLI_TELEMETRY_OPTOUT=1', '-e', 'DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1', '-e', 'DOTNET_CLI_HOME=/tmp/dotnet-home', '-v', str(FIX) + ':/fixtures:ro', '-i', image, 'sh', '-s']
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
    if name.startswith('python-positive'):
        run(name,PYCA,'set -eu\npython /fixtures/python/check.py\npython -m pip freeze --all\nfind /usr/local/lib/python3.12/site-packages/cryptography -type f -name "*.so" -exec sha256sum {} +\n',required=['ML-DSA-65 generation/sign/public-only verify passed','invalid-public-encoding'])
    elif name.startswith('dotnet-positive'):
        run(name,DOTNET,'set -eu\ncp -R /fixtures/dotnet /tmp/example\ncd /tmp/example\ndotnet --info\ncat /etc/alpine-release\napk list --installed libcrypto3\nsha256sum /usr/lib/libcrypto.so.3\nfor stage in before after; do\n dotnet restore "$stage/Example.csproj" --configfile NuGet.Config --locked-mode\n dotnet build "$stage/Example.csproj" --no-restore -c Release\n sha256sum "$stage/bin/Release/net10.0/Example.dll"\n dotnet "$stage/bin/Release/net10.0/Example.dll"\n sha256sum "$stage/bin/Release/net10.0/Example.dll"\n cat "$stage/packages.lock.json"\ndone\n',required=['ML-DSA-65 keygen/sign/public-only verify: PASS','RSA-PSS sign/public-only verify: PASS'])
    else: raise SystemExit('fixed case required')
