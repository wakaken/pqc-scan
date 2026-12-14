"""Canonical cross-format phase/size observations and deterministic KB package sizes."""
from pathlib import Path
import datetime, gzip, hashlib, io, json, os, re, subprocess, sys, tarfile, time
R=Path(__file__).resolve().parents[2];E=R/'tasks/102/evidence/20261208-integrated-01';T=R/'target/task102-resources'
sys.path.insert(0,str(R/'tasks/102'));import importlib
res=importlib.import_module('resource-check')
sha=res.sha;save=res.save
def archive(entries):
    output=io.BytesIO()
    with gzip.GzipFile(filename='',fileobj=output,mode='wb',mtime=0) as gz:
        with tarfile.open(fileobj=gz,mode='w',format=tarfile.USTAR_FORMAT) as tf:
            for name,data in sorted(entries.items()):
                h=tarfile.TarInfo(name);h.size=len(data);h.mode=0o644;h.mtime=0;tf.addfile(h,io.BytesIO(data))
    return dict(bytes=len(output.getvalue()),sha256=hashlib.sha256(output.getvalue()).hexdigest(),format='USTAR/gzip mtime0 uid/gid0 sorted names; measurement package only, not a release archive')
def main():
    plan=json.loads((E/'resource-plan.json').read_text())
    assert res.hashes(E/'resource-inputs')==plan['inputs']
    save(E/'resource-size-plan.json',dict(date=datetime.datetime.now(datetime.timezone.utc).isoformat(),source=plan['source'],resourcePlanSha256=sha(E/'resource-plan.json'),
        cases=['0','1','20','200','mixed'],versions=['baseline','candidate'],format='all',lang='en',threads=2,
        scope='One canonical cross-format invocation per version/input, with actual coarse stage stamps and RSS. Not repeated process statistics; JSON-only ABBA remains separate.',
        package='Exact manifest-declared KB members+manifest: raw bytes and deterministic USTAR/gzip. Also instrumented binary bytes and binary+same rules+KB compressed measurement closure, not a release distributable.',
        retention='Retain all canonical formats and raw timing/exit/identity receipts; no publication. ENJA acceptance itself uses exact production101reports with separately reviewed browser evidence.'))
    packages={};rows=[]
    for kind in ['baseline','candidate']:
        kb=T/kind/'knowledge';manifest=json.loads((kb/'manifest.json').read_text());entries={'knowledge/manifest.json':(kb/'manifest.json').read_bytes()}
        for item in manifest['files']:
            p=kb/item['path'];assert sha(p)==item['sha256'];entries['knowledge/'+item['path']]=p.read_bytes()
        binary=T/(kind+'-instrumented');binary_sha=sha(binary)
        packages[kind]=dict(kbManifestSha256=sha(kb/'manifest.json'),members=len(entries),rawKbBytes=sum(map(len,entries.values())),compressedKb=archive(entries),binaryBytes=binary.stat().st_size,binarySha256=binary_sha)
        closure=dict(entries);closure['bin/pqc-scan']=binary.read_bytes()
        for p in (R/'rules').rglob('*'):
            if p.is_file():closure['rules/'+str(p.relative_to(R/'rules'))]=p.read_bytes()
        packages[kind]['compressedBinaryRuleKbClosure']=archive(closure)
        for case in ['0','1','20','200','mixed']:
            dest=E/'resource-formats'/f'{case}-{kind}';log=E/f'resource-formats-{case}-{kind}.stderr';out=E/f'resource-formats-{case}-{kind}.stdout'
            argv=[str(binary),'scan',str(E/'resource-inputs'/case),'--rules-dir',str(R/'rules'),'--kb-dir',str(kb),'--threads','2','--max-file-size-mib','2','--format','all','--lang','en','--out-dir',str(dest)]
            env=dict(os.environ,TASK102_STAGE_CLOCK='1',XDG_CACHE_HOME=str(T/'kb-cache'/kind));tick=time.monotonic()
            with log.open('xb') as err,out.open('xb') as stdout:p=subprocess.run(['/usr/bin/time','-l',*argv],cwd=R,env=env,stdout=stdout,stderr=err,timeout=180)
            assert p.returncode==0 and sha(binary)==binary_sha
            data=json.loads((dest/'report.json').read_text());prior=json.loads((E/'resource-canonical'/f'{case}-{kind}'/'report.json').read_text())
            data.pop('generated_at',None);prior.pop('generated_at',None);assert data==prior
            stderr=log.read_text();rss=re.search(r'^\s*(\d+)\s+maximum resident set size$',stderr,re.M);assert rss
            row=dict(kind=kind,case=case,command=['/usr/bin/time','-l',*argv],exit=p.returncode,elapsedSeconds=time.monotonic()-tick,peakRssBytes=int(rss.group(1)),
                stageNanoseconds={k:int(n) for k,n in re.findall(r'^TASK102_STAGE (\w+) (\d+)$',stderr,re.M)},
                binaryBefore=binary_sha,binaryAfter=sha(binary),files={p.name:dict(bytes=p.stat().st_size,sha256=sha(p)) for p in dest.iterdir() if p.is_file()},stdoutSha256=sha(out),stderrSha256=sha(log),findings=len(data['findings']),
                actions=sum(len(f.get('recommended_actions',[])) for f in data['findings']),concreteActions=sum(bool(a.get('code_examples')) for f in data['findings'] for a in f.get('recommended_actions',[])))
            save(E/f'resource-formats-{case}-{kind}.json',row);rows.append(row)
            print('Formats',case,kind,len(data['findings']),sum(x['bytes'] for x in row['files'].values()),flush=True)
    save(E/'resource-sizes.json',dict(source=plan['source'],helperSha256=sha(Path(__file__)),planSha256=sha(E/'resource-size-plan.json'),packages=packages,observations=rows))
if __name__=='__main__':main()
