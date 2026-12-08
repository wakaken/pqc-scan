"""Reviewed static fixture scans; no scanned code or dependencies are executed."""
from pathlib import Path
import hashlib,html,importlib.util,json,re,shutil,sys
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/095/evidence/20261207-report-concise-04'
OLD=ROOT/'tasks/095/evidence/20261206-report-clarity-03'
spec=importlib.util.spec_from_file_location('driver',ROOT/'tasks/095/revision-cli.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
m.OUT=OUT;m.RUN=OUT/'cli';m.INPUT=m.RUN/'inputs';m.BIN=ROOT/'target/task095-clarity-builds/default/debug/pqc-scan'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
def prepare():
 shutil.copytree(OLD/'cli/inputs',m.INPUT)
 for ext in ['js','ts']:
  p=m.INPUT/f'context-{ext}/app.{ext}';p.parent.mkdir()
  p.write_text("// public before\nimport jwt from 'jsonwebtoken';\njwt.sign({},'Q95_SECRET_CONTEXT_KEY',{algorithm:'RS256'});\n// public after\nexport {};\n")
 p=m.INPUT/'context-bc/pom.xml';p.parent.mkdir()
 p.write_text('<project>\n<dependencies>\n<dependency><groupId>org.bouncycastle</groupId><artifactId>bcprov-jdk18on</artifactId><version>1.85</version></dependency>\n</dependencies>\n</project>\n')
 with (OUT/'cli-inputs-v2.json').open('x') as f:json.dump({'files':{str(p.relative_to(m.INPUT)):sha(p) for p in m.INPUT.rglob('*') if p.is_file()},'execution':'Reviewed synthetic inputs are scanned statically only'},f,indent=2)
def baseline():
 assert sha(m.BIN)==load(OLD/'smoke-r3.json')['binaryAfter']
 m.drive(m.BIN,ROOT/'knowledge','baseline','en')
def current():
 r=load(OUT/'preview-build-v5.json');assert r['exit']==0 and sha(m.BIN)==r['binaryAfter']
 for lang in ['en','ja']:m.drive(m.BIN,ROOT/'knowledge',f'reports-v5/{lang}',lang)
def assertions():
 old=load(m.RUN/'baseline/report.json');en=load(m.RUN/'reports-v5/en/report.json');ja=load(m.RUN/'reports-v5/ja/report.json')
 assert dict(en,generated_at=None)==dict(ja,generated_at=None)
 def no_snippets(v):
  v=json.loads(json.dumps(v));v.pop('generated_at')
  for f in v['findings']:f.pop('source_snippet',None)
  return v
 assert no_snippets(old)==no_snippets(en),'Non-snippet detection/risk/ID/action/asset change'
 for name in ['cbom.json','dependency-sbom.json','report.sarif']:
  a=load(m.RUN/'baseline'/name);b=load(m.RUN/'reports/en'/name)
  assert a==b,name
 for lang in ['en','ja']:
  folder=m.RUN/'reports-v5'/lang
  for p in folder.iterdir():
   if p.is_file():assert not any(s in p.read_text() for s in ['Q95_SECRET_','synthetic-input','TASK095_PRIVATE_MARKER']),p
  markup=(folder/'report.html').read_text().split('<template data-report-translation')[0]
  assert 'Shared migration planning' not in markup and '共通の移行計画' not in markup
  assert 'Related rules at this location' not in markup and '同じ箇所の関連ルール' not in markup
  assert '<section class="occurrence"' in markup and '<details class="occurrence"' not in markup
  guide=markup.index('class="action-guide"')
  assert 'class="action"' not in markup[:guide]
  ids=set(re.findall(r'id="(action-\d+)"',markup))
  assert set(re.findall(r'href="#(action-\d+)"',markup)) <= ids
  assert len(ids)==markup[guide:].count('<section class="action">')
  assert len(ids)<sum(len(f['recommended_actions']) for f in en['findings'])
  for f in en['findings']:assert 'scan-match-'+f['finding_id'] in markup
 for name in ['context-js/app.js','context-ts/app.ts','context-bc/pom.xml']:
  f=next(f for f in en['findings'] if f['location']['file']==name and f['location']['line']==3)
  lines=f['source_snippet']['lines'];assert [l['line'] for l in lines]==[1,2,3,4,5]
  assert [l['line'] for l in lines if l['highlighted']]==[3]
  if name.endswith('.xml'):assert all(l['text']=='[masked-sensitive-file-content]' for l in lines)
 with (OUT/'cli-acceptance-v5.json').open('x') as f:json.dump({'status':'PASS','source':m.evidence_identity.source_identity(ROOT),'assertions':['All finding IDs/risk/actions/asset data unchanged; only source_snippet differs','ENJA JSON invariant; CBOM/SARIF/dependency export identical','No secret canaries in any format','Source sections always visible below file heading; no per-location action bodies or repeated common-plan/related panels','Global action links resolve; unique exact-payload guides, all original matching records reachable','JS/TS/POM real two-line surrounding context; manifest text remains masked'],'artifacts':{str(p.relative_to(OUT)):sha(p) for p in m.RUN.rglob('*') if p.is_file()}},f,indent=2)
 print('CLI concise acceptance PASS')
if __name__=='__main__':{'prepare':prepare,'baseline':baseline,'current':current,'assert':assertions}[sys.argv[1]]()
