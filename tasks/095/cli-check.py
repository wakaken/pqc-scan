from pathlib import Path
import hashlib,json,subprocess,sys
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/095/evidence/20261206-examples-01';RUN=OUT/'cli-v3';reuse=sys.argv[1:]==['--reuse-existing'];RUN.mkdir(exist_ok=reuse)
sys.path.insert(0,str(ROOT/'scripts'));import evidence_identity
source=evidence_identity.source_identity(ROOT);cap=json.loads((OUT/'capture-v3.json').read_text());assert evidence_identity.same_source(source,cap['source'])
BIN=ROOT/'target/task092-features/default/debug/pqc-scan';sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest();bh=sha(BIN);commands=json.loads((RUN/'commands.partial.json').read_text()) if reuse else []
def run(name,args,expected=0):
 assert sha(BIN)==bh
 command=[str(BIN),*map(str,args)]
 if reuse:
  row=next(r for r in commands if r['name']==name)
  assert row['command']==command and row['exit']==expected and row['expected']==expected
  assert row['binaryBefore']==row['binaryAfter']==bh
  raw=(RUN/row['stdout']).read_bytes()
  return json.loads(raw) if raw.strip().startswith((b'{',b'[')) else None
 p=subprocess.run(command,cwd=ROOT,capture_output=True,timeout=120)
 (RUN/(name+'.stdout')).write_bytes(p.stdout);(RUN/(name+'.stderr')).write_bytes(p.stderr)
 commands.append(dict(name=name,command=command,exit=p.returncode,expected=expected,stdout=name+'.stdout',stderr=name+'.stderr',binaryBefore=bh,binaryAfter=sha(BIN)))
 (RUN/'commands.partial.json').write_text(json.dumps(commands,indent=2)+'\n')
 assert p.returncode==expected,(name,p.returncode,p.stderr.decode());assert sha(BIN)==bh
 return json.loads(p.stdout) if p.stdout.strip().startswith((b'{',b'[')) else None
old=ROOT/'target/task094-source-v9/knowledge'
info=run('info',['kb','info']);assert info['records']['verified']==3557
run('publishable',['kb','validate',ROOT/'knowledge','--publishable'])
run('old-publishable',['kb','validate',old,'--publishable'])
diff=run('diff',['kb','diff',old,ROOT/'knowledge'])
inputs=RUN/'inputs'
if not reuse:
 inputs.mkdir()
 (inputs/'java').mkdir();(inputs/'java/Example.java').write_text('class Example { void request() throws Exception { java.security.Signature.getInstance("SHA256withRSA"); } }\n')
 (inputs/'java/pom.xml').write_text('<project><properties><maven.compiler.release>24</maven.compiler.release></properties></project>\n')
 node="import * as c from 'node:crypto'; const pair=c.generateKeyPairSync('rsa',{modulusLength:2048}); const s=c.createSign('RSA-SHA256'); s.update(Buffer.from('source evidence')); s.sign(pair.privateKey);\n"
 for ext in ['js','ts']:
  (inputs/ext).mkdir();(inputs/ext/('app.'+ext)).write_text(node)
  (inputs/ext/'package.json').write_text('{"engines":{"node":"25.9.0"}}\n')
 (inputs/'unknown.java').write_text('import java.security.Signature; class Unknown { void f() throws Exception { Signature.getInstance("SHA256withRSA"); } }\n')
 (inputs/'wrong.js').write_text("import * as c from 'node:crypto'; const pair=c.generateKeyPairSync('rsa',{modulusLength:2048}); c.publicEncrypt(pair.publicKey,Buffer.from('source evidence'));\n")
 (inputs/'jwt.js').write_text("import jwt from 'jsonwebtoken'; jwt.sign({},'synthetic-value',{algorithm:'RS256'});\n")
 (inputs/'comment.js').write_text("// c.createSign('RSA-SHA256').sign(privateKey);\nconst label='RSA';\n")
common=['scan',inputs,'--rules-dir',ROOT/'rules','--format','all','--inventory-json','--repository-scope','task095/reference']
reports=RUN/'reports'
for locale in ['en','ja']:run('report-'+locale,common+['--lang',locale,'--out-dir',reports/locale])
run('baseline',common+['--kb-dir',old,'--out-dir',RUN/'baseline'])
def load(p):return json.loads(p.read_text())
a=load(reports/'en/report.json');ja=load(reports/'ja/report.json');b=load(RUN/'baseline/report.json')
assert dict(a,generated_at=None)==dict(ja,generated_at=None), 'JSON locale invariant'
selected={}
for f in a['findings']:
 examples=[x for x in f.get('recommended_actions',[]) if x.get('code_examples')]
 if examples:selected.setdefault(f['location']['file'],set()).update(x['action_id'] for x in examples)
 assert len({x['action_id'] for x in f.get('recommended_actions',[])})==len(f.get('recommended_actions',[]))
