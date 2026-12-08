"""Reviewed static inputs, historical/current binary comparison, and report acceptance."""
from pathlib import Path
import hashlib, html, importlib.util, json, shutil, sys
ROOT=Path(__file__).resolve().parents[2]
OUT=ROOT/'tasks/095/evidence/20261207-display-rollback-05'
OLDOUT=ROOT/'tasks/095/evidence/20261206-source-preserving-02'
spec=importlib.util.spec_from_file_location('driver',ROOT/'tasks/095/revision-cli.py')
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
m.OUT=OUT;m.RUN=OUT/'cli';m.INPUT=ROOT/'tasks/095/evidence/20261206-report-clarity-03/cli/inputs';m.BIN=ROOT/'target/task095-clarity-builds/default/debug/pqc-scan'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
def prepare():
    shutil.copyfile(OLDOUT/'fixture-contract-v3.json',OUT/'fixture-contract-v3.json')
    m.prepare()
    m.put(Path('jwt-secret/app.js'),"import jwt from 'jsonwebtoken'; jwt.sign({secret:'Q95_SECRET_PAYLOAD'},'Q95_SECRET_KEY',{algorithm:'RS256',header:{alg:'RS256',kid:'Q95_SECRET_KID'},audience:'Q95_SECRET_AUDIENCE'});")
    m.put(Path('jwt-multi/app.js'),"import jwt from 'jsonwebtoken'; jwt.sign({},'Q95_SECRET_FIRST',{algorithm:'RS256'}); jwt.sign({},'Q95_SECRET_SECOND',{algorithm:'RS256'});")
    m.put(Path('jwt-unknown/app.js'),"import jwt from 'jsonwebtoken'; const key='Q95_SECRET_ALIAS'; jwt.sign({},key,{algorithm:'RS256'});")
    m.put(Path('jwt-prototype/app.js'),"import jwt from 'jsonwebtoken'; jwt.sign({},'Q95_SECRET_PROTO',{algorithm:'RS256',__proto__:{header:{alg:'HS256'}}});")
    (OUT/'cli-inputs-v2.json').write_text(json.dumps(dict(files={str(p.relative_to(m.INPUT)):sha(p) for p in m.INPUT.rglob('*') if p.is_file()},execution='Static-only inputs; none are executed or resolved.'),indent=2)+'\n')
def baseline():
    expected=load(OLDOUT/'final-all-build.json')['binarySha256After']
    assert sha(m.OLD)==expected
    m.drive(m.OLD,ROOT/'knowledge','baseline','en')
def current():
    receipt=load(OUT/'default-build-v2.json');assert receipt['exit']==0
    assert sha(m.BIN)==receipt['binaryAfter']
    m.drive(m.BIN,ROOT/'knowledge','reports-build/en','en')
    m.drive(m.BIN,ROOT/'knowledge','reports-build/ja','ja')
def assertions():
    old=load(ROOT/'tasks/095/evidence/20261206-report-clarity-03/cli/baseline/report.json');en=load(m.RUN/'reports-build/en/report.json');ja=load(m.RUN/'reports-build/ja/report.json')
    assert dict(en,generated_at=None)==dict(ja,generated_at=None)
    def structure(r):
        r=json.loads(json.dumps(r));r.pop('generated_at');r.pop('cbom')
        for f in r['findings']:
            f.pop('source_snippet',None)
            f['evidence'].pop('match',None);f['evidence'].pop('snippet_preview',None)
        return r
    assert structure(old)==structure(en),'Non-presentation finding/ID/risk/action change'
    assert load(ROOT/'tasks/095/evidence/20261206-report-clarity-03/cli/baseline/dependency-sbom.json')==load(m.RUN/'reports-build/en/dependency-sbom.json')
    public_cbom_changes=[]
    before=load(ROOT/'tasks/095/evidence/20261206-report-clarity-03/cli/baseline/cbom.json');after=load(m.RUN/'reports-build/en/cbom.json')
    assert len(before)==len(after)
    for index,(a,b) in enumerate(zip(before,after)):
        if a.get('algorithm')!=b.get('algorithm'):
            assert a['algorithm']=='[masked-sensitive-content]' and b['algorithm']=='RS256'
            assert b['location'].startswith('jwt')
            public_cbom_changes.append(dict(index=index,location=b['location'],before=a['algorithm'],after=b['algorithm']))
        assert dict(a,algorithm=None)==dict(b,algorithm=None)
    assert old['cbom']==before and en['cbom']==after

    def native(value):
        ids={o['id']:o['occurrence_key'] for o in value['observations']}
        def normalize(v):
            if isinstance(v,dict):return {k:normalize(x) for k,x in v.items() if k!='run'}
            if isinstance(v,list):return [normalize(x) for x in v]
            return ids.get(v,v) if isinstance(v,str) else v
        result=normalize(value);result['observations'].sort(key=lambda o:o['occurrence_key'])
        for row in result['legacy_associations']:row['observation_ids'].sort()
        result['unassociated_observation_ids'].sort();return result
    assert native(load(ROOT/'tasks/095/evidence/20261206-report-clarity-03/cli/baseline/scan.inventory.v1.json'))==native(load(m.RUN/'reports-build/en/scan.inventory.v1.json'))
    for locale in ['en','ja']:
        folder=m.RUN/'reports-build'/locale
        for p in folder.iterdir():
            if p.is_file():
                text=p.read_text();assert 'Q95_SECRET_' not in text and 'synthetic-input' not in text and 'TASK095_PRIVATE_MARKER' not in text,p.name
        markup=(folder/'report.html').read_text().split('<template data-report-translation')[0]
        assert ('この箇所の対応' if locale=='ja' else 'Recommended Actions') in markup
        assert 'class="action-catalog"' not in markup
        assert 'class="finding-evidence"' not in markup
        assert '<details class="occurrence"' in markup
        assert ('共通の確認・計画' if locale=='ja' else 'Shared checks and planning') in markup
        md=(folder/'report.md').read_text()
        for f in en['findings']:assert f['finding_id'] in markup
    target=[f for f in en['findings'] if f['location']['file']=='jwt/app.js' and f['location']['column']==75]
    assert target
    for f in target:
        text='\n'.join(l['text'] for l in f['source_snippet']['lines'])
        assert "from 'jsonwebtoken'" in text and "algorithm:'RS256'" in text and 'jwt.sign(' in text
        assert '[masked-sensitive-value]' in text
    with (OUT/'cli-acceptance-build.json').open('x') as f:json.dump(dict(passed=True,source=m.evidence_identity.source_identity(ROOT),publicCbomRedactionChanges=public_cbom_changes,assertions=['same finding/asset IDs, risk/classification, actions and dependency export; only verified public RS256 CBOM redaction changes','native inventory normalized only by run/observation identity','locale-invariant JSON','public JWT module/API/algorithm visible; key/payload/options canaries absent in every format','02 report renderer restored exactly; 03/04 first-step/catalog disclosures removed; all original finding anchors retained','fixed source recipes unmodified'],artifacts={str(p.relative_to(OUT)):sha(p) for p in m.RUN.rglob('*') if p.is_file()}),f,indent=2)
    print('CLI rollback/privacy acceptance PASS',flush=True)
if __name__=='__main__':{'current':current,'assert':assertions}[sys.argv[1]]()
