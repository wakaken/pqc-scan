"""Static owned inputs; source/binary-bound CLI and cross-format comparisons."""
from pathlib import Path
import hashlib,html,json,subprocess,sys
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/097/evidence/20261207-signatures-01';INPUT=OUT/'cli/inputs'
sys.path.insert(0,str(ROOT/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
def save(p,v):
 with p.open('x') as f:json.dump(v,f,indent=2,ensure_ascii=False);f.write('\n')
def prepare():
 INPUT.mkdir(parents=True,exist_ok=False)
 py=(ROOT/'tasks/097/fixtures/python/before.py').read_text();cs=(ROOT/'tasks/097/fixtures/dotnet/before/Program.cs').read_text()
 rows={}
 for name in ['py-exact','py-old','py-constraint','py-missing','py-conflict','py-canary']:rows[name+'/app.py']=py
 for name,version in [('py-exact','==48.0.0'),('py-old','==46.0.0'),('py-constraint','>=47'),('py-conflict','==46.0.0\ncryptography==48.0.0')]:rows[name+'/requirements.txt']='cryptography'+version+'\n'
 for name in ['cs-exact','cs-old','cs-missing','cs-canary']:rows[name+'/app.cs']=cs
 for name,version in [('cs-exact','10.0.100'),('cs-old','8.0.100')]:
  rows[name+'/global.json']=json.dumps({'sdk':{'version':version}})
  rows[name+'/owned.csproj']='<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><TargetFramework>net'+('10.0' if name=='cs-exact' else '8.0')+'</TargetFramework></PropertyGroup></Project>\n'
 rows.update({'py-other/app.py':py.replace('cryptography.hazmat.primitives.asymmetric','other.asymmetric'),'py-encrypt/app.py':py.replace('private_key.sign(', 'private_key.encrypt('),'py-rebind/app.py':py.replace('signature =','private_key = other\nsignature ='),'py-wildcard/app.py':py.replace('signature =','from other import *\nsignature ='),'py-comment/app.py':'# '+py.replace('\n','\n# '),'cs-encrypt/app.cs':cs.replace('signer.SignData','signer.Encrypt'),'cs-other/app.cs':cs.replace('using System.Security.Cryptography;','using Other.Cryptography;'),'cs-dynamic/app.cs':cs.replace('RSA.Create(3072)','GetKey()'),'cs-shadow/app.cs':cs+'\nclass RSA { public static object Create(int n) => new object(); }\n','sibling-only/requirements.txt':'cryptography==48.0.0\n'})
 for folder,ext in [('py-canary','py'),('cs-canary','cs')]:
  comment='#' if ext=='py' else '//'
  rows[folder+'/app.'+ext]=comment+' password="Q097_SECRET_CANARY"\n'+comment+' <img src=x onerror="Q097_INJECTION">\n'+rows[folder+'/app.'+ext]
 for name,text in rows.items():p=INPUT/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_text(text)
 save(OUT/'cli-inputs.json',dict(files={str(p.relative_to(INPUT)):sha(p) for p in INPUT.rglob('*') if p.is_file()},execution='Static inspection only. No synthetic project or its dependencies is executed or fetched.'))
def drive(kind):
 baseline=kind=='baseline';binary=ROOT/('target/task096-binaries/final-all' if baseline else 'target/task097-binaries/final-all-v4');kb=ROOT/'target/task096-final-v4/knowledge' if baseline or kind=='old-kb' else ROOT/'knowledge'
 for locale in (['en'] if baseline or kind=='old-kb' else ['en','ja']):
  target=OUT/'cli-v4'/('baseline' if baseline else 'old-kb' if kind=='old-kb' else 'reports/'+locale);assert not target.exists()
  before=evidence_identity.source_identity(ROOT);bh=sha(binary)
  argv=[str(binary),'scan',str(INPUT),'--rules-dir',str(ROOT/'rules'),'--kb-dir',str(kb),'--format','all','--inventory-json','--repository-scope','task097/owned-static','--lang',locale,'--out-dir',str(target)]
  r=subprocess.run(argv,cwd=ROOT,capture_output=True,text=True,timeout=180)
  after=evidence_identity.source_identity(ROOT)
  save(OUT/f'cli-{kind}-{locale}-v4.json',dict(command=argv,exit=r.returncode,stdout=r.stdout,stderr=r.stderr,sourceBefore=before,sourceAfter=after,unchanged=evidence_identity.same_source(before,after),binaryBefore=bh,binaryAfter=sha(binary),kbManifestSha256=sha(kb/'manifest.json'),inputManifestSha256=sha(OUT/'cli-inputs.json'),files={p.name:sha(p) for p in target.iterdir() if p.is_file()}))
  assert r.returncode==0 and sha(binary)==bh and evidence_identity.same_source(before,after)
  print(kind,locale,'PASS',flush=True)
def assertions():
 old=load(OUT/'cli/baseline/report.json');en=load(OUT/'cli-v4/reports/en/report.json');ja=load(OUT/'cli-v4/reports/ja/report.json');previous=load(OUT/'cli-v4/old-kb/report.json')
 assert dict(en,generated_at=None)==dict(ja,generated_at=None)
 strip=lambda r:[{k:v for k,v in f.items() if k!='recommended_actions'} for f in r['findings']]
 assert strip(old)==strip(en)==strip(previous),'Finding/identity/source/risk/inspection changed'
 for name in ['cbom.json','dependency-sbom.json']:
  assert load(OUT/'cli/baseline'/name)==load(OUT/'cli-v4/reports/en'/name)==load(OUT/'cli-v4/old-kb'/name),name
 expected={folder+'/app.'+ext:'reference.'+case for folders,ext,case in [(['py-exact','py-old','py-constraint','py-missing','py-canary'],'py','pyca-mldsa'),(['cs-exact','cs-old','cs-missing','cs-canary'],'cs','dotnet-mldsa')] for folder in folders}
 selected={};catalog=load(ROOT/'knowledge/curated/messages/reference-python-dotnet.yml');fields={r['body']['fields']['output_id']:r['body']['fields'] for r in catalog if r['body']['language']=='en'}
 for f in en['findings']:
  actions=f.get('recommended_actions',[]);assert len({a['action_id'] for a in actions})==len(actions)
  for a in actions:
   if a.get('code_examples'):
    assert a['action_id'] in fields
    selected[f['location']['file']]=a['action_id']
    for part in ['language','before','after']:assert a['code_examples'][0][part]==fields[a['action_id']]['example.'+part],(a['action_id'],part)
 assert selected==expected,(selected,expected)
 assert all(not a.get('code_examples') for f in previous['findings'] for a in f.get('recommended_actions',[]))
 for locale in ['en','ja']:
  folder=OUT/'cli-v4/reports'/locale
  for p in folder.iterdir():
   if p.is_file():assert 'Q097_SECRET_CANARY' not in p.read_text(),p.name
  sarif=load(folder/'report.sarif');assert all('fixes' not in r for run in sarif['runs'] for r in run['results'])
  markup=(folder/'report.html').read_text();assert '<img src=x onerror=' not in markup
  for field in fields.values():
   for part in ['before','after']:assert html.escape(field['example.'+part],quote=True) in markup or html.escape(field['example.'+part],quote=False) in markup
  assert 'SYSLIB5006' in markup and '4.0.0' in markup
 save(OUT/'cli-acceptance-v4.json',dict(status='PASS',source=evidence_identity.source_identity(ROOT),selected=selected,findingCount=len(en['findings']),checks=['EN/JA native parity','unchanged finding/source/identity/risk','unchanged CBOM and dependency inventory','whole-file displayed code equality','unknown/conflicting/wrong-purpose/source suppress examples','new binary old KB compatibility','synthetic secret privacy','escaped markup','no SARIF fixes']))
if __name__=='__main__':{'prepare':prepare,'baseline':lambda:drive('baseline'),'current':lambda:drive('current'),'old-kb':lambda:drive('old-kb'),'assert':assertions}[sys.argv[1]]()
