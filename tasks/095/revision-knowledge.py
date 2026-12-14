"""Create a reviewable KB draft from executed owned fixtures; no auto-admission."""
from pathlib import Path
import copy, hashlib, json, sys

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / 'tasks/095/evidence/20261206-source-preserving-02'
FIX = ROOT / 'tasks/095/fixtures'
sha = lambda raw: hashlib.sha256(raw).hexdigest()
load = lambda p: json.loads(p.read_text())
def dump(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + '\n')

def draft():
    rows = {k: load(ROOT / f'target/task095-source-v3/knowledge/curated/{k}/reference-java-node.yml')
            for k in ['sources', 'capabilities', 'messages', 'migration', 'detection']}
    original_messages = copy.deepcopy(rows['messages'])
    for record in rows['capabilities']:
        body = record['body']
        if body['subject'] in ['runtime:openjdk', 'library:bouncycastle-java'] or 'java-' in record['id']:
            body['when'] = [c for c in body['when'] if not c['field'].startswith('implementation.runtime.')]
        if 'java-bc' in record['id']:
            body['when'].append({'operator':'version_range','field':'implementation.runtime.version','min':'8.0.0','max_exclusive':'25.0.0'})
        if body['subject'] != 'library:bouncycastle-java' and 'java-bc' not in record['id']:
            # Keep the already admitted, bounded API support ranges. Exact
            # fixture editions belong to execution evidence, not support bounds.
            body['when'] = [c for c in body['when'] if not (c['operator']=='equal' and c['field'] in ['library.version','backend.version'])]
    for case in ['java-jca','java-bc','node-crypto-js','node-crypto-ts','node-webcrypto-js','node-webcrypto-ts']:
        receipt = OUT / (case + '-v3.json')
        assert load(receipt)['passed']
        primary = next(r for r in rows['migration'] if r['id'] == 'guidance:reference-' + case)
        java = case.startswith('java-'); bc = case == 'java-bc'; web = 'webcrypto' in case
        base = primary['body']['when']
        if java:
            base.append({'operator':'equal','field':'occurrence.implementation','value':'bouncycastle' if bc else 'standard_jdk'})
        if web:
            for c in base:
                c['value'] = {'occurrence.library':'node:webcrypto','occurrence.api':'webcrypto.subtle.generateKey','occurrence.operation':'generate_keypair'}.get(c['field'], c['value'])
        version_field = 'project.library.java.security' if bc else 'project.runtime.java' if java else 'project.runtime.node'
        minimum = '1.85.0' if bc else '24.0.0' if java else '24.7.0' if web else '24.6.0'
        tested = '1.85.0' if bc else '24.0.2' if java else '25.9.0'
        before = ('BeforeBc.java' if bc else 'BeforeJca.java') if java else ('webcrypto' if web else 'crypto') + '-before.' + ('ts' if case.endswith('-ts') else 'cjs')
        after = before.replace('Before','After').replace('-before.','-after.')
        for locale in ['en', 'ja']:
            message = next(r for r in rows['messages'] if r['id'] == f'action:reference-{case}-{locale}')
            fields = message['body']['fields']; ja = locale == 'ja'
            fields.update({'remediation.migration.role':'primary','remediation.migration.stage':'after_upgrade',
                           'remediation.migration.version_field':version_field,'remediation.migration.minimum_version':minimum,
                           'remediation.migration.tested_version':tested,
                           'example.before':(FIX / before).read_text(),'example.after':(FIX / after).read_text()})
            if java:
                if bc:
                    prereq = ('BC JCAを維持し、bcprov-jdk18onのAPI・版とBC providerの登録を確認してください。provider objectから文字列指定へ移る場合も登録手順が必要です。JDK 24はBCの必須条件ではありません。この例にはJava 8以降の構文・APIが必要です。Java 8向けにコンパイルし、Oracle JDK 21とTemurin 24で実行しました。Java 8での実行は未検証です。' if ja else 'Keep BC JCA and check the bcprov-jdk18on API/release and BC provider registration. Moving from a provider object to the string-provider example also requires registration. BC does not require JDK 24. This example needs Java 8 or later syntax/APIs. It was compiled for release 8 and executed on Oracle JDK 21 and Temurin 24; execution on Java 8 is untested.')
                else:
                    prereq = ('標準JCAと既存のJDK配布元を維持し、ML-DSA APIとSUN providerを確認してください。JDK 24で機能が導入されました。検証環境はTemurin 24.0.2+12であり、配布元の変更やその版への固定を要求しません。Java 8向けにコンパイルできますが、ML-DSAの実行には対応JDKが必要です。RSA用のSunRsaSignからML-DSA用のSUNへ指定を変更します。' if ja else 'Keep standard JCA and the existing JDK distribution; check ML-DSA APIs and the SUN provider. The feature was introduced in JDK 24. The fixture used Temurin 24.0.2+12; this does not require changing distribution or pinning that release. The source compiles for Java 8 bytecode but ML-DSA execution requires the supported JDK. Change the bundled provider selector from SunRsaSign for RSA to SUN for ML-DSA.')
            else:
                prereq = ('Node WebCryptoを維持し' if web else 'Node cryptoを維持し') if ja else ('Keep Node WebCrypto; ' if web else 'Keep Node crypto; ')
                prereq += (f'、Node {minimum}の機能導入境界と実際のOpenSSL/PQC buildを確認してください。実行環境はNode 25.9.0 / OpenSSL 3.5.5です。この検証版への固定やダウングレードは要求しません。' if ja else f'check the Node {minimum} feature boundary and actual OpenSSL/PQC build. Execution used Node 25.9.0 / OpenSSL 3.5.5; do not pin or downgrade to that test version.')
                if case.endswith('-ts'):
                    prereq += (' TypeScript 5.9.3 / @types/node 25.0.0でstrictコンパイルしました。配備先の型とAPIを確認してください。' if ja else ' Strict compilation used TypeScript 5.9.3 / @types/node 25.0.0; check the deployed typings and API.')
                else:
                    prereq += (' JavaScript例はCommonJSの.cjs形式です。' if ja else ' The JavaScript example uses CommonJS .cjs format.')
            fields['remediation.prerequisites'] = prereq
            message['body']['steps'] = [prereq, fields['remediation.cautions'], fields['remediation.validation']]
            # The prospective target still needs full operation-specific support.
            values = [message['body']['action_id']] + [fields[k] for k in ['remediation.kind','example.language','example.before','example.after']]
            for prefix in ['remediation.capability.', 'remediation.migration.']:
                for k in sorted(k for k in fields if k.startswith(prefix)): values.extend([k, fields[k]])
            digest = sha(json.dumps(values,ensure_ascii=False,separators=(',',':')).encode())
            for e in message['evidence']:
                if e['scope'].startswith('remediation.execution.v1:'):
                    e['scope'] = 'remediation.execution.v1:' + digest
                    e['locator'] = str(receipt.relative_to(ROOT))
            alt = copy.deepcopy(message)
            alt['id'] = f'action:alternative-{case}-{locale}'
            alt['body']['action_id'] = 'advice.alternative.' + case
            target = '標準JCA' if bc else 'BC JCA' if java else 'Node crypto' if web else 'Node WebCrypto'
            en_target = 'standard JCA' if bc else 'BC JCA' if java else 'Node crypto' if web else 'Node WebCrypto'
            alt_text = (f'代替手段: {target}への変更。第一候補の経路が使えない場合に、API・provider・配備条件・相互運用と鍵形式の変更を別途評価してください。ここには置換コードを掲載しません。' if ja else f'Alternative: switch to {en_target}. If the primary route is unsuitable, separately assess API/provider/deployment, interoperability and key-format changes. No replacement code is supplied here.')
            alt['body']['fields'] = {'output_id':'alternative.' + case, 'title':alt_text.split('。')[0] if ja else f'Alternative implementation: {en_target}',
                                     'priority':'advisory','rationale':alt_text,'remediation.kind':'strategy',
                                     'remediation.migration.role':'alternative','remediation.cautions':alt_text}
            alt['body']['steps'] = [alt_text]
            alt['evidence'] = [e for e in alt['evidence'] if not e['scope'].startswith('remediation.execution.v1:')]
            rows['messages'].append(alt)
        alt_rec = copy.deepcopy(primary)
        alt_rec['id'] = 'guidance:alternative-' + case
        alt_rec['body']['order'] = 2 + primary['body']['order']
        alt_rec['body']['action_ref'] = f'action:alternative-{case}-en'
        rows['migration'].append(alt_rec)
        source = next(r for r in rows['sources'] if r['id'] == 'src:task095-execution-' + case)
        source['body'].update(edition=str(receipt.relative_to(ROOT)), sha256=sha(receipt.read_bytes()),
                              uri='https://github.com/wakaken/pqc-scan#local-execution-receipt-sha256-' + sha(receipt.read_bytes()))
    # A package update cannot make a Java 7-or-earlier runtime load jdk18on.
    bc = next(r for r in rows['migration'] if r['id']=='guidance:reference-java-bc')
    runtime = copy.deepcopy(bc);runtime['id']='guidance:java-bc-runtime-upgrade'
    runtime['body']['order']=169;runtime['body']['action_ref']='action:java-bc-runtime-upgrade-en'
    runtime['body']['when'] += [{'operator':'equal','field':'project.runtime.java.kind','value':'exact_declaration'},
                               {'operator':'version_range','field':'project.runtime.java.declared_version','min':'0.0.0','max_exclusive':'8.0.0'}]
    rows['migration'].append(runtime)
    build=copy.deepcopy(runtime);build['id']='guidance:java-bc-build-target-upgrade'
    for condition in build['body']['when']:
        condition['field']=condition['field'].replace('project.runtime.java.','project.build.java.')
    rows['migration'].append(build)
    for locale in ['en','ja']:
        msg=copy.deepcopy(next(r for r in rows['messages'] if r['id']=='action:alternative-java-bc-'+locale))
        msg['id']='action:java-bc-runtime-upgrade-'+locale;msg['body']['action_id']='advice.java-bc-runtime-upgrade'
        text='Java 8より古い版の宣言があります。このbcprov-jdk18onと参考例にはJava 8以降の構文・APIが必要です。ビルド対象とランタイムの指定を区別し、必要な設定を更新してください。実際のJVMの版は未確認です。JDK 24への固定は不要です。実行検証はJava 21・24で行い、Java 8での実行は未検証です。' if locale=='ja' else 'A Java baseline older than 8 is declared. This bcprov-jdk18on artifact and example need Java 8-or-later syntax/APIs. Distinguish compilation targets from runtime requirements and update the relevant settings. The running JVM version is unconfirmed; JDK 24 is not required. Execution covered Java 21/24; Java 8 runtime execution is untested.'
        msg['body']['fields'].update(output_id='reference.java-bc-runtime-upgrade',title='古いJavaの宣言を確認（第一候補の準備）' if locale=='ja' else 'Review an older Java baseline declaration',rationale=text)
        msg['body']['fields']['remediation.migration.role']='primary';msg['body']['fields']['remediation.cautions']=text
        msg['body']['steps']=[text];rows['messages'].append(msg)
    template = copy.deepcopy(rows['detection'][0])
    for selector, implementation, provider in [('SunRsaSign','standard_jdk','SunRsaSign'),('BC','bouncycastle','BC'),('BC-object','bouncycastle','BC-object'),('default','unknown','default'),('dynamic','unknown','dynamic')]:
        r = copy.deepcopy(template)
        r['id'] = 'det:task095-provider-' + selector.lower()
        r['body']['key'] = 'source.implementation.java.provider:' + selector
        r['body']['values'] = {'api':'java.security.Signature.getInstance','implementation':implementation,'provider':provider}
        r['body']['values']['provider_mode'] = 'object' if selector=='BC-object' else 'default_selection' if selector=='default' else 'dynamic' if selector=='dynamic' else 'name'
        if selector=='BC-object': r['body']['values']['provider']='BC'
        if selector in ['default','dynamic']: r['body']['values']['provider']='unknown'
        if implementation == 'bouncycastle': r['body']['values']['package'] = 'org.bouncycastle:bcprov-jdk18on'
        r['evidence']=[{'source_ref':'src:task095-jdk24-signature','locator':'getInstance(String,String) / getInstance(String,Provider); default selection is not provider identity','scope':'API overload and provider selection mode only; no installed-provider claim.'}]
        if selector=='SunRsaSign':
            r['evidence'].append({'source_ref':'src:task095-jdk24-provider','locator':'SunRsaSign / SUN provider implementations','scope':'Bundled standard JDK provider identity, distinct from JDK distribution.'})
        if implementation=='bouncycastle':
            r['evidence'].append({'source_ref':'src:library-history-bcjava185-provider','locator':'BouncyCastleProvider / PROVIDER_NAME BC; new provider object versus registered provider name','scope':'BC identity only; passing a provider object does not prove Security registration.'})
        rows['detection'].append(r)
    for language in ['javascript','typescript']:
        r=copy.deepcopy(template); r['id']='det:task095-node-webcrypto-context-' + language
        r['body'].update(language=language, key='source.remediation.rule:TS_RSA_KEY_SIZE_LITERAL:webcrypto.subtle.generateKey',
                         values={'binding_ref':'det:rule-ts_rsa_key_size_literal','kind':'api_call_reference','library':'node:webcrypto',
                                 'api':'webcrypto.subtle.generateKey','operation':'generate_keypair','purpose':'signature'})
        # The same descriptor key cannot have simultaneous language variants;
        # absence of language accepts both parser-proved JS and TS occurrences.
        if language=='javascript':
            r['body']['language']=None
            r['evidence']=[{'source_ref':'src:history-node25.9.0-webcrypto','locator':'subtle.generateKey / RsaHashedKeyGenParams / RSA-PSS','scope':'Node-owned WebCrypto RSA signing-key generation; not a sign invocation or browser support claim.'}]
            rows['detection'].append(r)
    r=copy.deepcopy(template);r['id']='det:task095-node-webcrypto-rsa-pss'
    r['body'].update(language=None,key='source.node.webcrypto.algorithm:RSA-PSS',values={'api':'webcrypto.subtle.generateKey','source_api':'RSA'})
    r['evidence']=[{'source_ref':'src:history-node25.9.0-webcrypto','locator':'RSA-PSS / RsaHashedKeyGenParams.name','scope':'RSA signature-key generation only; RSA-OAEP and arbitrary algorithm labels do not select this mapping.'}]
    rows['detection'].append(r)
    dest=OUT / 'knowledge-draft-v8'; dest.mkdir(exist_ok=False)
    manifest=load(ROOT / 'knowledge/manifest.json')
    manifest['required_capabilities']=sorted(set(manifest['required_capabilities']+['remediation-transition.v1']))
    for entry in manifest['files']:
        path=entry['path']; data=(ROOT / 'knowledge' / path).read_bytes()
        for kind, records in rows.items():
            if path==f'curated/{kind}/reference-java-node.yml':
                data=(json.dumps(records,ensure_ascii=False,indent=2)+'\n').encode()
        target=dest / path; target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(data)
        entry['sha256']=sha(data)
    dump(dest / 'manifest.json',manifest)
    dump(OUT / 'draft-summary-v8.json',{'records':{k:len(v) for k,v in rows.items()},'fixtureContractSha256':sha((OUT/'fixture-contract-v3.json').read_bytes()),'status':'draft; independent admission pending'})
    print({k:len(v) for k,v in rows.items()})

def promote():
    approval=load(OUT / 'factual-admission-v8.json')
    assert approval['disposition']=='PASS'
    dest=OUT / 'knowledge-draft-v8'
    assert approval['manifestSha256']==sha((dest/'manifest.json').read_bytes())
    for kind in ['sources','capabilities','messages','migration','detection']:
        p=Path(f'curated/{kind}/reference-java-node.yml');(ROOT/'knowledge'/p).write_bytes((dest/p).read_bytes())
    (ROOT/'knowledge/manifest.json').write_bytes((dest/'manifest.json').read_bytes())

if __name__=='__main__': {'draft':draft,'promote':promote}[sys.argv[1]]()
