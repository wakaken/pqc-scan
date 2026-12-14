"""Bind actual rendered observations to final production bytes and HTTP responses."""
from pathlib import Path
import json,hashlib,sys,urllib.request,re
R=Path(__file__).resolve().parents[2];E=R/'tasks/100/evidence/20261208-public-guidance-01/final-build';P=E.parent/'final';sys.path.insert(0,str(R/'scripts'));import evidence_identity
load=lambda p:json.loads(p.read_text());sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();source=evidence_identity.source_identity(R);binary=load(E/'binary-public6.json');assert evidence_identity.same_source(source,binary['source']);assert sha(Path(binary['path']))==binary['sha256']==load(P/'default-build-public6.json')['binaryAfter'];assert binary['cacheSha256']==sha(Path(binary['cache']))
requests=[]
for url,file in [('http://127.0.0.1:62200/report.html',E/'cli/en/report.html'),('http://127.0.0.1:62204/ja.md.txt',E/'cli/saved-ja/migration.assessment.md'),('http://127.0.0.1:62204/en.md.txt?utf8=1',E/'cli/saved-en/migration.assessment.md')]:
 with urllib.request.urlopen(url,timeout=10) as response:
  body=response.read(4*1024*1024);assert body==file.read_bytes();headers=dict(response.headers);assert "connect-src 'none'" in headers['Content-Security-Policy'];requests.append(dict(url=url,status=response.status,bodySha256=hashlib.sha256(body).hexdigest(),canonicalFile=str(file.relative_to(R)),headers=headers))
ua=[]
for path in [E/'browser/report-server.log',E/'browser/markdown-server.log']:
 for line in path.read_text().splitlines():
  if line.startswith('{'):
   entry=json.loads(line)
   if 'Chrome/' in entry.get('userAgent',''):ua.append(entry)
assert ua
runtime=load(E/'browser/production-responsive-observations.json');assert runtime['dimensions']==dict(width=390,height=844,docWidth=390)
# Compare the browser-observed live HTTP body against the actual own-session output.
log=(E/'live-session.log').read_text();temp=Path(re.search(r'^Session reports: (.+)$',log,re.M).group(1));assert temp.name.startswith('pqc-scan-web-');observed=load(E/'browser/production-live-knowledge.json');matches=[]
for path in temp.rglob('scan.knowledge.v2.json'):
 if load(path)==observed:matches.append(path)
assert len(matches)==1;actual=matches[0];(E/'browser/production-live-original-knowledge.json').write_bytes(actual.read_bytes());live_artifacts={}
for name,info in observed['artifacts']['files'].items():
 path=actual.parent/name;assert sha(path)==info['sha256'] and path.stat().st_size==info['bytes'];live_artifacts[name]=dict(sha256=sha(path),bytes=path.stat().st_size)
receipt=dict(status='PASS',source=source,productionBinary=binary,actualBrowser=dict(name='Google Chrome',userAgent=ua[0]['userAgent'],version=re.search(r'Chrome/([^ ]+)',ua[0]['userAgent']).group(1),observationBasis='Actual browser requests received by the dedicated test HTTP servers; DOM-only browser evaluate does not expose navigator.',requests=ua),viewports=dict(desktop=load(E/'browser/browser-runtime-partial.json')['dimensions'],mobile=runtime['dimensions']),urls=[r['url'] for r in requests],servedByteChecks=requests,productionLive=dict(port=62203,sessionPrefix='redacted',command=[binary['path'],'serve','--root','tasks/099/evidence/20261207-middleware-01/cli/inputs','--rules-dir','rules','--kb-dir','knowledge','--threads','2','--migration','--no-open','--port','62203'],browserBodyEqualsOwnSessionReceipt=True,receiptSha256=sha(actual),artifactHashes=live_artifacts,observations='browser/production-live-observations.json'),earlierEightRoleEvidence=dict(directory='../final/browser',applicability='Complete JSON/SARIF and narrowly normalized HTML/CSS/script/example text equality across compile-context and production artifacts is independently recorded, then production browser pages were reloaded and observed again.',equivalence='compile-production-export-equivalence-public6.json'),limits=['CSP denies external page subresource/connect traffic; machine networking was not disabled.','Browser OS download completion is unobserved; actual click/name/HTTP content and Rust route tests cover changed filename contract.','Markdown is exact generated UTF-8 plain text inspection, not third-party Markdown styling.','Earlier mislabeled production-mobile-ja-nginx.png is actually desktop; its recorded dimensions are preserved, final mobile evidence is production-responsive-ja.png.','Initial temporary Markdown MIME/cache issue is retained in initial observations; generated Markdown bytes were never modified.'])
(E/'browser-final-public6.json').write_text(json.dumps(receipt,indent=2));print('PASS production browser/source/binary/HTTP-byte and live receipt correspondence')
