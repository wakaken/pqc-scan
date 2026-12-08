"""Source-bound sequential validation using the established selected-source boundary."""
from pathlib import Path
import datetime, hashlib, importlib.util, json, os, platform, subprocess, sys, time
ROOT=Path(__file__).resolve().parents[2]; OUT=ROOT/'tasks/095/evidence/20261206-examples-01'
sys.path.insert(0,str(ROOT/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
def write(p,d): p.write_text(json.dumps(d,indent=2)+'\n')
def capture():
    spec=importlib.util.spec_from_file_location('capture',ROOT/'tests/protocol/container_runner.py');mod=importlib.util.module_from_spec(spec);spec.loader.exec_module(mod)
    before=evidence_identity.source_identity(ROOT);dest=ROOT/'target/task095-source-v1';bindings=mod.snapshot(ROOT,dest)
    value={'source':before,'destination':str(dest),'captureImplementation':'tests/protocol/container_runner.py:snapshot','captureImplementationSha256':sha(ROOT/'tests/protocol/container_runner.py'),'fileCount':len(bindings),'bytes':sum((dest/p).stat().st_size for p in bindings),'aggregateSha256':hashlib.sha256(json.dumps(bindings,sort_keys=True,separators=(',',':')).encode()).hexdigest(),'boundary':'Direct task definitions/guide/frozen integration inputs retained, historical records/evidence excluded; original task089/090 histories preserved.','contentUnchanged':evidence_identity.same_source(before,evidence_identity.source_identity(ROOT))}
    write(OUT/'capture-v1.json',value);write(OUT/'capture-paths-v1.json',list(bindings))
    env={'rustc':subprocess.check_output(['rustc','--version'],text=True).strip(),'cargo':subprocess.check_output(['cargo','--version'],text=True).strip(),'platform':platform.platform(),'toolchain':(ROOT/'rust-toolchain.toml').read_text(),'kbManifestSha256':sha(ROOT/'knowledge/manifest.json')}
    write(OUT/'environment-v1.json',env);print(value['source'])
def run():
    name,config,*argv=sys.argv[2:];cap=json.loads((OUT/'capture-v1.json').read_text());src=Path(cap['destination']);paths=json.loads((OUT/'capture-paths-v1.json').read_text());cwd=ROOT if config=='original' else src
    if config=='original':config='default'
    def aggregate(root):
        b={p:sha(root/p) for p in paths};return hashlib.sha256(json.dumps(b,sort_keys=True,separators=(',',':')).encode()).hexdigest()
    before=evidence_identity.source_identity(ROOT);assert evidence_identity.same_source(before,cap['source']);assert aggregate(ROOT)==aggregate(src)==cap['aggregateSha256']
    env=dict(os.environ,CARGO_TARGET_DIR=str(ROOT/'target/task092-features'/config),CARGO_NET_OFFLINE='true',RUST_TEST_THREADS='2')
    if config in ['tls','ssh','kex','combined']:env.update(CARGO_INCREMENTAL='0',CARGO_PROFILE_DEV_DEBUG='0',CARGO_PROFILE_TEST_DEBUG='0')
    log=OUT/(name+'.log');assert not log.exists();start=time.monotonic()
    with log.open('xb') as f:
        try:code=subprocess.run(argv,cwd=cwd,env=env,stdout=f,stderr=subprocess.STDOUT,timeout=1200).returncode
        except subprocess.TimeoutExpired:code=124
    after=evidence_identity.source_identity(ROOT);same=evidence_identity.same_source(before,after) and aggregate(ROOT)==aggregate(src)==cap['aggregateSha256']
    cli=Path(env['CARGO_TARGET_DIR'])/'debug/pqc-scan'
    write(OUT/(name+'.json'),dict(command=argv,configuration=config,cwd=str(cwd),environment={k:env[k] for k in ['CARGO_TARGET_DIR','CARGO_NET_OFFLINE','RUST_TEST_THREADS','CARGO_INCREMENTAL','CARGO_PROFILE_DEV_DEBUG','CARGO_PROFILE_TEST_DEBUG'] if k in env},environmentSha256=sha(OUT/'environment-v1.json'),captureSha256=sha(OUT/'capture-v1.json'),sourceBefore=before,sourceAfter=after,exit=code,seconds=time.monotonic()-start,contentUnchanged=same,log=log.name,logSha256=sha(log),cliSha256=sha(cli) if cli.is_file() else None))
    print(name,code,same,flush=True);sys.exit(code if same else 125)
if __name__=='__main__':
    if sys.argv[1]=='capture':capture()
    elif sys.argv[1]=='run':run()
