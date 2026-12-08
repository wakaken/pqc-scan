"""Final-source checks, using the established confined source snapshot boundary."""
from pathlib import Path
import hashlib, importlib.util, json, os, platform, shutil, subprocess, sys, time

ROOT=Path(__file__).resolve().parents[2]
OUT=ROOT/'tasks/095/evidence/20261206-source-preserving-02'
sys.path.insert(0,str(ROOT/'scripts'))
import evidence_identity
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
def write(path,value):
    with path.open('x') as f: json.dump(value,f,indent=2);f.write('\n')
def source(): return evidence_identity.source_identity(ROOT)
def capture(tag):
    spec=importlib.util.spec_from_file_location('capture',ROOT/'tests/protocol/container_runner.py')
    mod=importlib.util.module_from_spec(spec);spec.loader.exec_module(mod)
    before=source();dest=ROOT/f'target/task095-revision-source-{tag}'
    bindings=mod.snapshot(ROOT,dest)
    write(OUT/f'capture-{tag}.json',dict(source=before,destination=str(dest),bindings=bindings,
        implementationSha256=sha(ROOT/'tests/protocol/container_runner.py'),bytes=sum((dest/p).stat().st_size for p in bindings),
        toolVersions={name:subprocess.check_output([name,'--version'],text=True).strip() for name in ['rustc','cargo']},
        boundary='Original historical task089/090 paths preserved; selected snapshot retains direct task definitions/guide and frozen integration inputs, excludes historical task evidence.'))
    assert evidence_identity.same_source(before,source())
    print(before,flush=True)
def run(tag,name,config,argv):
    cap=json.loads((OUT/f'capture-{tag}.json').read_text());src=Path(cap['destination'])
    for root in [ROOT,src]:
        assert all(sha(root/p)==h for p,h in cap['bindings'].items()),'captured input changed'
    before=source();assert evidence_identity.same_source(before,cap['source'])
    cwd=ROOT if config=='original' else src
    target='default' if config=='original' else config
    env=dict(os.environ,CARGO_TARGET_DIR=str(ROOT/'target/task092-features'/target),CARGO_NET_OFFLINE='true',RUST_TEST_THREADS='2')
    if target in ['tls','ssh','kex','combined']:
        env.update(CARGO_INCREMENTAL='0',CARGO_PROFILE_DEV_DEBUG='0',CARGO_PROFILE_TEST_DEBUG='0')
    cli=Path(env['CARGO_TARGET_DIR'])/'debug/pqc-scan'
    binary_before=sha(cli) if cli.is_file() else None
    free=shutil.disk_usage(ROOT).free
    assert free>=5*1024**3+256*1024**2,'insufficient reserve for this stage'
    log=OUT/f'{name}.log';started=time.monotonic()
    with log.open('xb') as f:
        try:code=subprocess.run(argv,cwd=cwd,env=env,stdout=f,stderr=subprocess.STDOUT,timeout=1800).returncode
        except subprocess.TimeoutExpired:code=124
    same=evidence_identity.same_source(before,source()) and all(sha(ROOT/p)==h and sha(src/p)==h for p,h in cap['bindings'].items())
    write(OUT/f'{name}.json',dict(command=argv,cwd=str(cwd),configuration=config,
        environment={k:env[k] for k in ['CARGO_TARGET_DIR','CARGO_NET_OFFLINE','RUST_TEST_THREADS','CARGO_INCREMENTAL','CARGO_PROFILE_DEV_DEBUG','CARGO_PROFILE_TEST_DEBUG'] if k in env},
        sourceBefore=before,sourceAfter=source(),capture=f'capture-{tag}.json',exit=code,seconds=time.monotonic()-started,
        contentUnchanged=same,logSha256=sha(log),binarySha256Before=binary_before,binarySha256After=sha(cli) if cli.is_file() else None,
        freeBytesBefore=free,freeBytesAfter=shutil.disk_usage(ROOT).free,toolchain=(ROOT/'rust-toolchain.toml').read_text(),platform=platform.platform()))
    print(name,code,same,flush=True)
    if code or not same:raise SystemExit(code if code else 125)
if __name__=='__main__':
    if sys.argv[1]=='capture':capture(sys.argv[2])
    else:run(sys.argv[2],sys.argv[3],sys.argv[4],sys.argv[5:])
