"""Verify existing final-source evidence bytes and its precise applicability."""
from pathlib import Path
import datetime, hashlib, json, re, subprocess, sys
R=Path(__file__).resolve().parents[2]
P=R/'tasks/101/evidence/20261208-guidance-01'
E=R/'tasks/102/evidence/20261208-integrated-01'
sys.path.insert(0,str(R/'scripts'));import evidence_identity
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def load(p):return json.loads(p.read_text())
def main():
    source=evidence_identity.source_identity(R);terminal=load(P/'independent-terminal.json')
    assert source==terminal['source'] and terminal['taskCompletionApproved']
    index=load(P/'evidence-index.json');bad=[]
    for name,row in index['files'].items():
        p=P/name
        if not p.is_file() or sha(p)!=row['sha256'] or p.stat().st_size!=row['bytes']:bad.append(name)
    assert not bad,bad
    cap=load(P/'capture-final5.json');changed=[]
    for name,h in cap['bindings'].items():
        if sha(R/name)!=h:changed.append(name)
    assert set(changed)<={'tasks/101/task.yaml','tasks/102/task.yaml'},changed
    # Only metadata changed since frozen selected-source run: no assertion input changed.
    for name in changed:
        frozen=load(Path(cap['destination'])/name) if name.endswith('.json') else None
        old=(Path(cap['destination'])/name).read_text();current=(R/name).read_text()
        assert re.search(r"^id: ['\"]?"+Path(name).parent.name+r"['\"]?$",old,re.M)
        assert re.search(r"^id: ['\"]?"+Path(name).parent.name+r"['\"]?$",current,re.M)
        assert old.split('depends_on:',1)[1].split('target_components:',1)[0]==current.split('depends_on:',1)[1].split('target_components:',1)[0]
    checks={}
    for cfg in ['default','all','tls','ssh','kex','combined']:
        for step in (['workspace','build','clippy'] if cfg in ['default','all'] else ['tests','build','clippy']):
            name=f'{cfg}-{step}-final5';d=load(P/(name+'.json'));log=P/(name+'.log')
            assert d['exit']==0 and d['contentUnchanged'] and d['sourceBefore']==source==d['sourceAfter']
            assert sha(log)==d['logSha256']
            counts=[tuple(map(int,m)) for m in re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log.read_text())]
            assert all(fail==0 for _,fail,_ in counts)
            checks[name]=dict(receiptSha256=sha(P/(name+'.json')),logSha256=sha(log),command=d['command'],configuration=d['configuration'],exit=d['exit'],tests=dict(passed=sum(x[0] for x in counts),failed=sum(x[1] for x in counts),ignored=sum(x[2] for x in counts)) if counts else None)
    for cfg in ['default','all','tls','ssh','kex','combined']:
        binary=R/f'target/task101-binaries/final5-{cfg}-build'
        assert sha(binary)==load(P/f'{cfg}-build-final5.json')['binaryAfter']
    command=['cargo','fmt','--all','--check'];p=subprocess.run(command,cwd=R,capture_output=True,text=True,timeout=120);assert p.returncode==0
    v=dict(date=datetime.datetime.now(datetime.timezone.utc).isoformat(),status='PASS',source=source,
           immutableIndex=dict(path=str((P/'evidence-index.json').relative_to(R)),sha256=sha(P/'evidence-index.json'),verifiedFiles=len(index['files']),failures=bad),
           capture=dict(path=str((P/'capture-final5.json').relative_to(R)),sha256=sha(P/'capture-final5.json'),frozenInputCount=len(cap['bindings']),changed=changed,
                        applicability='Only task101/task102 status/completion metadata; unchanged task IDs/dependencies consumed by task_ids. All source, dependency, toolchain, scripts, shell, fixtures and other frozen inputs exactly match. Selected-source boundary remains explicit.'),
           checks=checks,formatCheck=dict(command=command,exit=p.returncode,stdout=p.stdout,stderr=p.stderr),
           reuse='Executed passing final5 default/all workspace, builds, all-target Clippy and four optional configurations remain applicable to exact final executable inputs; no new Cargo/feature/toolchain/environment change. New task102 Python fixtures do not participate in those suites.',
           limitation='Original-root historical task_ids failure from preserved089/090 is not a pass. Approved selected-source snapshot covers direct definitions/frozen inputs and excludes historical records. Existing ignored tests remain ignored, not successes.',
           browser='All101 immutable captures/observations rehashed; exact production source, KB/example, HTML/CSS/JS and frozen inputs unchanged. Failed-copy branch and layouts final5; original42 success pastes reused only under101 scoped final3-to-final5 equality, not as a new102browser run.')
    with (E/'final-source-reuse.json').open('x') as f:json.dump(v,f,indent=2);f.write('\n')
    print('PASS',len(index['files']),'immutable evidence files;',len(cap['bindings']),'frozen inputs;',len(checks),'command receipts; changed metadata:',changed)
if __name__=='__main__':main()
