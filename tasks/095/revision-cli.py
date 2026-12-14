"""Drive frozen scanner binaries with owned static inputs; never run those inputs."""
from pathlib import Path
from html.parser import HTMLParser
import hashlib, html, json, subprocess, sys

ROOT=Path(__file__).resolve().parents[2]
OUT=ROOT/'tasks/095/evidence/20261206-source-preserving-02'
RUN=OUT/'cli-v2';INPUT=RUN/'inputs'
BIN=ROOT/'target/task092-features/default/debug/pqc-scan'
OLD=ROOT/'target/task092-features/all/debug/pqc-scan'
OLD_KB=ROOT/'target/task095-source-v3/knowledge'
sys.path.insert(0,str(ROOT/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
def write(path,value):
    with path.open('x') as f:json.dump(value,f,indent=2);f.write('\n')
def put(path,text):
    path=INPUT/path;path.parent.mkdir(parents=True,exist_ok=True);path.write_text(text)

def prepare():
    INPUT.mkdir(parents=True,exist_ok=False)
    fixed=ROOT/'tasks/095/fixtures';contract=load(OUT/'fixture-contract-v3.json')
    for name,digest in contract['files'].items():assert sha(fixed/name)==digest
    for case in ['standard','bc']:
        name='BeforeJca.java' if case=='standard' else 'BeforeBc.java'
        put(Path(case)/name,(fixed/name).read_text())
        dep='' if case=='standard' else '<dependencies><dependency><groupId>org.bouncycastle</groupId><artifactId>bcprov-jdk18on</artifactId><version>1.78.1</version></dependency></dependencies>'
        put(Path(case)/'pom.xml',f'<project><properties><maven.compiler.release>{17 if case=="standard" else 21}</maven.compiler.release></properties>{dep}</project>')
    tracked="const {generateKeyPairSync,createSign}=require('node:crypto'); const p=generateKeyPairSync('rsa',{modulusLength:2048}); const s=createSign('SHA256'); s.sign(p.privateKey);"
    for family in ['crypto','webcrypto']:
        for language,ext in [('js','cjs'),('ts','ts')]:
            put(Path(f'{family}-{language}')/f'app.{ext}',tracked if family=='crypto' else (fixed/f'{family}-before.{ext}').read_text())
            if family=='crypto':put(Path(f'chained-{language}')/f'app.{ext}',(fixed/f'{family}-before.{ext}').read_text())
            put(Path(f'{family}-{language}')/'package.json','{"engines":{"node":"18.20.0"}}')
    crypto=tracked
    put(Path('missing/app.cjs'),crypto)
    put(Path('unrelated/package.json'),'{"engines":{"node":"25.9.0"}}')
    put(Path('newer/app.cjs'),crypto);put(Path('newer/package.json'),'{"engines":{"node":"26.0.0"}}')
    put(Path('canary/app.cjs'),crypto);put(Path('canary/package.json'),'{"engines":{"node":"TASK095_PRIVATE_MARKER"}}')
    put(Path('unknown/C.java'),'import java.security.Signature; class C { void f() throws Exception { Signature.getInstance("SHA256withRSA"); }}')
    put(Path('dynamic/C.java'),'class C { void f() throws Exception { java.security.Signature.getInstance("SHA256withRSA",provider); }}')
    put(Path('encryption/C.java'),'class C { void f() throws Exception { javax.crypto.Cipher.getInstance("RSA"); }}')
    standard='class C { void f() throws Exception { java.security.Signature.getInstance("SHA256withRSA","SunRsaSign"); }}'
    put(Path('conflict/C.java'),standard)
    put(Path('conflict/pom.xml'),'<project><properties><maven.compiler.release>17</maven.compiler.release><maven.compiler.source>21</maven.compiler.source></properties></project>')
    put(Path('legacy-java/C.java'),standard)
    put(Path('legacy-java/pom.xml'),'<project><properties><maven.compiler.source>1.8</maven.compiler.source></properties></project>')
    put(Path('oaep/app.cjs'),"const {webcrypto}=require('node:crypto'); webcrypto.subtle.generateKey({name:'RSA-OAEP',modulusLength:2048,publicExponent:new Uint8Array([1,0,1]),hash:'SHA-256'},false,['encrypt','decrypt']);")
    put(Path('mutated/app.cjs'),"const {webcrypto}=require('node:crypto'); webcrypto.subtle.generateKey=fake; webcrypto.subtle.generateKey({name:'RSA-PSS',modulusLength:2048,publicExponent:new Uint8Array([1,0,1]),hash:'SHA-256'},false,['sign','verify']);")
    put(Path('jwt/app.js'),"import jwt from 'jsonwebtoken'; jwt.sign({},'synthetic-input',{algorithm:'RS256'});")
    put(Path('comment/app.js'),"// crypto.createSign('RSA-SHA256').sign(key);\nconst label='RSA';")
    write(OUT/'cli-inputs-v2.json',{'files':{str(p.relative_to(INPUT)):sha(p) for p in INPUT.rglob('*') if p.is_file()},'execution':'Static inspection only. None of these scan inputs or their dependencies are executed or fetched.'})
    print('static inputs prepared')

def drive(binary,kb,name,locale):
    before=evidence_identity.source_identity(ROOT);bh=sha(binary)
    inputs=load(OUT/'cli-inputs-v2.json')['files'];assert all(sha(INPUT/p)==h for p,h in inputs.items())
    target=RUN/name;assert not target.exists()
    argv=[str(binary),'scan',str(INPUT),'--rules-dir',str(ROOT/'rules'),'--kb-dir',str(kb),'--format','all','--inventory-json','--repository-scope','task095/source-preserving','--lang',locale,'--out-dir',str(target)]
    proc=subprocess.run(argv,cwd=ROOT,text=True,capture_output=True,timeout=120)
    write(OUT/f'cli-v2-{name.replace("/","-")}.json',dict(command=argv,exit=proc.returncode,stdout=proc.stdout,stderr=proc.stderr,binarySha256Before=bh,binarySha256After=sha(binary),source=before,inputManifestSha256=sha(OUT/'cli-inputs-v2.json'),kbManifestSha256=sha(kb/'manifest.json')))
    assert proc.returncode==0 and sha(binary)==bh
    assert all(sha(INPUT/p)==h for p,h in inputs.items())
    assert evidence_identity.same_source(before,evidence_identity.source_identity(ROOT))
    print(name,'PASS',flush=True)

def legacy():
    receipt=load(ROOT/'tasks/095/evidence/20261206-examples-01/feature-cli-v3-r2.json')
    row=next(r for r in receipt['commands'] if r['configuration']=='all')
    assert sha(OLD)==row['binaryBefore']==row['binaryAfter']
    drive(OLD,OLD_KB,'legacy-engine','en')

def current():
    drive(BIN,ROOT/'knowledge','reports/en','en')
    drive(BIN,ROOT/'knowledge','reports/ja','ja')
    drive(BIN,OLD_KB,'old-kb','en')

def assertions():
    en=load(RUN/'reports/en/report.json');ja=load(RUN/'reports/ja/report.json')
    assert dict(en,generated_at=None)==dict(ja,generated_at=None)
    def legacy_fields(value):
        if isinstance(value,dict):return {k:legacy_fields(v) for k,v in value.items() if k not in ['recommended_actions','generated_at']}
        if isinstance(value,list):return [legacy_fields(v) for v in value]
        return value
    for name in ['legacy-engine','old-kb']:assert legacy_fields(en)==legacy_fields(load(RUN/name/'report.json')),name
    selected={}
    for finding in en['findings']:
        actions=finding.get('recommended_actions',[])
        assert len({a['action_id'] for a in actions})==len(actions)
        for action in actions:
            if action.get('code_examples',[]):
                selected.setdefault(finding['location']['file'],set()).add(action['action_id'])
                assert actions[0]['title'].startswith('Primary migration after upgrade')
                assert 'not evidence of current support' in action['steps'][0]
            if action['action_id'].startswith('alternative.'):
                assert not action.get('code_examples',[]) and action['title'].startswith('Alternative implementation:')
    expected={'standard/BeforeJca.java':{'reference.java-jca'},'bc/BeforeBc.java':{'reference.java-bc'},
        'crypto-js/app.cjs':{'reference.node-crypto-js'},'crypto-ts/app.ts':{'reference.node-crypto-ts'},
        'webcrypto-js/app.cjs':{'reference.node-webcrypto-js'},'webcrypto-ts/app.ts':{'reference.node-webcrypto-ts'},
        'missing/app.cjs':{'reference.node-crypto-js'},'newer/app.cjs':{'reference.node-crypto-js'},'canary/app.cjs':{'reference.node-crypto-js'},
        'legacy-java/C.java':{'reference.java-jca'}}
    assert selected==expected,(selected,expected)
    for f in en['findings']:
        for action in f.get('recommended_actions',[]):
            if not action.get('code_examples',[]):continue
            path=f['location']['file'];text=' '.join(action['steps'])
            if path=='missing/app.cjs':assert 'No exact scoped declaration' in text and 'Declared 25.9.0' not in text
            if path=='newer/app.cjs':assert 'do not downgrade' in text
            if path=='legacy-java/C.java':assert 'compilation target is 8' in text and 'not the running JVM' in text
    catalog=load(ROOT/'knowledge/curated/messages/reference-java-node.yml')
    fields={r['body']['fields']['output_id']:r['body']['fields'] for r in catalog if r['body']['language']=='en'}
    for f in en['findings']:
        for a in f['recommended_actions']:
            if a.get('code_examples',[]):
                for part in ['language','before','after']:assert a.get('code_examples',[])[0][part]==fields[a['action_id']]['example.'+part],(a['action_id'],part)
    def no_fixes(v):
        if isinstance(v,dict):
            assert not ({'fixes','artifactChanges'} & set(v))
            for value in v.values():no_fixes(value)
        elif isinstance(v,list):
            for value in v:no_fixes(value)
    for locale in ['en','ja']:
        folder=RUN/'reports'/locale
        markup=(folder/'report.html').read_text();md=(folder/'report.md').read_text()
        no_fixes(load(folder/'report.sarif'))
        assert ('更新後の移行例（第一候補）' if locale=='ja' else 'Primary migration after upgrade') in markup
        assert ('代替手段' if locale=='ja' else 'Alternative implementation:') in markup
        for row in catalog:
            if row['body']['language']!=locale or 'example.after' not in row['body']['fields']:continue
            field=row['body']['fields'];assert field['title'] in html.unescape(markup)
            for part in ['before','after']:assert '    '+field['example.'+part].replace('\n','\n    ') in md
        for path in folder.iterdir():
            if path.is_file():assert 'TASK095_PRIVATE_MARKER' not in path.read_text(),path.name
    for filename in ['cbom.json','dependency-sbom.json']:
        assert load(RUN/'reports/en'/filename)==load(RUN/'legacy-engine'/filename)==load(RUN/'old-kb'/filename)
    def native(value):
        ids={o['id']:o['occurrence_key'] for o in value['observations']}
        def normalize(v):
            if isinstance(v,dict):return {k:normalize(x) for k,x in v.items() if k!='run'}
            if isinstance(v,list):return [normalize(x) for x in v]
            return ids.get(v,v) if isinstance(v,str) else v
        result=normalize(value);result['observations'].sort(key=lambda o:o['occurrence_key'])
        for row in result['legacy_associations']:row['observation_ids'].sort()
        result['unassociated_observation_ids'].sort();return result
    for name in ['legacy-engine','old-kb']:
        assert native(load(RUN/'reports/en/scan.inventory.v1.json'))==native(load(RUN/name/'scan.inventory.v1.json')),name
    class Blocks(HTMLParser):
        def __init__(self):super().__init__();self.current=None;self.values=[]
        def handle_starttag(self,tag,attrs):
            if tag=='pre':self.current=''
        def handle_data(self,data):
            if self.current is not None:self.current+=data
        def handle_endtag(self,tag):
            if tag=='pre' and self.current is not None:self.values.append(self.current);self.current=None
    for locale in ['en','ja']:
        blocks=Blocks();blocks.feed((RUN/'reports'/locale/'report.html').read_text())
        for row in catalog:
            field=row['body']['fields']
            if row['body']['language']==locale and 'example.after' in field:
                for part in ['before','after']:assert field['example.'+part] in blocks.values,(locale,field['output_id'],part)
    write(OUT/'cli-acceptance-v2.json',{'passed':True,'source':evidence_identity.source_identity(ROOT),'selected':{k:sorted(v) for k,v in selected.items()},'assertions':['six source-family routes','explicit after-upgrade stage','primary first / alternatives code-free','version/build/missing/newer/conflict controls','locale-invariant JSON','exact displayed code','unchanged legacy detection/identity/risk fields and CBOM/dependency exports','no SARIF fixes','no synthetic private marker'],'artifacts':{str(p.relative_to(OUT)):sha(p) for p in RUN.rglob('*') if p.is_file()}})
    print('CLI acceptance PASS')

if __name__=='__main__':{'prepare':prepare,'legacy':legacy,'current':current,'assert':assertions}[sys.argv[1]]()
