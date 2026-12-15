"""Consolidate immutable source/test/browser applicability facts without replacing raw evidence."""
from pathlib import Path
import hashlib,json,re,sys,http.client,shutil
from html.parser import HTMLParser
R=Path(__file__).resolve().parents[2];E=R/'tasks/101/evidence/20261208-guidance-01'
sys.path.insert(0,str(R/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
def save(n,v):
 with (E/n).open('x') as f:json.dump(v,f,indent=2,ensure_ascii=False);f.write('\n')
class Body(HTMLParser):
 def __init__(self):super().__init__(convert_charrefs=True);self.skip=0;self.parts=[]
 def handle_starttag(self,t,a):
  if t in ['script','style','time']:self.skip+=1
  if not self.skip:self.parts.append(('start',t,a))
 def handle_endtag(self,t):
  if not self.skip:self.parts.append(('end',t))
  if t in ['script','style','time']:self.skip-=1
 def handle_data(self,d):
  if not self.skip and d.strip():self.parts.append(('text',d))
comparisons={}
for lang in ['en','ja']:
 a=Body();b=Body();a.feed((E/f'reports/focused-{lang}/report.html').read_text());b.feed((E/f'reports/focused-final5-{lang}/report.html').read_text());assert a.parts==b.parts,lang
 comparisons[lang]='Exact parsed tags/attributes/text excluding script/style/time'
files=['crates/pqc_scan_report/src/'+p for p in ['compact.rs','guidance_view.rs','grouping.rs','deduplicated.rs','remediation.rs']]
assert all((R/f).read_bytes()==(R/'target/task101-final-final3'/f).read_bytes() for f in files)
old=(R/'target/task101-final-final3/crates/pqc_scan_report/src/assets/compact.js')
if not old.exists():
 matches=list((R/'target/task101-final-final3/crates/pqc_scan_report').rglob('compact.js'));old=matches[0]
new=R/old.relative_to(R/'target/task101-final-final3')
a=old.read_text();b=new.read_text();before=a.split('catch',1)[0]==b.split('catch',1)[0]
# Record full hashes and source comparison; independent assessment reviews changed failure/CSS branches.
save('browser-final5-applicability.json',dict(source=evidence_identity.source_identity(R),bodyComparisons=comparisons,rendererHashes={f:sha(R/f) for f in files},oldScript=sha(old),finalScript=sha(new),scriptFirstCatchPrefixEqual=before,scope='42 native successful OS clipboard pastes cover all 21 examples EN/JA on final3. Final5 renderer/body/code/anchors are unchanged; failure branch/textarea styling changed and were rerun EN/JA with exact OS native manual paste including final LF. Final5 normal success EN/JA, 8 viewport/theme/locale cases, keyboard/common link/scroll/status, network-restricted reload and synthetic state/fallback controls were rerun. See independent-final5 review for applicability. No browser API-unavailable claim; API absence/insecure context/selection failure are Node controls.'))
checks={}
for config in ['default','all','tls','ssh','kex','combined']:
 name=f'{config}-'+('workspace' if config in ['default','all'] else 'tests')+'-final5'
 receipt=json.loads((E/(name+'.json')).read_text());assert receipt['exit']==0 and receipt['contentUnchanged']
 matches=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;', (E/(name+'.log')).read_text())
 counts=[sum(int(x[i]) for x in matches) for i in range(3)]
 checks[config]=dict(receipt=name+'.json',passed=counts[0],failed=counts[1],ignored=counts[2])
 for kind in ['build','clippy']:
  p=E/(config+'-'+kind+'-final5.json');v=json.loads(p.read_text());assert v['exit']==0 and v['contentUnchanged']
for n in ['fmt-final5.json','node-final5.json']:
 v=json.loads((E/n).read_text());assert v['exit']==0
save('final5-check-summary.json',dict(source=evidence_identity.source_identity(R),checks=checks,node='94 passed; 0 failed',toolchain=(R/'rust-toolchain.toml').read_text(),buildClippy='All six configurations exit 0 and unchanged; default/all workspace; optional CLI all-targets',boundary='Approved selected-source snapshot with direct task definitions/frozen inputs. Historical original-root task_ids failure remains a boundary limitation, not a current test pass.'))
c=http.client.HTTPConnection('127.0.0.1',62210,timeout=10);c.request('GET','/focused-final5-ja/report.html');r=c.getresponse();body=r.read();assert r.status==200 and hashlib.sha256(body).hexdigest()==sha(E/'reports/focused-final5-ja/report.html');headers=dict(r.getheaders());c.close()
save('served-final5-report.json',dict(url='http://127.0.0.1:62210/focused-final5-ja/report.html?lang=ja&theme=light#finding-1-action-0',status=200,sha256=hashlib.sha256(body).hexdigest(),headers=headers,scope='Dedicated report-only loopback server. Loaded-offline observations reject external fetch/image through explicit CSP, not a machine-wide internet disconnection.'))
print(json.dumps(checks,indent=2))
