"""Fixed-source check receipts using existing configuration-specific Cargo caches."""
from pathlib import Path
import datetime, hashlib, importlib.util, json, os, shutil, subprocess, sys, time, tempfile, re

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / 'tasks/097/evidence/20261207-signatures-01'
sys.path.insert(0, str(ROOT / 'scripts'))
import evidence_identity

sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
def write(name, value):
    with (OUT/name).open('x') as f: json.dump(value, f, indent=2); f.write('\n')
def capture(tag):
    spec=importlib.util.spec_from_file_location('capture',ROOT/'tests/protocol/container_runner.py')
    mod=importlib.util.module_from_spec(spec);spec.loader.exec_module(mod)
    source=evidence_identity.source_identity(ROOT);dest=ROOT/f'target/task097-final-{tag}'
    bindings=mod.snapshot(ROOT,dest)
    write(f'capture-{tag}.json',dict(source=source,destination=str(dest),bindings=bindings))
    print(source,flush=True)
def run(tag,name,config,argv):
    cap=None if tag=='dev' else json.loads((OUT/f'capture-{tag}.json').read_text())
    cwd=ROOT if cap is None or config=='original' else Path(cap['destination'])
    source=evidence_identity.source_identity(ROOT)
    if cap:
        assert evidence_identity.same_source(source,cap['source'])
        assert all(sha(root/p)==h for root in [ROOT,Path(cap['destination'])] for p,h in cap['bindings'].items())
    cfg='default' if config=='original' else config
    cache=ROOT/'target/task095-clarity-builds'/cfg if cfg in ['default','all'] else ROOT/'target/task092-features'/cfg
    env=dict(os.environ,CARGO_TARGET_DIR=str(cache),CARGO_NET_OFFLINE='true',RUST_TEST_THREADS='2',CARGO_INCREMENTAL='0',CARGO_BUILD_JOBS='2')
    env.update(CARGO_PROFILE_DEV_DEBUG='0',CARGO_PROFILE_TEST_DEBUG='0')
    free=shutil.disk_usage(ROOT).free;assert free>5*1024**3+64*1024**2,'storage reserve unavailable'
    scratch=Path(tempfile.mkdtemp(prefix='q097-',dir='/private/var/tmp'))
    assert not scratch.is_symlink()
    env['TMPDIR']=str(scratch)
    binary=Path(env['CARGO_TARGET_DIR'])/'debug/pqc-scan';bh=sha(binary) if binary.exists() else None
    prefixes=[argv[i+1].replace('-','_')+'-' for i,a in enumerate(argv[:-1]) if a=='--test']
    testing=argv[:2]==['cargo','test'] and '--no-run' not in argv
    test_bins=lambda:{str(p):sha(p) for p in sorted((cache/'debug/deps').glob('*')) if testing and re.fullmatch(r'[A-Za-z0-9_]+-[0-9a-f]{16}',p.name) and (not prefixes or any(p.name.startswith(s) for s in prefixes)) and p.is_file() and not p.is_symlink() and os.access(p,os.X_OK)}
    before_tests=test_bins()
    started=datetime.datetime.now(datetime.timezone.utc).isoformat();clock=time.monotonic();log=OUT/f'{name}.log'
    with log.open('xb') as f:
        try:code=subprocess.run(argv,cwd=cwd,env=env,stdout=f,stderr=subprocess.STDOUT,timeout=1800).returncode
        except subprocess.TimeoutExpired:code=124
    after=evidence_identity.source_identity(ROOT);same=evidence_identity.same_source(source,after)
    if cap:same &= all(sha(root/p)==h for root in [ROOT,Path(cap['destination'])] for p,h in cap['bindings'].items())
    write(f'{name}.json',dict(command=argv,cwd=str(cwd),configuration=config,sourceBefore=source,sourceAfter=after,testBinariesBefore=before_tests,testBinariesAfter=test_bins(),contentUnchanged=same,capture=tag,startedAt=started,finishedAt=datetime.datetime.now(datetime.timezone.utc).isoformat(),seconds=time.monotonic()-clock,exit=code,logSha256=sha(log),binaryBefore=bh,binaryAfter=sha(binary) if binary.exists() else None,freeBytesBefore=free,freeBytesAfter=shutil.disk_usage(ROOT).free,environment={k:env[k] for k in ['CARGO_TARGET_DIR','CARGO_BUILD_JOBS','CARGO_NET_OFFLINE','RUST_TEST_THREADS','CARGO_INCREMENTAL','CARGO_PROFILE_DEV_DEBUG','CARGO_PROFILE_TEST_DEBUG','TMPDIR','PQC_TASK097_DRAFT'] if k in env},scratchCleanup='New isolated run-owned temporary directory removed after child exit; pre-existing system temporary paths untouched.'))
    shutil.rmtree(scratch)
    print(name,code,same,flush=True)
    if code or not same:raise SystemExit(code or 125)
if __name__=='__main__':
    if sys.argv[1]=='capture':capture(sys.argv[2])
    else:run(sys.argv[2],sys.argv[3],sys.argv[4],sys.argv[5:])
