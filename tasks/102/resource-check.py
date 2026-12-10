"""Frozen task091 resource observations; owned copied-source clocks, never product edits."""
from pathlib import Path
import datetime, hashlib, io, json, os, platform, re, shutil, statistics, subprocess, sys, tarfile, time

R = Path(__file__).resolve().parents[2]
E = R / 'tasks/102/evidence/20261208-integrated-01'
T = R / 'target/task102-resources'
sys.path.insert(0, str(R / 'scripts'))
import evidence_identity

def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def save(p, v):
    p.parent.mkdir(parents=True, exist_ok=True)
    with p.open('x') as f: json.dump(v, f, indent=2); f.write('\n')
def hashes(p): return {str(q.relative_to(p)): sha(q) for q in sorted(p.rglob('*')) if q.is_file()}

ORIGINAL = '    scan_cmd_with_progress(args, stdout, stderr, None)'
COLLECTOR = '''    // Task102 copied-source collector: timestamps only, no source or KB values.
    if std::env::var_os("TASK102_STAGE_CLOCK").is_none() {
        return scan_cmd_with_progress(args, stdout, stderr, None);
    }
    let clock = std::time::Instant::now();
    let observe = |event| {
        let name = match event {
            pipeline::ScanProgress::Enumerating => Some("enumerating"),
            pipeline::ScanProgress::Inspecting { processed: 0, .. } => Some("inspecting"),
            pipeline::ScanProgress::Aggregating => Some("aggregating"),
            pipeline::ScanProgress::WritingReports => Some("writing"),
            _ => None,
        };
        if let Some(name) = name {
            eprintln!("TASK102_STAGE {} {}", name, clock.elapsed().as_nanos());
        }
    };
    let result = scan_cmd_with_progress(args, stdout, stderr, Some(&observe));
    eprintln!("TASK102_STAGE exit {}", clock.elapsed().as_nanos());
    result'''

def prepare():
    assert shutil.disk_usage(R).free > 7 * 1024**3
    T.mkdir(exist_ok=False)
    source = evidence_identity.source_identity(R)
    archive = subprocess.check_output(['git', 'archive', 'HEAD', 'Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', 'crates', 'knowledge', 'rules', 'schemas'], cwd=R)
    b = T / 'baseline'; b.mkdir()
    with tarfile.open(fileobj=io.BytesIO(archive)) as tf: tf.extractall(b, filter='data')
    c = T / 'candidate'; c.mkdir()
    for p in ['Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', 'crates', 'knowledge', 'rules', 'schemas']:
        q = R / p
        if q.is_dir(): shutil.copytree(q, c / p, ignore=shutil.ignore_patterns('__pycache__'))
        else: shutil.copy2(q, c / p)
    snapshots = {}
    for kind, root in [('baseline', b), ('candidate', c)]:
        before = hashes(root)
        p = root / 'crates/pqc_scan_cli/src/main.rs'; text = p.read_text()
        assert text.count(ORIGINAL) == 1
        p.write_text(text.replace(ORIGINAL, COLLECTOR))
        snapshots[kind] = dict(uninstrumented=before, instrumented=hashes(root), changes=['crates/pqc_scan_cli/src/main.rs'])
    inputs = E / 'resource-inputs'; inputs.mkdir()
    fixture = (R / 'tasks/101/evidence/20261208-guidance-01/focused-inputs/middleware/ssh-client/ssh_config').read_bytes()
    for n in [0, 1, 20, 200]:
        root = inputs / str(n); root.mkdir()
        (root / 'benign.cjs').write_text('const benign = 1;\n')
        for i in range(n):
            d=root / f'case_{i:03}'; d.mkdir(); (d / 'ssh_config').write_bytes(fixture)
    mixed = inputs / 'mixed'; shutil.copytree(R / 'tasks/101/evidence/20261208-guidance-01/focused-inputs', mixed)
    save(E / 'resource-plan.json', dict(date=datetime.datetime.now(datetime.timezone.utc).isoformat(), source=source,
        baseline='Exact HEAD pre-remediation product source, not a new branch/worktree', snapshots=snapshots,
        collectorReplacement=dict(original=ORIGINAL, collector=COLLECTOR), inputs=hashes(inputs),
        occurrenceCounts=[0,1,20,200], expectedRepeatedTuples={str(n):[['SSH_DH_GROUP1',f'case_{i:03}/ssh_config',1,15] for i in range(n)] for n in [0,1,20,200]},
        mixed='Fixed 36 files:15 families/21 role-language subcases plus controls; static only',
        protocol='tasks/091/VERIFICATION-PROTOCOL.md#frozen-beforeafter-resource-and-compatibility-procedure',
        order='one warmup per binary/input, then three ABBA cycles for every input; baseline,candidate,candidate,baseline',
        configuration=dict(toolchain=(R/'rust-toolchain.toml').read_text(), features='default', profile='dev debug0 incremental0', threads=2,
                           host=platform.platform(), machine=platform.machine(), cache='separate external-KB cache per version; warmup then warm; not cold'),
        measurement=dict(process='/usr/bin/time -l; peak RSS bytes on macOS; Python monotonic elapsed seconds; raw stderr retained',
                         stages='Actual CLI observer stamps: rule+KB startup, enumeration+threadpool, inspection, aggregation+guidance+protection, report serialization+provenance. No finer attribution claimed.'),
        bounds=dict(retainedBytes=100*1024**2, reserveBytes=5*1024**3, peakAdditionalEstimateBytes=2*1024**3),
        cleanup='Only run-owned repeated outputs are disposable after hashes/assertions secured; canonical output per source/input retained; raw samples retained. Shared/historical caches untouched.',
        interpretation='No post-hoc numeric pass gate; bounded effect observation, not representative performance research. Individual detection/identity differences require dispositions.'))
    print('Prepared fixed copies, inputs and plan; no build or measurement yet.')

