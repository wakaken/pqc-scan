"""Metadata-only task100 closeout, preserving original criteria and historical evidence."""
from pathlib import Path
import json,hashlib,sys,yaml,datetime
R=Path(__file__).resolve().parents[2];BASE=R/'tasks/100/evidence/20261208-public-guidance-01';T=BASE/'final';P=BASE/'final-build';sys.path.insert(0,str(R/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();load=lambda p:json.loads(p.read_text());source=evidence_identity.source_identity(R);cap=load(T/'capture-public6.json');assert evidence_identity.same_source(source,cap['source']);approved=load(P/'independent-technical-completion-public6.json');assert approved['status']=='PASS' and approved['technicalCompletionApproved']
old=yaml.safe_load((Path(cap['destination'])/'tasks/100/task.yaml').read_text());current=yaml.safe_load((R/'tasks/100/task.yaml').read_text());assert current['status']==current['follow_up_record']['status']=='done'
for key in old:
 if key not in ['status','follow_up_record']:assert current[key]==old[key],key
for key in old['follow_up_record']:
 if key!='status':assert current['follow_up_record'][key]==old['follow_up_record'][key],key
changed=[]
for name,value in cap['bindings'].items():
 assert sha(Path(cap['destination'])/name)==value
 if sha(R/name)!=value:changed.append(name)
assert changed==['tasks/100/task.yaml'],changed
for task in ['101','102']:
 name=f'tasks/{task}/task.yaml';assert sha(R/name)==cap['bindings'][name];assert yaml.safe_load((R/name).read_text())['status']=='pending'
oldbase=R/'tasks/100/evidence/20261207-projection-01';oldindex=load(oldbase/'evidence-index-final1.json');assert all(sha(oldbase/p)==h for p,h in oldindex['files'].items())
size=sum(p.stat().st_size for p in BASE.rglob('*') if p.is_file());assert size<100*1024*1024
close=dict(status='PASS',source=source,metadataOnlyBindingDelta=changed,originalTaskCriteriaAndPreviousExecutionRecordPreserved=True,task100Status=current['status'],task101Status='pending',task102Status='pending',task101Prerequisites='Satisfied by independent technical approval; no101 implementation selected.',taskYamlSha256=sha(R/'tasks/100/task.yaml'),resultsSha256=sha(R/'tasks/100/RESULTS.md'),reviewSha256=sha(R/'tasks/100/REVIEW.md'),technicalApprovalSha256=sha(P/'independent-technical-completion-public6.json'),finalChecksSha256=sha(P/'final-checks-public6.json'),historical100IndexedFilesPreserved=len(oldindex['files']),retainedReportsAndLogsBytes=size,retentionLimitBytes=100*1024*1024,publication='No commit/push/merge/publication; existing worktree and branch retained.',recordedAt=datetime.datetime.now(datetime.timezone.utc).isoformat())
(P/'closeout-public6.json').write_text(json.dumps(close,indent=2))
excluded=['final-build/evidence-index-public6.json','final-build/independent-terminal-public6.json','final-build/browser/report-server.log','final-build/browser/markdown-server.log'];files={str(p.relative_to(BASE)):sha(p) for p in sorted(BASE.rglob('*')) if p.is_file() and str(p.relative_to(BASE)) not in excluded};(P/'evidence-index-public6.json').write_text(json.dumps(dict(source=source,files=files,excluded=excluded,exclusionReason='Index/terminal self-reference is excluded; active test-server logs may append. Their immutable observations and final browser receipt are indexed.'),indent=2));print('PASS metadata-only closeout; preserved history; indexed',len(files),'files')
