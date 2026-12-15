"""Source-bound final checks using the approved selected-source boundary."""
from pathlib import Path
import datetime,hashlib,importlib.util,json,os,shutil,subprocess,sys,tempfile,time

ROOT=Path(__file__).resolve().parents[2]
OUT=ROOT/'tasks/100/evidence/20261208-public-guidance-01/final'
sys.path.insert(0,str(ROOT/'scripts'))
import evidence_identity
SHA=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
def save(path,value):
    with path.open('x') as f:json.dump(value,f,indent=2);f.write('\n')
def capture(tag):
    spec=importlib.util.spec_from_file_location('snapshot',ROOT/'tests/protocol/container_runner.py')
    mod=importlib.util.module_from_spec(spec);spec.loader.exec_module(mod)
    dest=ROOT/('target/task100-public-final-'+tag)
    source=evidence_identity.source_identity(ROOT)
    bindings=mod.snapshot(ROOT,dest)
    save(OUT/('capture-'+tag+'.json'),dict(source=source,destination=str(dest),bindings=bindings,boundary='Approved selected source: direct task definitions and frozen integration inputs included; historical records excluded. Known original-root task_ids failure remains distinct.'))
    print(tag,source,flush=True)
def run(tag,name,config,args):
    cap=json.loads((OUT/('capture-'+tag+'.json')).read_text());cwd=Path(cap['destination'])
    before=evidence_identity.source_identity(ROOT);assert evidence_identity.same_source(before,cap['source'])
    assert all(SHA(root/p)==h for root in [ROOT,cwd] for p,h in cap['bindings'].items())
    cache=ROOT/'target/task095-clarity-builds'/config if config in ['default','all'] else ROOT/'target/task092-features'/config
    assert shutil.disk_usage(ROOT).free>5*1024**3+128*1024**2
    scratch=Path(tempfile.mkdtemp(prefix='q100-',dir='/private/var/tmp'))
    env=dict(os.environ,CARGO_TARGET_DIR=str(cache),CARGO_NET_OFFLINE='true',CARGO_INCREMENTAL='0',CARGO_BUILD_JOBS='2',CARGO_PROFILE_DEV_DEBUG='0',CARGO_PROFILE_TEST_DEBUG='0',RUST_TEST_THREADS='2',TMPDIR=str(scratch))
    env.pop('PQC_TASK099_DRAFT',None)
    binary=cache/'debug/pqc-scan';binary_before=SHA(binary) if binary.exists() else None
    def test_bins():
        import re
        return {str(p):SHA(p) for p in sorted((cache/'debug/deps').glob('*')) if p.is_file() and not p.is_symlink() and os.access(p,os.X_OK) and re.fullmatch(r'[A-Za-z0-9_]+-[0-9a-f]{16}',p.name)} if args[:2]==['cargo','test'] else {}
    bins_before=test_bins();started=datetime.datetime.now(datetime.timezone.utc).isoformat();clock=time.monotonic();log=OUT/(name+'.log')
    with log.open('xb') as f:
        try:code=subprocess.run(args,cwd=cwd,env=env,stdout=f,stderr=subprocess.STDOUT,timeout=1800).returncode
        except subprocess.TimeoutExpired:code=124
    after=evidence_identity.source_identity(ROOT)
    stable=evidence_identity.same_source(before,after) and all(SHA(root/p)==h for root in [ROOT,cwd] for p,h in cap['bindings'].items())
    save(OUT/(name+'.json'),dict(command=args,cwd=str(cwd),configuration=config,sourceBefore=before,sourceAfter=after,contentUnchanged=stable,capture=tag,startedAt=started,finishedAt=datetime.datetime.now(datetime.timezone.utc).isoformat(),seconds=time.monotonic()-clock,exit=code,logSha256=SHA(log),binaryBefore=binary_before,binaryAfter=SHA(binary) if binary.exists() else None,testBinariesBefore=bins_before,testBinariesAfter=test_bins(),environment={k:env[k] for k in ['CARGO_TARGET_DIR','CARGO_NET_OFFLINE','CARGO_INCREMENTAL','CARGO_BUILD_JOBS','CARGO_PROFILE_DEV_DEBUG','CARGO_PROFILE_TEST_DEBUG','RUST_TEST_THREADS','TMPDIR']},scratchCleanup='Only this new task100 temporary directory removed after child exit.'))
    shutil.rmtree(scratch);print(name,code,stable,flush=True)
    if code or not stable:raise SystemExit(code or 125)
if __name__=='__main__':
    if sys.argv[1]=='capture':capture(sys.argv[2])
    else:run(sys.argv[2],sys.argv[3],sys.argv[4],sys.argv[5:])