def build(kind):
    plan=json.loads((E/'resource-plan.json').read_text()); root=T/kind
    assert hashes(root)==plan['snapshots'][kind]['instrumented']
    assert shutil.disk_usage(R).free > 5*1024**3 + 512*1024**2
    env=dict(os.environ,CARGO_TARGET_DIR=str(T/'cache'),CARGO_NET_OFFLINE='true',CARGO_INCREMENTAL='0',CARGO_BUILD_JOBS='2',CARGO_PROFILE_DEV_DEBUG='0',CARGO_PROFILE_TEST_DEBUG='0')
    command=['cargo','build','--locked','--bin','pqc-scan']; log=E/f'resource-build-{kind}.log'; start=time.monotonic()
    with log.open('xb') as f: code=subprocess.run(command,cwd=root,env=env,stdout=f,stderr=subprocess.STDOUT,timeout=1200).returncode
    assert code==0, code
    binary=T/(kind+'-instrumented'); shutil.copy2(T/'cache/debug/pqc-scan',binary)
    save(E/f'resource-build-{kind}.json',dict(command=command,cwd=str(root),environment={k:env[k] for k in ['CARGO_TARGET_DIR','CARGO_NET_OFFLINE','CARGO_INCREMENTAL','CARGO_BUILD_JOBS','CARGO_PROFILE_DEV_DEBUG','CARGO_PROFILE_TEST_DEBUG']},exit=code,seconds=time.monotonic()-start,logSha256=sha(log),binary=str(binary),binarySha256=sha(binary),sourceCopyUnchanged=hashes(root)==plan['snapshots'][kind]['instrumented'],productionSource=evidence_identity.source_identity(R)))
    print('Built',kind,sha(binary),flush=True)

def stripped(v):
    v=json.loads(json.dumps(v));v.pop('generated_at',None)
    for f in v['findings']: f.pop('recommended_actions',None)
    return v

