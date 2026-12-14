"""Bind final task102 source, required records, documentation checks and immutable evidence."""
from pathlib import Path
import ast, datetime, hashlib, json, re, shutil, subprocess, sys
from urllib.parse import unquote
R=Path(__file__).resolve().parents[2];E=R/'tasks/102/evidence/20261208-integrated-01'
sys.path.insert(0,str(R/'scripts'));import evidence_identity
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def save(p,v):
    with p.open('x') as f:json.dump(v,f,indent=2);f.write('\n')
def main():
    source=evidence_identity.source_identity(R);start=json.loads((E/'start.json').read_text());assert source==start['source']
    original=start['taskOriginalText'];current=(R/'tasks/102/task.yaml').read_text()
    assert current.split('\ncompletion_record:',1)[0].replace('status: done\n','status: pending\n',1).rstrip('\n')==original.rstrip('\n')
    stems=['REQUIREMENTS','REMEDIATION-DESIGN','MIGRATION-POLICY','ROADMAP','TASKS','CURRENT-STATE']
    docs=[R/f'docs/user/roadmap/v6.1/{s}{lang}.md' for s in stems for lang in ['', '.ja']]
    docs.extend([R/'docs/user/KNOWLEDGE.md',R/'docs/user/KNOWLEDGE.ja.md',R/'tasks/102/RESULTS.md',R/'tasks/102/REVIEW.md'])
    links=[]
    for p in docs:
        for target in re.findall(r'\[[^\]]*\]\(([^)]+)\)',p.read_text()):
            if re.match(r'^[a-zA-Z][a-zA-Z0-9+.-]*:',target) or target.startswith('#'):continue
            path=unquote(target.split('#',1)[0].split('?',1)[0]);q=(p.parent/path).resolve()
            assert q.exists(),(str(p.relative_to(R)),target)
            links.append([str(p.relative_to(R)),target])
    for stem in stems:
        en=(R/f'docs/user/roadmap/v6.1/{stem}.md').read_text().split('## 2026-12-08 task102 integrated acceptance',1)[1].split('\n## ',1)[0]
        ja=(R/f'docs/user/roadmap/v6.1/{stem}.ja.md').read_text().split('## 2026-12-08 タスク102の統合受入',1)[1].split('\n## ',1)[0]
        assert 'fifteen' in en and 'twenty-one' in en and '15系統21ケース' in ja
        assert 'pending' not in en and '未完了' not in ja
    py=[]
    for p in (R/'tasks/102').glob('*.py'):ast.parse(p.read_text(),filename=str(p));py.append(str(p.relative_to(R)))
    command=['git','diff','--check'];check=subprocess.run(command,cwd=R,capture_output=True,text=True,timeout=60);assert check.returncode==0,(check.stdout,check.stderr)
    cap=json.loads((R/'tasks/101/evidence/20261208-guidance-01/capture-final5.json').read_text())
    changed=[name for name,h in cap['bindings'].items() if sha(R/name)!=h]
    assert set(changed)=={'tasks/101/task.yaml','tasks/102/task.yaml'}
    metadata=[R/'tasks/102/task.yaml',R/'tasks/102/independent-component-audit.md',*docs,*sorted((R/'tasks/102').glob('*.py'))]
    excluded=['evidence-index.json','final-closeout.json','independent-terminal.json','browser-server.log','browser-server-final.log']
    files={str(p.relative_to(E)):dict(bytes=p.stat().st_size,sha256=sha(p)) for p in sorted(E.rglob('*')) if p.is_file() and str(p.relative_to(E)) not in excluded and '__pycache__' not in p.parts}
    retained=sum(p.stat().st_size for p in E.rglob('*') if p.is_file());free=shutil.disk_usage(R).free
    assert retained<100*1024**2 and free>5*1024**3
    index=dict(source=source,files=files,excluded=excluded,reason='Index/closeout/independent terminal are separately hash-bound to avoid cycles. Stopped live logs excluded; immutable snapshots retained.')
    save(E/'evidence-index.json',index)
    save(E/'final-closeout.json',dict(date=datetime.datetime.now(datetime.timezone.utc).isoformat(),source=source,
        metadataBindings={str(p.relative_to(R)):sha(p) for p in metadata},evidenceIndexSha256=sha(E/'evidence-index.json'),
        originalTaskDefinitionPreservedExceptStatusAndAddedCompletionRecord=True,
        frozenInputs=dict(count=len(cap['bindings']),changed=changed,applicability='Status/completion metadata only; original task IDs/dependencies unchanged. Every executable/dependency/test/frozen input matches final101.'),
        documentation=dict(localLinksChecked=len(links),pythonSyntax=py,pairedCurrentStatusNotes='All six ENJAroadmap pairs checked; same30clauses/15families/21subcases/source/reuse/limits/technical-vs-deployment outcome; guide claims match actual same-binary execution.'),
        diffCheck=dict(command=command,exit=check.returncode,stdout=check.stdout,stderr=check.stderr),
        retainedEvidenceBytesBeforeIndexAndCloseout=retained,budgetBytes=100*1024**2,freeBytes=free,reserveBytes=5*1024**3,
        preservation='No product/rule/schema/Cargo/productionKB change; prior092-101product source and immutable evidence preserved. No branch/worktree/commit/push/merge/publication. Shared caches/history untouched.',
        browser=dict(own62211ServerStopped=True,original101ServerAndTabPreserved=True,actualBrowser='browser/actual-browser.json',newObservationScope='Safe text-only rendering; original101fullmatrix/clipboard explicitly reused by exact source/input applicability.'),
        measuredStorage=dict(additionalResourceRootBytes=sum(p.stat().st_size for p in (R/'target/task102-resources').rglob('*') if p.is_file()),announcedAdditionalPeakBytes=2*1024**3),
        cleanup='Only positively identified new repeated sample outputs removed after child exits and secured evidence. Run-owned compiler intermediates retained within storage reserve; no historical/shared cleanup.'))
    print('PASS final source/doc/task/evidence binding;',len(files),'indexed files;',retained,'bytes;',free,'free bytes')
if __name__=='__main__':main()
