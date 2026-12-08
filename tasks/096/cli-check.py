"""Fixed owned static scanner inputs and source/binary-bound output acceptance."""
from pathlib import Path
import hashlib,html,json,subprocess,sys
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/096/evidence/20261207-tls-01';INPUT=OUT/'cli-v2/inputs'
sys.path.insert(0,str(ROOT/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
def save(p,v):
 with p.open('x') as f:json.dump(v,f,indent=2,ensure_ascii=False);f.write('\n')
def prepare():
 INPUT.mkdir(parents=True,exist_ok=False)
 go=(ROOT/'tasks/096/fixtures/go/before/client.go').read_text();rust=(ROOT/'tasks/096/fixtures/rustls/src/before.rs').read_text()
 rows={'go-exact/client.go':go,'go-exact/go.mod':'module example.invalid/owned\n\ngo 1.24.0\n','go-old/client.go':go,'go-old/go.mod':'module example.invalid/old\n\ngo 1.23.0\n','go-shadow/client.go':go.replace('func Connect(','func Connect(tls any, '),'go-other/client.go':go.replace('"crypto/tls"','"example.invalid/tls"'),'rust-exact/client.rs':rust,'rust-old/client.rs':rust,'rust-constraint/client.rs':rust,'rust-missing/client.rs':rust,'rust-ring/client.rs':rust.replace('aws_lc_rs::default_provider()','ring::default_provider()'),'rust-mutated/client.rs':rust.replace('    let config =','    provider.kx_groups = dynamic();\n    let config ='),'go-canary/client.go':go+'\nvar password = "Q096_SECRET_CANARY"\n// <img src=x onerror="Q096_INJECTION">\n'}
 for name,version in [('rust-exact','=0.23.27'),('rust-old','=0.23.26'),('rust-constraint','0.23')]:rows[name+'/Cargo.toml']=f'[package]\nname="owned-static"\nversion="0.0.0"\n[dependencies]\nrustls="{version}"\n'
 for name,text in rows.items():p=INPUT/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_text(text)
 save(OUT/'cli-inputs-v2.json',dict(files={str(p.relative_to(INPUT)):sha(p) for p in INPUT.rglob('*') if p.is_file()},execution='Only static scanning; none of these synthetic projects or dependencies is executed or fetched.'))
def drive(kind):
 baseline=kind=='baseline';binary=ROOT/'target/task096-binaries'/('baseline-all' if baseline else 'final-all');kb=ROOT/'target/task095-rollback-v2/knowledge' if baseline or kind=='old-kb' else ROOT/'knowledge'
 locales=['en'] if baseline or kind=='old-kb' else ['en','ja']
 for locale in locales:
  target=OUT/'cli-v2'/('baseline' if baseline else 'old-kb' if kind=='old-kb' else 'reports/'+locale);assert not target.exists()
  bh=sha(binary);before=evidence_identity.source_identity(ROOT)
  argv=[str(binary),'scan',str(INPUT),'--rules-dir',str(ROOT/'rules'),'--kb-dir',str(kb),'--format','all','--inventory-json','--repository-scope','task096/owned-static','--lang',locale,'--out-dir',str(target)]
  p=subprocess.run(argv,cwd=ROOT,text=True,capture_output=True,timeout=180)
  after=evidence_identity.source_identity(ROOT)
  save(OUT/f'cli-v2-{kind}-{locale}.json',dict(command=argv,exit=p.returncode,stdout=p.stdout,stderr=p.stderr,sourceBefore=before,sourceAfter=after,unchanged=evidence_identity.same_source(before,after),binaryBefore=bh,binaryAfter=sha(binary),kbManifestSha256=sha(kb/'manifest.json'),inputManifestSha256=sha(OUT/'cli-inputs-v2.json'),files={p.name:sha(p) for p in target.iterdir() if p.is_file()}))
  assert p.returncode==0 and sha(binary)==bh and evidence_identity.same_source(before,after)
  print(kind,locale,'PASS',flush=True)
def assertions():
 old=load(OUT/'cli-v2/baseline/report.json');en=load(OUT/'cli-v2/reports/en/report.json');ja=load(OUT/'cli-v2/reports/ja/report.json')
 assert dict(en,generated_at=None)==dict(ja,generated_at=None)
 strip=lambda r:[{k:v for k,v in f.items() if k!='recommended_actions'} for f in r['findings']]
 assert strip(old)==strip(en),'Existing findings/identity/classification/risk/source changed'
 previous=load(OUT/'cli-v2/old-kb/report.json')
 assert strip(previous)==strip(en)
 assert all(not a.get('code_examples') for f in previous['findings'] for a in f.get('recommended_actions',[]))
 assert load(OUT/'cli-v2/old-kb/cbom.json')==load(OUT/'cli-v2/reports/en/cbom.json')
 for name in ['cbom.json','dependency-sbom.json']:assert load(OUT/'cli-v2/baseline'/name)==load(OUT/'cli-v2/reports/en'/name),name
 expected={'go-exact/client.go':'reference.go-tls','go-old/client.go':'reference.go-tls','go-canary/client.go':'reference.go-tls','rust-exact/client.rs':'reference.rustls-tls','rust-old/client.rs':'reference.rustls-tls','rust-constraint/client.rs':'reference.rustls-tls','rust-missing/client.rs':'reference.rustls-tls'}
 selected={}
 catalog=load(ROOT/'knowledge/curated/messages/reference-go-rustls.yml');fields={r['body']['fields']['output_id']:r['body']['fields'] for r in catalog if r['body']['language']=='en'}
 for f in en['findings']:
  actions=f.get('recommended_actions',[]);assert len({a['action_id'] for a in actions})==len(actions)
  for a in actions:
   if a.get('code_examples'):
    assert a['action_id'] in fields
    selected[f['location']['file']]=a['action_id']
    for part in ['language','before','after']:assert a['code_examples'][0][part]==fields[a['action_id']]['example.'+part],(a['action_id'],part)
 assert selected==expected,(selected,expected)
 for locale in ['en','ja']:
  folder=OUT/'cli-v2/reports'/locale
  for p in folder.iterdir():
   if p.is_file():assert 'Q096_SECRET_CANARY' not in p.read_text(),p.name
  sarif=load(folder/'report.sarif');assert all('fixes' not in result for run in sarif['runs'] for result in run['results'])
  markup=(folder/'report.html').read_text();assert '<img src=x onerror=' not in markup
  assert 'Q096_INJECTION_NEAR' in markup and '&lt;img' in markup
  assert 'X25519MLKEM768' in markup and 'negotiated_key_exchange_group' in markup
 save(OUT/'cli-acceptance.json',dict(status='PASS',source=evidence_identity.source_identity(ROOT),selected=selected,findingCount=len(en['findings']),checks=['EN/JA machine equality','unchanged finding/source/risk/identity tuples','unchanged CBOM/dependency inventory','whole-file KB/displayed code equality','unknown source/provider suppress code','canary privacy','escaped hostile markup','no SARIF fixes']))
if __name__=='__main__':{'prepare':prepare,'baseline':lambda:drive('baseline'),'current':lambda:drive('current'),'old-kb':lambda:drive('old-kb'),'assert':assertions}[sys.argv[1]]()
