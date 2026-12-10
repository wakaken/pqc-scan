"""Create an unadmitted data draft from fixed executed owned configurations."""
from pathlib import Path
import hashlib
import json
import sys

ROOT=Path(__file__).resolve().parents[2]
OUT=ROOT/'tasks/099/evidence/20261207-middleware-01'
SHA=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
LOAD=lambda p:json.loads(p.read_text())

def dump(path,value):
    path.parent.mkdir(parents=True,exist_ok=True)
    path.write_text(json.dumps(value,ensure_ascii=False,indent=2)+'\n')

def record(id,body,evidence=()):
    return dict(id=id,verification='verified',reviewed_by='PENDING independent task099 admission',reviewed_at='2026-12-07',valid_from=None,valid_until=None,supersedes=[],evidence=list(evidence),body=body)

def eq(key,value):return dict(operator='equal',field=key,value=value)

def main(tag):
    dest=OUT/('knowledge-draft-'+tag);assert not dest.exists()
    rows={key:[] for key in ['sources','capabilities','messages','migration','detection']}
    sources=LOAD(OUT/'source-index-v3.json')
    refs={}
    for src in sources:
        assert SHA(ROOT/src['path'])==src['sha256']
        id='src:task099-'+src['id']
        rows['sources'].append(record(id,dict(kind='source',authority='primary',publisher='Official product source publisher',document=src['id'],edition=src['edition'],publication_status='released_source',uri=src['url'],retrieved_at='2026-12-07',sha256=src['sha256'],license='Publisher source terms apply; metadata and locators only.')))
        refs[src['id']]=dict(source_ref=id,locator='; '.join(l if isinstance(l,str) else l['needle'] for l in src['locators']),scope='Exact fixed source/API/configuration role; no deployment or PQC authentication assertion.')
    environments={r['id']:r for r in LOAD(OUT/'environments.json')}
    cases=[
        ('nginx-tls','nginx','nginx','conf','NGINX_SSL_PROTOCOLS_LEGACY','ssl_protocols','tls_server','nginx-v6.json'),
        ('openssh-client','openssh','ssh-client','conf','SSH_DH_GROUP1','KexAlgorithms','client','openssh-v6.json'),
        ('openssh-server','openssh','ssh-server','conf','SSH_DH_GROUP1','KexAlgorithms','server','openssh-v6.json'),
        ('apache-server','apache','apache','conf','HTTPD_SSLPROTOCOL_LEGACY','SSLProtocol','tls_server','apache-v5.json'),
        ('haproxy-frontend','haproxy','haproxy-frontend','cfg','HAPROXY_BIND_TLSV1','bind','frontend','haproxy-v6.json'),
        ('haproxy-backend','haproxy','haproxy-backend','cfg','TLS_VERSION_1_0','server','backend','haproxy-v6.json'),
        ('envoy-downstream','envoy','envoy-downstream','json','ENVOY_TLS_MIN_VERSION_LEGACY','tls_minimum_protocol_version','downstream','envoy-v8.json'),
        ('envoy-upstream','envoy','envoy-upstream','json','ENVOY_TLS_MIN_VERSION_LEGACY','tls_minimum_protocol_version','upstream','envoy-v8.json'),
    ]
    display=[]
    for index,(case,family,stem,ext,rule,directive,role,receipt) in enumerate(cases):
        env=environments[family];ssh=family=='openssh';op='configure_ssh_kex' if ssh else 'configure_groups'
        executed=LOAD(OUT/receipt)
        assert executed['passed'] and executed['inputsUnchanged']
        names=([s['id'] for s in sources if s['id'].startswith('openssh')] if ssh else
               [s['id'] for s in sources if s['id'].startswith(('nginx','openssl354'))] if family=='nginx' else
               [s['id'] for s in sources if s['id'].startswith(('apache','openssl355'))] if family=='apache' else
               [s['id'] for s in sources if s['id'].startswith(('haproxy','openssl351'))] if family=='haproxy' else
               [s['id'] for s in sources if s['id'].startswith(('envoy','boringssl'))])
        evidence=[refs[name] for name in names]
        execution='src:task099-execution-'+case
        rows['sources'].append(record(execution,dict(kind='source',authority='implementation_evidence',publisher='pqc-scan task099 fixed owned fixture runner',document='Remediation execution receipt v1',edition='tasks/099/evidence/20261207-middleware-01/'+receipt,publication_status='local_test_evidence',uri='https://github.com/wakaken/pqc-scan#local-execution-receipt-sha256-'+SHA(OUT/receipt),retrieved_at='2026-12-07',sha256=SHA(OUT/receipt),license='Repository test evidence; not user deployment attestation.')))
        cap='cap:task099-'+case+'-'+op
        backend='boringssl' if family=='envoy' else 'openssl'
        backend_version=env['backend'].split()[-1]
        conditions=[eq('library.version',env['version']),eq('backend',backend),eq('backend.version',backend_version),eq('configuration.role',role),eq('build.tls_enabled' if not ssh else 'build.hybrid_kex_enabled','true'),eq('peer.hybrid_available','true'),eq('authentication.host_key_and_user' if ssh else 'authentication.chain_and_hostname','true')]
        if not ssh:conditions.append(eq('tls.version','1.3'))
        if not ssh:
            conditions.append(eq('build.hybrid_group_enabled','true'))
            conditions.append(eq('build.fips','false') if family=='envoy' else eq('provider','default'))
        rows['capabilities'].append(record(cap,dict(kind='capability',subject='implementation:'+family+'-'+env['version'],operation=op,algorithm_ref='construction:ssh-mlkem768x25519-sha256' if ssh else 'construction:tls-x25519mlkem768',when=conditions,support='supported',requirements=['exact_tested_build_and_role','authenticated_dedicated_peer','actual_negotiation_and_application_transfer']),evidence))
        source_operation='configure_ssh_kex' if ssh else 'configure_protocols'
        facts=dict(binding='known',kind='configuration_directive',library=family,format=family,directive=directive,role=role,operation=source_operation,purpose='ssh_key_agreement' if ssh else 'tls_key_agreement')
        if family not in ['nginx','openssh']:
            values={k:v for k,v in facts.items() if k!='binding'}
            values['binding_ref']='det:rule-'+rule.lower()
            rows['detection'].append(record('det:task099-context-'+case,dict(kind='detection',adapter='lookup.v1',channel='configuration',language=None,key='source.remediation.'+rule+':'+role,target_ref=None,values=values,message_ref=None,rule=None),evidence))
        rows['migration'].append(record('guidance:reference-'+case,dict(kind='recommendation',match_field='finding.rule_id',match_value=rule,when=[eq('finding.rule_id',rule)]+[eq('occurrence.'+k,v) for k,v in facts.items()],order=270+index,terminal=False,action_ref='action:reference-'+case+'-en'),evidence))
        before=ROOT/'tasks/099/fixtures'/f'{stem}-before.{ext}';after=ROOT/'tasks/099/fixtures'/f'{stem}-after.{ext}'
        for path in [before,after]:assert executed['inputs'][str(path.relative_to(ROOT))]==SHA(path),'Displayed fixture must equal the executed input'
        display.append(dict(case=case,before=str(before.relative_to(ROOT)),after=str(after.relative_to(ROOT)),beforeSha256=SHA(before),afterSha256=SHA(after),executionReceipt=receipt))
        for locale in ['en','ja']:
            ja=locale=='ja';identity=env['product']+' '+role
            title=(identity+'のhybrid鍵共有設定' if ja else 'Hybrid key exchange for '+identity)
            prerequisites=(f'{identity}を維持し、必要な更新後にこの設定を使います。検証した版は{env["version"]}、実際の暗号実装は{env["backend"]}です。現在の製品版、実際にロードする暗号実装、必要なmodule・buildと接続相手の対応を個別に確認してください。固定版へ下げる指示ではありません。' if ja else f'Keep {identity}; use this configuration after required upgrades. Execution used {env["version"]} with {env["backend"]}. Check the current product edition, actually loaded cryptographic implementation, required modules/build and peer support separately. Do not downgrade to the test pin.')
            if not ssh:
                prerequisites+=(' local buildでX25519MLKEM768が有効であることを確認します。'+('検証環境はBoringSSLの非FIPS buildです。' if family=='envoy' else '検証環境はOpenSSL default providerを使用します。') if ja else ' Verify that the local build enables X25519MLKEM768. '+('Execution used a non-FIPS BoringSSL build.' if family=='envoy' else 'Execution used the OpenSSL default provider.'))
            caution=('パスは専用試験環境のものです。TLSでは/tmp/peer.pemと/tmp/peer.keyにlocalhost用の証明書と秘密鍵を用意し、接続するクライアントへ信頼するCAを認証済みの経路で渡します。proxyの/tmp/origin-ca.pemは別のorigin用CAです。CAとDNS名の検証を維持してください。' if ja else 'Paths belong to the dedicated test environment. Provision a localhost certificate and private key at /tmp/peer.pem and /tmp/peer.key, then transfer the trusted CA to clients through an authenticated channel. Proxy /tmp/origin-ca.pem is the dedicated origin CA. Preserve CA and DNS identity verification.')
            if ssh:
                caution=('専用sshdに/tmp/hostのhost keyと/root/.ssh/authorized_keysの公開鍵を用意します。clientの/tmp/userは対応する秘密鍵、/tmp/known_hostsは認証済み経路で受け取ったserver公開鍵です。HostName・port・Userとこれらのパスは管理する接続先に合わせます。StrictHostKeyCheckingと公開鍵認証を維持してください。' if ja else 'Provision the dedicated sshd host key at /tmp/host and user public key in /root/.ssh/authorized_keys. Client /tmp/user is the corresponding private key; /tmp/known_hosts contains the server public key transferred through an authenticated channel. Set HostName, port, User and paths for the controlled endpoint. Preserve StrictHostKeyChecking and public-key authentication.')
            if family=='haproxy':caution+=(' /tmp/combined.pemはfrontend証明書と秘密鍵を結合した秘密ファイルです。SNIがあればその名前を検証し、verifyhostはSNIがない場合の名前になります。' if ja else ' /tmp/combined.pem is a private file combining the frontend certificate and key. SNI supplies the verified identity when present; verifyhost supplies it only without SNI.')
            if family=='envoy':caution+=(' upstreamはtrusted_caと明示したDNS SAN条件の両方を維持します。SNIだけで認証を代用しないでください。' if ja else ' Preserve both trusted_ca and the explicit upstream DNS SAN condition; SNI alone does not replace authentication.')
            if family=='apache':caution+=(' /tmp/wwwを読み取り可能なdocument rootとして用意し、index.htmlにtask099 authenticated dataという応答本文を置きます。' if ja else ' Create readable document root /tmp/www with index.html containing the response body task099 authenticated data.')
            if family in ['haproxy','envoy']:
                caution+=(' 127.0.0.1:14444に別のTLS1.3 originを起動し、localhost用証明書、その秘密鍵と別CAを用意します。/index.htmlでtask099 authenticated dataを返す相手です。frontend/downstream例のorigin groupはX25519固定、backend/upstream例ではBeforeがX25519、AfterがX25519MLKEM768です。クライアントは127.0.0.1:14443へ接続し、frontend CAとlocalhostを検証します。' if ja else ' Start a separate TLS1.3 origin at 127.0.0.1:14444 with its own localhost certificate, key and dedicated CA. It serves task099 authenticated data at /index.html. Its group stays X25519 for frontend/downstream examples; backend/upstream examples use X25519 Before and X25519MLKEM768 After. Clients connect to 127.0.0.1:14443 and verify the frontend CA and localhost.')
            caution+=(' この例はhybrid鍵共有であり、PQC証明書・host key認証の例ではありません。' if ja else ' This is hybrid key establishment, not PQC certificate or host-key authentication.')
            validation=('Beforeは同じ専用環境のclassical通信対照、Afterはhybrid通信対照です。実ソースをそのまま置換する差分ではありません。設定を検証して読み込み、意図した役割で認証付き通信と固定データの転送、合意group/KEXを確かめます。非共通group、無効・未対応設定、誤ったCA・DNS名・host key・ユーザー鍵と役割・優先順位を別々に試験してください。proxyは両区間を個別に確認します。' if ja else 'Before is the classical control in the same dedicated environment; After is the hybrid control. These are not patches for the detected source. Validate/load the configuration, then prove authenticated application transfer and negotiated group/KEX for the intended role. Separately reject disjoint groups, invalid/unsupported settings, wrong CA/DNS/host key/user key and role/precedence mistakes. Verify each proxy TLS leg independently.')
            fields={'output_id':'reference.'+case,'title':title,'priority':'advisory','rationale':title,'remediation.kind':'configuration','example.language':'json' if family=='envoy' else 'text','example.before':before.read_text(),'example.after':after.read_text(),'remediation.prerequisites':prerequisites,'remediation.cautions':caution,'remediation.validation':validation,'remediation.migration.role':'primary','remediation.migration.stage':'after_upgrade','remediation.migration.version_field':'project.library.'+family,'remediation.migration.minimum_version':env['version'],'remediation.migration.tested_version':env['version'],'remediation.capability.'+op:cap}
            values=['advice.reference.'+case]+[fields[k] for k in ['remediation.kind','example.language','example.before','example.after']]
            for prefix in ['remediation.capability.','remediation.migration.']:
                for k in sorted(k for k in fields if k.startswith(prefix)):values.extend([k,fields[k]])
            binding=dict(source_ref=execution,locator='tasks/099/evidence/20261207-middleware-01/'+receipt,scope='remediation.execution.v1:'+hashlib.sha256(json.dumps(values,ensure_ascii=False,separators=(',',':')).encode()).hexdigest())
            rows['messages'].append(record('action:reference-'+case+'-'+locale,dict(kind='message',action_id='advice.reference.'+case,language=locale,fields=fields,steps=[prerequisites,caution,validation],references=[next(s['url'] for s in sources if s['id']==names[0])]),evidence+[binding]))
    manifest=LOAD(ROOT/'knowledge/manifest.json')
    for entry in manifest['files']:
        path=dest/entry['path'];path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes((ROOT/'knowledge'/entry['path']).read_bytes())
    path=dest/'curated/detection/occurrence-context.yml';old=LOAD(path)
    for r in old:
        if r['id']=='det:occurrence-42':
            r['body']['values']['purpose']='tls_key_agreement'
            r['reviewed_by']='PENDING independent task099 admission'
            r['reviewed_at']='2026-12-07'
    dump(path,old)
    for entry in manifest['files']:
        if entry['path']=='curated/detection/occurrence-context.yml':entry['sha256']=SHA(path)
    for kind,value in rows.items():
        name=f'curated/{kind}/reference-middleware.yml';dump(dest/name,value);manifest['files'].append(dict(path=name,role='curated',sha256=SHA(dest/name)))
    manifest['required_capabilities'].append('middleware-reference-context.v1');manifest['required_capabilities'].sort();manifest['files'].sort(key=lambda r:r['path']);dump(dest/'manifest.json',manifest)
    dump(OUT/('display-bindings-'+tag+'.json'),display)
    print(dest)

if __name__=='__main__':main(sys.argv[1])
