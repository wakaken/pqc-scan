from pathlib import Path
import json, hashlib,sys,re,datetime
ROOT=Path(__file__).resolve().parents[2]; E=ROOT/'tasks/096/evidence/20261207-tls-01'
sys.path.insert(0,str(ROOT/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
write=lambda n,d:(E/n).write_text(json.dumps(d,indent=2,ensure_ascii=False)+'\n')
source=evidence_identity.source_identity(ROOT);cap=json.loads((E/'capture-v4.json').read_text());assert source==cap['source']
reports=E/'cli-v2/reports'
ua=[json.loads(l)['userAgent'] for l in (E/'browser-http.log').read_text().splitlines() if 'userAgent' in json.loads(l)][-1]
if not (E/'browser-acceptance.json').exists():write('browser-acceptance.json',dict(status='PASS',source=source,binarySha256=sha(ROOT/'target/task096-binaries/final-all'),html={x:sha(reports/x/'report.html') for x in ['en','ja']},browser='ChatGPT in-app browser (id 3)',userAgent=ua,externalActiveAssets=[],viewports=[dict(cssWidth=1280,cssHeight=900,bodyScrollWidth=1280),dict(cssWidth=390,cssHeight=844,bodyScrollWidth=390)],observations=['Canonical EN and JA HTML loaded and visually observed, light and dark themes.','Go exact and Rust old-declaration findings expanded; source, conditions, Before and After visibly distinguished; literal code preserved across locale switching.','Manual pointer/keyboard selection and actual clipboard copy of After only: Go EN 1206 characters, Rust JA 1971; equality to displayed After after CRLF/terminal-newline normalization. Existing plain pre blocks, no copy-button claim.','Rule explanation dialog opened by keyboard; Tab focus inside, Escape closes and returns focus to initiating link.','Mobile EN/light and JA/dark text readable without page overflow; code panes retain their own horizontal overflow.','Origin server stopped and curl returned exit 7; already loaded HTML continued empty/nonempty search, reset and EN/JA switching. This is origin-unavailable testing, not OS Internet disconnection.','Final canonical JA light desktop screenshot observed; temporary viewport override reset and deliverable tab retained.'],screenshots='Native CUA image outputs retained in this chat, including expanded Go/Rust, mobile and final desktop. No local screenshot-file path is asserted.',offlineReceipt='browser-offline-probe.json',httpReceipt='browser-http.log'))
# Bind every receipt and log without printing bulk payloads.
entries=[]
for p in sorted(E.glob('*.json')):
 if p.name in ['validation-summary.json','closeout-record-bindings.json']:continue
 try:d=json.loads(p.read_text())
 except ValueError:continue
 row=dict(file=p.name,sha256=sha(p))
 for k in ['exit','status','complete','contentUnchanged','configuration','capture']:
  if k in d:row[k]=d[k]
 log=p.with_suffix('.log')
 if log.exists():
  row['logSha256']=sha(log)
  if 'logSha256' in d:assert row['logSha256']==d['logSha256'],p.name
  counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',log.read_text())
  if counts:row['testTotals']={k:sum(int(c[i]) for c in counts) for i,k in enumerate(['passed','failed','ignored'])}
 entries.append(row)
write('validation-summary.json',dict(source=source,entries=entries,interpretation={'v2Workspace':'Full default/all runs bind v2; only independently approved unaffected coverage is reused with fresh v4 affected integration/remediation, compile, clippy, build and fmt. No claim of a full workspace v4 rerun.','optionalFeatures':'Feature CLI v2 binds earlier product snapshot. Final independent applicability assessment must approve unchanged feature/KB/startup paths.','originalCheckout':'original-task-ids-v4 exit101 is a preserved pre-existing task089/090 definition/history boundary, not a passing original-checkout workspace run. Selected-source workspace runs retain direct task definitions and exclude historical evidence.','expectedFailures':'Provider/feature/compiler/FIPS/CurveID controls are successful negative checks only with their expected diagnosis; nonzero raw exits remain nonzero.'}))
baseline=ROOT/'target/task095-rollback-v2'; scopes=source['scopes']
def files(root):
 out={}
 for s in scopes:
  p=root/s
  for f in ([p] if p.is_file() else p.rglob('*')):
   if f.is_file():out[str(f.relative_to(root))]=sha(f)
 return out
b=files(baseline);a=files(ROOT)
changed=sorted(k for k,v in a.items() if b.get(k)!=v);removed=sorted(set(b)-set(a));assert not removed
write('final-preservation.json',dict(source=source,baseline='target/task095-rollback-v2',changedOrAdded=changed,removed=removed,unchangedProductFiles=sum(a.get(k)==v for k,v in b.items()),non096TaskDefinitionsUnchanged=all(sha(ROOT/k)==v for k,v in json.loads((E/'task-definitions-before-final-records.json').read_text())['definitions'].items() if k!='tasks/096/task.yaml')))
old=json.loads((E/'supporting-source-bindings.json').read_text());write('supporting-source-bindings-final.json',{k:sha(ROOT/k) for k in old})
smoke=ROOT/'target/verification/smoke-92qhtxtw';write('smoke-artifact-bindings.json',dict(manifest=str(smoke/'manifest.json'),manifestSha256=sha(smoke/'manifest.json'),artifacts={str(p.relative_to(smoke)):sha(p) for p in sorted(smoke.rglob('*')) if p.is_file()},productSource=source,scope='Actual root smoke build, standalone CLI, EN/JA formats, negative and argument controls; its own extended-source/binary bindings remain in manifest and are not equated with isolated all-feature binary.'))
print('records written',source['snapshot'],len(changed),'product differences',len(entries),'receipts')
