"""Real static CLI/export compatibility. None of the inspected inputs execute."""
from pathlib import Path
import hashlib,html,json,subprocess,sys
ROOT=Path(__file__).resolve().parents[2]
OUT=ROOT/'tasks/099/evidence/20261207-middleware-01'
INPUT=OUT/'cli/inputs'
TAG=sys.argv[2] if len(sys.argv)>2 else 'final8'
REPORT=OUT/'cli'/('reports-'+TAG)
OLDKB=OUT/'cli'/('old-kb-'+TAG)
SHA=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
LOAD=lambda p:json.loads(p.read_text())
sys.path.insert(0,str(ROOT/'scripts'))
import evidence_identity
def save(path,value):
    with path.open('x') as f:json.dump(value,f,ensure_ascii=False,indent=2);f.write('\n')
def envoy(up):
    prefix,indent,kind=(' clusters:\n - name: origin\n   transport_socket:\n','     ','UpstreamTlsContext') if up else (' listeners:\n - name: ingress\n   filter_chains:\n   - transport_socket:\n','       ','DownstreamTlsContext')
    return f"static_resources:\n{prefix}{indent}name: envoy.transport_sockets.tls\n{indent}typed_config:\n{indent}  '@type': type.googleapis.com/envoy.extensions.transport_sockets.tls.v3.{kind}\n{indent}  common_tls_context:\n{indent}    tls_params:\n{indent}      tls_minimum_protocol_version: TLSv1_0\n"
def prepare():
    INPUT.mkdir(parents=True,exist_ok=False)
    rows={
        'nginx/nginx.conf':'http {\n server {\n  ssl_protocols TLSv1.1;\n }\n}\n',
        'ssh-client/ssh_config':'KexAlgorithms diffie-hellman-group1-sha1\n',
        'ssh-server/sshd_config':'KexAlgorithms diffie-hellman-group1-sha1\n',
        'apache/httpd.conf':'<VirtualHost 127.0.0.1:443>\n SSLEngine on\n SSLProtocol -all +TLSv1.0\n</VirtualHost>\n',
        'ha-front/haproxy.cfg':'frontend ingress\n bind 127.0.0.1:443 ssl crt cert.pem force-tlsv10\n',
        'ha-back/haproxy.cfg':'backend origin\n server dedicated 127.0.0.1:444 ssl ca-file ca.pem verify required verifyhost localhost ssl-min-ver TLSv1.0\n',
        'envoy-down/envoy.yaml':envoy(False),'envoy-up/envoy.yaml':envoy(True),
    }
    expected={path:'reference.'+case for path,case in zip(rows,['nginx-tls','openssh-client','openssh-server','apache-server','haproxy-frontend','haproxy-backend','envoy-downstream','envoy-upstream'])}
    rows['ssh-host/ssh_config']='Host *\nKexAlgorithms diffie-hellman-group1-sha1\n'
    rows['ssh-include/sshd_config']='Include other\nKexAlgorithms diffie-hellman-group1-sha1\n'
    rows['ssh-override/ssh_config']='KexAlgorithms curve25519-sha256\nKexAlgorithms diffie-hellman-group1-sha1\n'
    rows['apache-off/httpd.conf']=rows['apache/httpd.conf'].replace('SSLEngine on','SSLEngine off')
    rows['apache-include/httpd.conf']='Include another.conf\n'+rows['apache/httpd.conf']
    rows['ha-mixed/haproxy.cfg']=rows['ha-front/haproxy.cfg'].replace('frontend ingress','listen mixed')
    rows['ha-ssl-name/haproxy.cfg']='backend origin\n server ssl 127.0.0.1:444 ssl-min-ver TLSv1.0\n'
    rows['envoy-metadata/envoy.yaml']=envoy(False).replace('tls_params:','metadata:')
    rows['envoy-wrong-role/envoy.yaml']=envoy(False).replace('DownstreamTlsContext','UpstreamTlsContext')
    rows['envoy-flow/envoy.yaml']='static_resources: {listeners: []}\nnode:\n metadata:\n  tls_minimum_protocol_version: TLSv1_0\n'
    rows['sibling/package.json']='{"engines":{"node":"25.9.0"},"dependencies":{"nginx":"1.28.1"}}\n'
    rows['privacy/nginx.conf']='# password="TASK099_SECRET_CANARY"\n# <img src=x onerror="TASK099_INJECTION">\n'+rows['nginx/nginx.conf']
    expected['privacy/nginx.conf']='reference.nginx-tls'
    for path,text in rows.items():
        p=INPUT/path;p.parent.mkdir(parents=True,exist_ok=True);p.write_text(text)
    save(OUT/'cli-inputs.json',dict(files={str(p.relative_to(INPUT)):SHA(p) for p in INPUT.rglob('*') if p.is_file()},expected=expected,execution='Only static owned input bytes; no project/dependency execution or resolution.'))
