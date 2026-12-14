"""Drive only static owned inputs with frozen baseline/current scanner binaries."""
from pathlib import Path
import hashlib,html,json,subprocess,sys
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/098/evidence/20261207-openssl-01';INPUT=OUT/'cli/inputs'
TAG=sys.argv[2] if len(sys.argv)>2 else 'final4'
sys.path.insert(0,str(ROOT/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
def save(p,v):
 with p.open('x') as f:json.dump(v,f,indent=2,ensure_ascii=False);f.write('\n')
def prepare():
 INPUT.mkdir(parents=True,exist_ok=False)
 c=(ROOT/'tasks/098/fixtures/native/before.c').read_text();rb=(ROOT/'tasks/098/fixtures/ruby/before.rb').read_text();rows={}
 for ext in ['c','cpp']:
  for name in ['native','native-canary']:rows[name+'/app.'+ext]=c
  rows['native-other/app.'+ext]=c.replace('SSL_CTX_set1_groups_list','other_groups')
  rows['native-shadow/app.'+ext]='#define SSL_CTX_set1_groups_list other\n'+c
  rows['native-dynamic/app.'+ext]=c.replace('SSL_CTX_set1_groups_list(ctx, "X25519")','SSL_CTX_set1_groups_list(ctx, groups)')
 for name in ['ruby-exact','ruby-old','ruby-above','ruby-missing','ruby-constraint','ruby-conflict','ruby-canary']:rows[name+'/app.rb']=rb
 for name,version in [('ruby-exact',"'=4.0.0'"),('ruby-old',"'=3.3.0'"),('ruby-above',"'=4.0.1'"),('ruby-constraint',"'>=4.0.0'"),('ruby-conflict',"'=3.3.0'\ngem 'openssl', '=4.0.0'")]:rows[name+'/Gemfile']="source 'https://rubygems.org'\ngem 'openssl', "+version+'\n'
 rows['sibling/Gemfile']="gem 'openssl', '=4.0.0'\n"
 for name,text in [('ruby-other',rb.replace('OpenSSL::SSL::SSLContext.new','Other::SSLContext.new')),('ruby-rebind',rb.replace("context.groups = 'X25519'","context = other\ncontext.groups = 'X25519'")),('ruby-comment','# '+rb.replace('\n','\n# ')),('ruby-wrong-purpose',"require 'openssl'\nOpenSSL::Cipher.new('AES-256-GCM')\n"),('ruby-dynamic-method',rb.replace("context.groups = 'X25519'","context.define_singleton_method(:groups=) { |v| }\ncontext.groups = 'X25519'"))]:rows[name+'/app.rb']=text
 for folder,ext in [('native-canary','c'),('native-canary','cpp'),('ruby-canary','rb')]:
  prefix='#' if ext=='rb' else '//';rows[folder+'/app.'+ext]=prefix+' password="Q098_SECRET_CANARY"\n'+prefix+' <img src=x onerror="Q098_INJECTION">\n'+rows[folder+'/app.'+ext]
 for path,text in rows.items():p=INPUT/path;p.parent.mkdir(parents=True,exist_ok=True);p.write_text(text)
 save(OUT/'cli-inputs.json',dict(files={str(p.relative_to(INPUT)):sha(p) for p in INPUT.rglob('*') if p.is_file()},execution='Static owned inputs only; projects and dependencies never executed or fetched.'))
def drive(kind):
 baseline=kind=='baseline';binary=ROOT/('target/task097-binaries/final-all-v4' if baseline else 'target/task098-binaries/final-default');kb=ROOT/'target/task097-final-v4/knowledge' if baseline or kind=='old-kb' else ROOT/'knowledge'
 for locale in (['en'] if baseline or kind=='old-kb' else ['en','ja']):
  target=OUT/'cli'/('baseline' if baseline else 'old-kb' if kind=='old-kb' else 'reports/'+locale);assert not target.exists()
  source=evidence_identity.source_identity(ROOT);bh=sha(binary)
  argv=[str(binary),'scan',str(INPUT),'--rules-dir',str(ROOT/'rules'),'--kb-dir',str(kb),'--format','all','--inventory-json','--repository-scope','task098/owned-static','--lang',locale,'--out-dir',str(target)]
  r=subprocess.run(argv,cwd=ROOT,capture_output=True,text=True,timeout=180)
  save(OUT/f'cli-{kind}-{locale}-{TAG}.json',dict(command=argv,exit=r.returncode,stdout=r.stdout,stderr=r.stderr,source=source,unchanged=evidence_identity.same_source(source,evidence_identity.source_identity(ROOT)),binaryBefore=bh,binaryAfter=sha(binary),kbManifestSha256=sha(kb/'manifest.json'),inputManifestSha256=sha(OUT/'cli-inputs.json'),files={p.name:sha(p) for p in target.iterdir() if p.is_file()}))
  assert r.returncode==0 and sha(binary)==bh
  print(kind,locale,'PASS',flush=True)
def assertions():
 old=load(OUT/'cli/baseline/report.json');en=load(OUT/'cli/reports/en/report.json');ja=load(OUT/'cli/reports/ja/report.json');previous=load(OUT/'cli/old-kb/report.json')
 assert dict(en,generated_at=None)==dict(ja,generated_at=None)
 strip=lambda r:[{k:v for k,v in f.items() if k!='recommended_actions'} for f in r['findings']]
 assert strip(old)==strip(en)==strip(previous),'Finding/detection/identity/risk changed'
 for name in ['cbom.json','dependency-sbom.json']:assert load(OUT/'cli/baseline'/name)==load(OUT/'cli/reports/en'/name)==load(OUT/'cli/old-kb'/name),name
 expected={name+'/app.'+ext:'reference.'+case for names,ext,case in [(['native','native-canary'],'c','openssl-c'),(['native','native-canary'],'cpp','openssl-cxx'),(['ruby-exact','ruby-old','ruby-above','ruby-missing','ruby-constraint','ruby-canary'],'rb','ruby-tls')] for name in names}
 fields={r['body']['fields']['output_id']:r['body']['fields'] for r in load(ROOT/'knowledge/curated/messages/reference-openssl-ruby.yml') if r['body']['language']=='en'};selected={}
 for f in en['findings']:
  actions=f.get('recommended_actions',[]);assert len({a['action_id'] for a in actions})==len(actions)
  for a in actions:
   if a.get('code_examples'):
    assert a['action_id'] in fields
    selected[f['location']['file']]=a['action_id']
    for part in ['language','before','after']:assert a['code_examples'][0][part]==fields[a['action_id']]['example.'+part]
 assert selected==expected,(selected,expected)
 assert all(not a.get('code_examples') for f in previous['findings'] for a in f.get('recommended_actions',[]))
 for locale in ['en','ja']:
  folder=OUT/'cli/reports'/locale
  for p in folder.iterdir():
   if p.is_file():assert 'Q098_SECRET_CANARY' not in p.read_text(),p.name
  markup=(folder/'report.html').read_text();assert '<img src=x onerror=' not in markup
  for field in fields.values():
   for part in ['before','after']:assert field['example.'+part] in html.unescape(markup)
  assert all('fixes' not in r for run in load(folder/'report.sarif')['runs'] for r in run['results'])
 save(OUT/f'cli-acceptance-{TAG}.json',dict(status='PASS',source=evidence_identity.source_identity(ROOT),selected=selected,findingCount=len(en['findings']),checks=['EN/JA parity','unchanged detections/identity/risk/CBOM/inventory','whole displayed fixture equality','wrong-source/method/purpose/conflict suppression','old KB compatibility','privacy/escaping','no SARIF fixes']))
if __name__=='__main__':{'prepare':prepare,'baseline':lambda:drive('baseline'),'current':lambda:drive('current'),'old-kb':lambda:drive('old-kb'),'assert':assertions}[sys.argv[1]]()
