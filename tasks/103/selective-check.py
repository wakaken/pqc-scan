#!/usr/bin/env python3
"""Attributable bounded sequential task103 checks; no scanned code execution."""
import datetime, hashlib, json, os, subprocess, sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'scripts'))
from evidence_identity import source_identity
out=ROOT/'tasks/103/evidence/selective-01'
out.mkdir(exist_ok=True)
name=sys.argv[1]
argv=sys.argv[2:]
env=dict(os.environ,CARGO_NET_OFFLINE='true',CARGO_INCREMENTAL='0',CARGO_PROFILE_DEV_DEBUG='0',CARGO_PROFILE_TEST_DEBUG='0',CARGO_BUILD_JOBS='2',RUST_TEST_THREADS='2')
config='all' if '--all-features' in argv else 'default'
env['CARGO_TARGET_DIR']=str(ROOT/'target/task095-clarity-builds'/config)
scopes=('Cargo.toml','Cargo.lock','rust-toolchain.toml','crates','rules','schemas','knowledge','shell/compact-report.test.cjs','tests/report-ui','.agents/skills/verify-pqc-scan')
before=source_identity(ROOT,scopes)
record=dict(argv=argv,cwd=str(ROOT),started_at=datetime.datetime.now(datetime.timezone.utc).isoformat(),source_before=before,configuration=config,environment={k:env[k] for k in ('CARGO_TARGET_DIR','CARGO_NET_OFFLINE','CARGO_INCREMENTAL','CARGO_PROFILE_DEV_DEBUG','CARGO_PROFILE_TEST_DEBUG','CARGO_BUILD_JOBS','RUST_TEST_THREADS')})
if (out/(name+'.json')).exists(): raise SystemExit('Refuse receipt overwrite')
with (out/(name+'.log')).open('xb') as stream:
    child=subprocess.run(argv,cwd=ROOT,env=env,stdout=stream,stderr=subprocess.STDOUT)
record.update(exit_code=child.returncode,source_after=source_identity(ROOT,scopes),finished_at=datetime.datetime.now(datetime.timezone.utc).isoformat(),log_sha256=hashlib.sha256((out/(name+'.log')).read_bytes()).hexdigest())
record['source_unchanged']=record['source_before']==record['source_after']
(out/(name+'.json')).write_text(json.dumps(record,indent=2)+'\n')
print(name,child.returncode,'source stable',record['source_unchanged'],flush=True)
raise SystemExit(child.returncode or (0 if record['source_unchanged'] else 2))
