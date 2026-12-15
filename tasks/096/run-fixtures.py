"""Execute only task096's fixed, reviewed offline TLS fixtures, never KB code."""
from pathlib import Path
import datetime, hashlib, json, subprocess, sys, uuid
ROOT=Path(__file__).resolve().parents[2]
OUT=ROOT/'tasks/096/evidence/20261207-tls-01'
FIX=ROOT/'tasks/096/fixtures'
GO='library/golang@sha256:5c88f55fef728fd89659bc38ec611b43cc2e8447fa0457ba854002eb95c487b7'
RUST='sha256:12d04ee9e5af5923299dba58fd7a3844235ecd8dad9c71abc96377ae9089c1b6'
SHA=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
def run(name,image,script,expected=0,expected_stderr=None,expected_output=None):
    inputs={str(p.relative_to(ROOT)):SHA(p) for p in sorted(FIX.rglob('*')) if p.is_file()}
    container='pqc-task096-'+uuid.uuid4().hex[:12]
    command=['docker','run','--rm','--name',container,'--pull=never','--network=none','--read-only','--cpus=2','--memory=2g','--pids-limit=256','--cap-drop=ALL','--security-opt=no-new-privileges','--label','pqc.task=096','--tmpfs','/tmp:rw,exec,size=1g','-v',str(FIX)+':/fixtures:ro','-i',image,'sh','-s']
    started=datetime.datetime.now(datetime.timezone.utc).isoformat()
    try:
        r=subprocess.run(command,input=script.encode(),stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=240)
    except subprocess.TimeoutExpired as e:
        r=subprocess.CompletedProcess(command,124,e.stdout or b'',e.stderr or b'')
    finally:
        cleanup=subprocess.run(['docker','rm','-f',container],capture_output=True)
    diagnostic_ok=(not name.startswith('rust-no-provider') or (b'could not find `aws_lc_rs` in `crypto`' in r.stderr and b'configured out' in r.stderr))
    diagnostic_ok &= expected_stderr is None or expected_stderr.encode() in r.stderr
    diagnostic_ok &= expected_output is None or expected_output.encode() in r.stdout+r.stderr
    for suffix,data in [('stdout',r.stdout),('stderr',r.stderr)]:
        with (OUT/f'{name}.{suffix}').open('xb') as f:f.write(data)
    result=dict(command=command,stdin=script,stdinSha256=hashlib.sha256(script.encode()).hexdigest(),inputs=inputs,startedAt=started,finishedAt=datetime.datetime.now(datetime.timezone.utc).isoformat(),exit=r.returncode,expectedExit=expected,passed=r.returncode==expected and diagnostic_ok,container=container,containerCleanupExit=cleanup.returncode,diagnosticAssertion=diagnostic_ok,stdoutSha256=SHA(OUT/f'{name}.stdout'),stderrSha256=SHA(OUT/f'{name}.stderr'),image=json.loads(subprocess.check_output(['docker','image','inspect',image]))[0]['Id'])
    assert inputs=={str(p.relative_to(ROOT)):SHA(p) for p in sorted(FIX.rglob('*')) if p.is_file()}
    with (OUT/f'{name}.json').open('x') as f:json.dump(result,f,indent=2);f.write('\n')
    print(name,r.returncode,'PASS' if result['passed'] else 'FAIL',flush=True)
    if not result['passed']: print(r.stdout.decode(),r.stderr.decode());raise SystemExit(1)
if __name__=='__main__':
 name=sys.argv[1]
 case=name.rsplit('-v',1)[0] if '-v' in name else name
 if name.startswith('go-'):
  run(name,GO,'set -eu\nexport GOTOOLCHAIN=local GOPROXY=off GOSUMDB=off GOMAXPROCS=2 GOCACHE=/tmp/gocache\ngo version\ncd /fixtures/go\ngo test -c -o /tmp/before.test ./before\nsha256sum /tmp/before.test\n/tmp/before.test -test.v\nsha256sum /tmp/before.test\ngo test -c -o /tmp/after.test ./after\nsha256sum /tmp/after.test\n/tmp/after.test -test.v\nsha256sum /tmp/after.test\n')
 elif name.startswith('rust-'):
  args={'rust-default':'','rust-ring':'--features ring-control','rust-no-prefer':'--no-default-features --features aws','rust-no-provider':'--no-default-features'}[case]
  setup='cp ring.Cargo.toml Cargo.toml\ncp ring.Cargo.lock Cargo.lock\n' if case=='rust-ring' else ''
  script='set -eu\nexport CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/tmp/target CARGO_INCREMENTAL=0\nrustc --version\ncargo --version\ncp -R /fixtures/rustls /tmp/fixture\ncd /tmp/fixture\n'+setup+'cargo test --locked --offline '+args+' --no-run\nfind /tmp/target/debug/deps -maxdepth 1 -type f -name \"task091_rustls_api_preflight-*\" -perm /111 -exec sha256sum {} +\ncargo test --locked --offline '+args+' -- --nocapture\nfind /tmp/target/debug/deps -maxdepth 1 -type f -name \"task091_rustls_api_preflight-*\" -perm /111 -exec sha256sum {} +\n'
  run(name,RUST,script,101 if case=='rust-no-provider' else 0)
 else:raise SystemExit('fixed case required')