def measure():
    plan=json.loads((E/'resource-plan.json').read_text());source=evidence_identity.source_identity(R)
    assert source==plan['source'] and hashes(E/'resource-inputs')==plan['inputs']
    binaries={k:T/(k+'-instrumented') for k in ['baseline','candidate']}
    bh={k:sha(p) for k,p in binaries.items()}
    for k in binaries:
        assert bh[k]==json.loads((E/f'resource-build-{k}.json').read_text())['binarySha256']
        assert hashes(T/k)==plan['snapshots'][k]['instrumented']
        assert hashes(T/k/'rules')==hashes(R/'rules')
    samples=[];canonical={};differences={}
    raw=E/'resource-raw';raw.mkdir()
    tmp=T/'samples';tmp.mkdir()
    def drive(case,kind,number,clock=True):
        binary=binaries[kind];dest=tmp/f'{case}-{kind}-{number}'
        argv=[str(binary),'scan',str(E/'resource-inputs'/case),'--rules-dir',str(R/'rules'),'--kb-dir',str(T/kind/'knowledge'),'--threads','2','--max-file-size-mib','2','--format','json','--out-dir',str(dest)]
        env=dict(os.environ,XDG_CACHE_HOME=str(T/'kb-cache'/kind))
        if clock:env['TASK102_STAGE_CLOCK']='1'
        else:env.pop('TASK102_STAGE_CLOCK',None)
        log=raw/f'{case}-{kind}-{number}.stderr';out=raw/f'{case}-{kind}-{number}.stdout'
        started=datetime.datetime.now(datetime.timezone.utc).isoformat();tick=time.monotonic()
        with log.open('xb') as err,out.open('xb') as stdout:
            proc=subprocess.run(['/usr/bin/time','-l',*argv],cwd=R,env=env,stdout=stdout,stderr=err,timeout=180)
        elapsed=time.monotonic()-tick;stderr=log.read_text();assert proc.returncode==0,(case,kind,number,stderr)
        assert sha(binary)==bh[kind]
        data=json.loads((dest/'report.json').read_text())
        tuples=sorted([f['rule_id'],f['location']['file'],f['location']['line'],f['location']['column']] for f in data['findings'])
        if case!='mixed':assert tuples==sorted(plan['expectedRepeatedTuples'][case]),(case,kind,len(tuples))
        stages={k:int(n) for k,n in re.findall(r'^TASK102_STAGE (\w+) (\d+)$',stderr,re.M)}
        if clock:
            assert list(stages)==['enumerating','inspecting','aggregating','writing','exit'],stages
            bounds=[0,*stages.values()];assert bounds==sorted(bounds)
            durations={name:(b-a)/1e9 for name,a,b in zip(['rule_kb_startup','enumeration_threadpool','inspection','aggregation_guidance_protection','serialization_provenance'],bounds,bounds[1:])}
        else:assert not stages;durations={}
        rss=re.search(r'^\s*(\d+)\s+maximum resident set size$',stderr,re.M);assert rss
        row=dict(case=case,kind=kind,number=number,command=['/usr/bin/time','-l',*argv],startedAt=started,exit=proc.returncode,
                 elapsedSeconds=elapsed,peakRssBytes=int(rss.group(1)),stageSeconds=durations,binaryBefore=bh[kind],binaryAfter=sha(binary),
                 stdoutSha256=sha(out),stderrSha256=sha(log),outputFiles={p.name:dict(bytes=p.stat().st_size,sha256=sha(p)) for p in dest.iterdir() if p.is_file()},
                 findingCount=len(tuples),tupleSha256=hashlib.sha256(json.dumps(tuples).encode()).hexdigest(),
                 cache='Warmup0 initializes external KB cache; measured1..12 use warmed version-specific cache; off sample only measures collector equivalence')
        samples.append(row)
        save(raw/f'{case}-{kind}-{number}.json',row)
        key=(case,kind)
        if key not in canonical:
            keep=E/'resource-canonical'/f'{case}-{kind}';keep.parent.mkdir(exist_ok=True);shutil.move(str(dest),keep)
            canonical[key]=data
        else:
            assert stripped(data)==stripped(canonical[key]),'Semantic output changed across identical repeated invocations'
            # This path was created above for this child, which has exited. Hashes/raw receipt secured.
            shutil.rmtree(dest)
        return data
    for case in ['0','1','20','200','mixed']:
        for kind in ['baseline','candidate']:drive(case,kind,0)
        # Source-bound A/B of the collector itself, distinct from timing samples.
        for kind in ['baseline','candidate']:
            unobserved=drive(case,kind,'off',False)
            observed=json.loads(json.dumps(canonical[(case,kind)]));unobserved.pop('generated_at',None);observed.pop('generated_at',None)
            assert unobserved==observed,'Collector altered output'
        for cycle in range(3):
            for pos,kind in enumerate(['baseline','candidate','candidate','baseline']):drive(case,kind,1+cycle*4+pos)
        before=canonical[(case,'baseline')];after=canonical[(case,'candidate')]
        differences[case]=dict(legacyFactsEqual=stripped(before)==stripped(after),baselineFindings=len(before['findings']),candidateFindings=len(after['findings']))
        if case!='mixed':assert stripped(before)==stripped(after),'Unexpected repeated-input legacy fact difference'
        save(E/f'resource-difference-{case}.json',dict(before=stripped(before),after=stripped(after),**differences[case]))
        print('Measured',case,differences[case],flush=True)
    summary={}
    for case in ['0','1','20','200','mixed']:
        summary[case]={}
        for kind in ['baseline','candidate']:
            rows=[r for r in samples if r['case']==case and r['kind']==kind and isinstance(r['number'],int) and r['number']>0]
            assert len(rows)==6
            metrics={key:[r[key] for r in rows] for key in ['elapsedSeconds','peakRssBytes']}
            metrics.update({key:[r['stageSeconds'][key] for r in rows] for key in rows[0]['stageSeconds']})
            summary[case][kind]={key:dict(n=len(values),median=statistics.median(values),min=min(values),max=max(values)) for key,values in metrics.items()}
    assert evidence_identity.source_identity(R)==source and hashes(E/'resource-inputs')==plan['inputs']
    save(E/'resource-measurements.json',dict(source=source,planSha256=sha(E/'resource-plan.json'),helperSha256=sha(Path(__file__)),binaries=bh,samples=samples,summary=summary,differences=differences,
        limitations=['Development-profile local bounded observations, not release performance or representative corpus results.','Observer times are actual coarse phase boundaries; aggregate includes normalization, selection, snippets, redaction and native construction.','Process time includes CLI initialization and operating-system scheduling; stage clocks cover scan_cmd only.','No cache-cold claim. No numerical release threshold invented.'],
        cleanup='Only fresh repeat output directories removed after each child exit and secured raw receipt; canonical outputs, raw samples, frozen inputs retained. No existing or historical cache removed.'))
    print('Complete:80 measured/warmup/off processes;60 actual ABBA samples')

if __name__ == '__main__':
    if sys.argv[1]=='prepare': prepare()
    elif sys.argv[1]=='build': build(sys.argv[2])
    elif sys.argv[1]=='measure': measure()