def drive(kind):
    old=kind=='baseline'
    binary=ROOT/('target/task098-binaries/final-default' if old else 'target/task099-binaries/final8-default')
    kb=ROOT/'target/task098-final-final5/knowledge' if kind in ['baseline','old-kb'] else ROOT/'knowledge'
    for locale in ['en','ja'] if kind=='current' else ['en']:
        dest=REPORT/locale if kind=='current' else OLDKB if kind=='old-kb' else OUT/'cli'/kind;assert not dest.exists()
        before=evidence_identity.source_identity(ROOT);bh=SHA(binary)
        argv=[str(binary),'scan',str(INPUT),'--rules-dir',str(ROOT/'rules'),'--kb-dir',str(kb),'--format','all','--inventory-json','--repository-scope','task099/owned-static','--lang',locale,'--out-dir',str(dest)]
        r=subprocess.run(argv,cwd=ROOT,capture_output=True,text=True,timeout=180)
        save(OUT/f'cli-{kind}-{locale}-{TAG}.json',dict(command=argv,exit=r.returncode,stdout=r.stdout,stderr=r.stderr,source=before,sourceUnchanged=evidence_identity.same_source(before,evidence_identity.source_identity(ROOT)),binaryBefore=bh,binaryAfter=SHA(binary),kbManifestSha256=SHA(kb/'manifest.json'),inputsSha256=SHA(OUT/'cli-inputs.json'),files={p.name:SHA(p) for p in dest.iterdir() if p.is_file()}))
        assert r.returncode==0 and SHA(binary)==bh
        print(kind,locale,'PASS',flush=True)
def assertions():
    en=LOAD(REPORT/'en/report.json');ja=LOAD(REPORT/'ja/report.json');old=LOAD(OUT/'cli/baseline/report.json');old_kb=LOAD(OLDKB/'report.json')
    assert dict(en,generated_at=None)==dict(ja,generated_at=None)
    strip=lambda r:[{k:v for k,v in f.items() if k!='recommended_actions'} for f in r['findings']]
    assert strip(old)==strip(en)==strip(old_kb),'Legacy detection/identity/risk changed'
    for name in ['cbom.json','dependency-sbom.json']:
        assert LOAD(OUT/'cli/baseline'/name)==LOAD(REPORT/'en'/name)==LOAD(OLDKB/name),name
    inventories=[LOAD(path/'scan.inventory.v1.json') for path in [OUT/'cli/baseline',REPORT/'en',OLDKB]]
    for inventory in inventories:
        ids={o['id']:o['occurrence_key'] for o in inventory['observations']}
        def visit(x):
            if isinstance(x,str): return ids.get(x,x)
            if isinstance(x,list): return [visit(v) for v in x]
            if isinstance(x,dict): return {k:visit(v) for k,v in x.items()}
            return x
        normalized=visit(inventory);normalized['run'].pop('id');normalized['run'].pop('generated_at')
        inventory.clear();inventory.update(normalized)
    assert inventories[0]==inventories[1]==inventories[2],'Native inventory/reference/assurance changed'
    fields={r['body']['fields']['output_id']:r['body']['fields'] for r in LOAD(ROOT/'knowledge/curated/messages/reference-middleware.yml') if r['body']['language']=='en'}
    for before,after in zip(old['findings'],en['findings']):
        assert before.get('recommended_actions',[])==[a for a in after.get('recommended_actions',[]) if a['action_id'] not in fields],'Existing action payload/order changed'
    selected={}
    for finding in en['findings']:
        actions=finding.get('recommended_actions',[]);assert len({a['action_id'] for a in actions})==len(actions)
        for action in actions:
            if action.get('code_examples'):
                assert action['action_id'] in fields
                selected[finding['location']['file']]=action['action_id']
                for part in ['language','before','after']:assert action['code_examples'][0][part]==fields[action['action_id']]['example.'+part]
    assert selected==LOAD(OUT/'cli-inputs.json')['expected'],(selected,LOAD(OUT/'cli-inputs.json')['expected'])
    assert all(not a.get('code_examples') for f in old_kb['findings'] for a in f.get('recommended_actions',[]))
    for locale in ['en','ja']:
        folder=REPORT/locale
        for p in folder.iterdir():
            if p.is_file():assert 'TASK099_SECRET_CANARY' not in p.read_text(),p.name
        markup=(folder/'report.html').read_text();assert '<img src=x onerror=' not in markup
        for field in fields.values():
            for part in ['before','after']:assert field['example.'+part] in html.unescape(markup)
        assert all('fixes' not in result for run in LOAD(folder/'report.sarif')['runs'] for result in run['results'])
    save(OUT/('cli-acceptance-'+TAG+'.json'),dict(status='PASS',source=evidence_identity.source_identity(ROOT),selected=selected,findingCount=len(en['findings']),checks=['actual old/new binaries and KB compatibility','ENJA machine parity','whole displayed config bytes','all eight roles and code-free negative contexts','unchanged finding/asset/risk/assurance/CBOM/inventory','privacy/escaping','no SARIF fixes']))
if __name__=='__main__':{'prepare':prepare,'baseline':lambda:drive('baseline'),'current':lambda:drive('current'),'old-kb':lambda:drive('old-kb'),'assert':assertions}[sys.argv[1]]()