catalog=json.loads((ROOT/'knowledge/curated/messages/reference-java-node.yml').read_text())
by_output={r['body']['fields']['output_id']:r['body']['fields'] for r in catalog if r['body']['language']=='en'}
for f in a['findings']:
 for action in f.get('recommended_actions',[]):
  if action['action_id'] in by_output:
   fields=by_output[action['action_id']];ex=action['code_examples'];assert len(ex)==1
   for key in ['before','after','language']:assert ex[0][key]==fields['example.'+key],(action['action_id'],key)
expected={'java/Example.java':{'reference.java-jca','reference.java-bc'},'js/app.js':{'reference.node-crypto-js','reference.node-webcrypto-js'},'ts/app.ts':{'reference.node-crypto-ts','reference.node-webcrypto-ts'}}
for path,ids in expected.items():assert selected.get(path)==ids,(path,selected)
assert set(selected)==set(expected),selected
for locale in ['en','ja']:
 html=(reports/locale/'report.html').read_text();md=(reports/locale/'report.md').read_text()
 for case in ['java-jca','java-bc','node-crypto-js','node-crypto-ts','node-webcrypto-js','node-webcrypto-ts']:
  fields=next(r['body']['fields'] for r in catalog if r['id']=='action:reference-'+case+'-'+locale)
  assert fields['title'] in html and fields['title'] in md,case
  assert all('    '+fields['example.'+part].replace('\n','\n    ') in md for part in ['after','before']),case
 assert 'publicSpki' in html and 'publicSpki' in md
 assert 'signWithPqc' not in html
 assert '実験的' in html if locale=='ja' else 'experimental' in html
 def no_fixes(value):
  if isinstance(value,dict):
   assert not ({'fixes','artifactChanges'} & set(value))
   for x in value.values():no_fixes(x)
  elif isinstance(value,list):
   for x in value:no_fixes(x)
 no_fixes(load(reports/locale/'report.sarif'))
def legacy(v):
 if isinstance(v,dict):return {k:legacy(x) for k,x in v.items() if k not in ['recommended_actions','generated_at']}
 if isinstance(v,list):return [legacy(x) for x in v]
 return v
assert legacy(a)==legacy(b),'unchanged legacy finding/summary fields'
for name in ['cbom.json','dependency-sbom.json']:assert load(reports/'en'/name)==load(RUN/'baseline'/name),name
# Normalize only run identity and run-scoped observation IDs, preserving all facts.
def native(value):
 ids={o['id']:o['occurrence_key'] for o in value['observations']}
 def normalize(v):
  if isinstance(v,dict):return {k:normalize(x) for k,x in v.items() if k!='run'}
  if isinstance(v,list):return [normalize(x) for x in v]
  return ids.get(v,v) if isinstance(v,str) else v
 result=normalize(value);result['observations'].sort(key=lambda o:o['occurrence_key'])
 for x in result['legacy_associations']:x['observation_ids'].sort()
 result['unassociated_observation_ids'].sort();return result
assert native(load(reports/'en/scan.inventory.v1.json'))==native(load(RUN/'baseline/scan.inventory.v1.json'))
assert evidence_identity.same_source(source,evidence_identity.source_identity(ROOT));assert sha(BIN)==bh
record=dict(commandReuse='Existing executed command receipts and unchanged outputs; Markdown assertion now accounts for standard four-space code-block syntax' if reuse else None,source=source,binarySha256=bh,capture='capture-v3.json',commands=commands,selected={k:sorted(v) for k,v in selected.items()},assertions={'sixRecipesActualSourceSelected':True,'unknownWrongPurposeJwtCommentsCodeFree':True,'jsonLocaleInvariant':True,'legacyFactsCbomDependencyNativeIdentical':True,'enJaHtmlMarkdownProjection':True,'noExecutableKbOrScannedCode':True},artifacts={str(p.relative_to(OUT)):sha(p) for p in RUN.rglob('*') if p.is_file()})
(OUT/'cli-check-v3.json').write_text(json.dumps(record,indent=2)+'\n');print('PASS',len(commands),'commands, six source-selected recipes')
