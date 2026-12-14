"""Author draft data; promote explicitly only after independent execution review."""
from pathlib import Path
import hashlib,json,sys
ROOT=Path(__file__).resolve().parents[2]; OUT=ROOT/'tasks/095/evidence/20261206-examples-01'; FIX=Path(__file__).parent/'fixtures'
sha=lambda raw:hashlib.sha256(raw).hexdigest()
load=lambda p:json.loads(p.read_text())
dump=lambda p,d:p.write_text(json.dumps(d,ensure_ascii=False,indent=2)+'\n')
meta={'verification':'verified','reviewed_by':'/root/review_095','reviewed_at':'2026-12-06','valid_from':None,'valid_until':None,'supersedes':[]}
def rec(id,body,evidence=[]):return dict(id=id,**meta,evidence=evidence,body=body)
def ev(src,loc,scope='Operation-specific English primary API and fixed-environment execution; no protocol or installed-user-environment inference.'):
 return {'source_ref':src,'locator':loc,'scope':scope}
def equal(k,v):return dict(operator='equal',field=k,value=v)
rows={k:[] for k in ['sources','capabilities','messages','migration','detection']}
extra=load(OUT/'source-additions.json')
for key,item in extra.items():
 rows['sources'].append(rec('src:'+key.removeprefix('new:'),dict(kind='source',authority='primary',publisher='Bouncy Castle' if '-bc185-' in key else 'Oracle / OpenJDK',document=key.removeprefix('new:'),edition=item['edition'],publication_status='documentation',uri=item['uri'],retrieved_at='2026-12-06',sha256=item['sha256'],license='Metadata/locators only; retained primary bytes remain subject to publisher terms.')))
api=load(ROOT/'tasks/091/evidence/20261206-api-freeze-01/api-matrix.json')
source_index=load(ROOT/'tasks/091/evidence/20261206-api-freeze-01/source-index.json')
for key in ['new:jdk24-standard-names','new:jdk24-provider']:
 item=source_index[key]
 rows['sources'].append(rec('src:task095-'+key.removeprefix('new:'),dict(kind='source',authority='primary',publisher='Oracle / OpenJDK',document=key.removeprefix('new:'),edition='Java SE 24 & JDK 24',publication_status='documentation',uri=item['uri'],retrieved_at='2026-12-06',sha256=item['sha256'],license='Metadata/locators only; publisher terms apply.')))
for i,family in enumerate(api['families'][:4]):
 java=i<2; web=i==3
 base='java-jca' if i==0 else 'java-bc' if i==1 else 'node-webcrypto' if web else 'node-crypto'
 existing=family['existing_capabilities']; subject=existing[0]['subject']
 conditions=existing[0]['when'].copy()
 exact='24.0.2' if i==0 else '1.85.0' if i==1 else '25.9.0'
 conditions+=[equal('library.version',exact)]
 if java:
  conditions+=[equal('implementation.runtime.distribution','Eclipse Temurin'),equal('implementation.runtime.version','24.0.2'),equal('implementation.runtime.build','24.0.2+12'),equal('provider','SUN' if i==0 else 'BC')]
 else:conditions+=[equal('backend.version','3.5.5'),equal('implementation.runtime.name','Node.js')]
 refs={cap['operation']:cap['id'] for cap in existing}
 primary='src:history-jep497' if i==0 else 'src:library-history-bcjava185-mldsa' if i==1 else 'src:history-node25.9.0-webcrypto' if web else 'src:node-25.9.0-crypto'
 transfer_sources=([ev('src:task095-jdk24-key','getEncoded / SubjectPublicKeyInfo'),ev('src:task095-jdk24-keyfactory','getInstance(String,String); generatePublic'),ev('src:task095-jdk24-x509encodedkeyspec','SubjectPublicKeyInfo')] if i==0 else [ev('src:task095-bc185-mldsa-public-key','getEncoded / SubjectPublicKeyInfo'),ev('src:task095-bc185-mldsa-keyfactory','MLDSA65 OID'),ev('src:task095-bc185-base-pqc-keyfactory','engineGeneratePublic / X509EncodedKeySpec')] if i==1 else [ev(primary,'subtle.exportKey(spki); subtle.importKey(spki)' if web else 'keyObject.export(spki,der); crypto.createPublicKey')])
 for op in ['sign','verify','export_public_key','import_public_key']:
  if op in refs: continue
  id=(f'cap:guidance-node-webcrypto259-ml-dsa-65-{op}' if web else f'cap:guidance-node259-ml-dsa-65-{op}') if op in ['sign','verify'] else f'cap:guidance-{base}-spki-'+('export' if op=='export_public_key' else 'import')
  refs[op]=id
  rows['capabilities'].append(rec(id,dict(kind='capability',subject=subject,operation=op,algorithm_ref='alg:ml-dsa-65',when=conditions,support='supported',requirements=['matching_parameter_set','authenticated_public_key_provisioning']+(['experimental_node_api'] if web else [])),[ev(primary,'ML-DSA-65 '+op)]+(transfer_sources if 'public_key' in op else [])))
 for case in family['required_subcases']:
  ts=case.endswith('-ts');lang='java' if java else 'typescript' if ts else 'javascript'
  before=('Before'+('Jca' if i==0 else 'Bc')+'.java') if java else ('webcrypto' if web else 'crypto')+'-before.'+('ts' if ts else 'cjs')
  after=before.replace('Before','After').replace('-before.','-after.')
  receipt=OUT/(case+'-v6.json')
  # Admission source hashes bind the actual immutable command/exit/raw-assertion receipt.
  if not receipt.exists(): raise ValueError('No v4 execution receipt: '+case)
  result=load(receipt)
  if not result['passed']:raise ValueError('Execution failed: '+case)
  source='src:task095-execution-'+case
  source_api_evidence=ev('src:task095-jdk24-signature' if java else 'src:node-25.9.0-crypto','Signature.getInstance / SHA256withRSA' if java else 'crypto.createSign / Sign.update / Sign.sign; RSA-SHA256')
  rows['sources'].append(rec(source,dict(kind='source',authority='implementation_evidence',publisher='pqc-scan task095 reviewed owned fixtures',document='Remediation execution receipt v1',edition='Local unpublished tasks/095/evidence/20261206-examples-01/'+receipt.name,publication_status='local_unpublished_execution_receipt',uri='https://github.com/wakaken/pqc-scan#local-execution-receipt-sha256-'+sha(receipt.read_bytes()),retrieved_at='2026-12-06',sha256=sha(receipt.read_bytes()),license='Repository-owned test fixture and execution metadata; no private keys retained.')))
  for locale in ['en','ja']:
   ja=locale=='ja'
   title=(f'{base} ML-DSA-65署名・検証の参照例' if ja else f'{base} ML-DSA-65 signing and verification reference')+(' (TypeScript)' if ts else '')
   prereq=(f'Temurin 24.0.2+12、{("SUNプロバイダー" if i==0 else "bcprov-jdk18on 1.85 / BCプロバイダー")}を確認してください。' if java else 'Node.js 25.9.0 / OpenSSL 3.5.5のPQC対応ビルドを確認してください。'+('TypeScript 5.9.3 / @types/node 25.0.0でstrictコンパイルしてください。' if ts else '')) if ja else (f'Confirm Temurin 24.0.2+12 and {("the SUN provider" if i==0 else "bcprov-jdk18on 1.85 with the BC provider")}.' if java else 'Confirm Node.js 25.9.0 / OpenSSL 3.5.5 with PQC enabled.'+(' Compile strictly with TypeScript 5.9.3 / @types/node 25.0.0.' if ts else ''))
   if lang=='javascript': prereq+=(' JavaScript例はCommonJS形式の.cjsファイルとして保存してください。' if ja else ' Save the JavaScript example as a CommonJS .cjs file.')
   caution=('新しいML-DSA鍵を作り、公開SPKIを認証済み経路で検証側へ渡してください。RSA秘密鍵は再利用できません。鍵の保管・ローテーションと相手側の形式対応を別途確認してください。JWT・証明書・ブラウザー対応は示しません。' if ja else 'Generate new ML-DSA keys and provision public SPKI over an authenticated channel. RSA private keys cannot be reused. Review key storage, rotation and peer encoding separately. This does not establish JWT, certificate or browser support.')
   if web:caution+=(' NodeのML-DSA WebCrypto APIは実験的です。型定義にない鍵ペアは掲載のguardで確認します。' if ja else ' Node ML-DSA WebCrypto is experimental. The displayed guard checks the key-pair result missing from the pinned typings.')
   validation=('署名と公開鍵だけの検証を実行し、メッセージ・署名の改ざんと異なる公開鍵を拒否することを確認してください。版・provider・API条件が違う場合は導入前に検証してください。' if ja else 'Execute signing and public-only verification; reject altered messages/signatures and different public keys. Validate changed version/provider/API conditions before deployment.')
   fields={'output_id':'reference.'+case,'title':title,'priority':'advisory','rationale':('認識したRSA署名APIへの参照に対する移行候補です。実際の配備環境と相互運用性の確認が必要です。' if ja else 'A migration candidate for the recognized RSA signature API reference. Confirm the deployed environment and interoperability.'),'remediation.kind':'code','remediation.prerequisites':prereq,'remediation.cautions':caution,'remediation.validation':validation,'example.language':lang,'example.before':(FIX/before).read_text(),'example.after':(FIX/after).read_text()}
   fields.update({'remediation.capability.'+op:id for op,id in refs.items()})
   action='advice.reference.'+case
   values=[action]+[fields[k] for k in ['remediation.kind','example.language','example.before','example.after']]
   for k in sorted(k for k in fields if k.startswith('remediation.capability.')):values.extend([k,fields[k]])
   digest=sha(json.dumps(values,ensure_ascii=False,separators=(',',':')).encode())
   rows['messages'].append(rec('action:reference-'+case+'-'+locale,dict(kind='message',action_id=action,language=locale,fields=fields,steps=[prereq,caution,validation],references=[family['environment_reference']] if False else [source_index[family['sources'][0]]['uri']]),[source_api_evidence,ev(primary,'Exact documented target APIs and complete owned fixture'),ev(source,receipt.name,'remediation.execution.v1:'+digest)]+transfer_sources))
  source_facts=dict(binding='known',kind='api_call_reference',language=lang,library='java.security' if java else 'node:crypto',api='java.security.Signature.getInstance' if java else 'crypto.Sign.sign',operation='sign' if not java else 'prepare_signature',purpose='signature',algorithm_ref='alg:rsa')
  when=[equal('occurrence.'+k,v) for k,v in source_facts.items()]
  rows['migration'].append(rec('guidance:reference-'+case,dict(kind='recommendation',match_field='source.language',match_value=lang,when=when,order=160+i*10+(1 if ts else 0),terminal=False,action_ref='action:reference-'+case+'-en'),[source_api_evidence,ev(primary,'Purpose-specific RSA signature migration, not JWT or encryption')]))
# Java-only exact FQ factory context. No detector identities/patterns are changed.
rows['detection'] += [rec('det:task095-java-signature-context',dict(kind='detection',channel='source_api',adapter='lookup.v1',language='java',key='source.remediation.rule:TS_JAVA_RSA_API:java.security.Signature.getInstance',target_ref=None,values={'binding_ref':'det:rule-ts_java_rsa_api','kind':'api_call_reference','library':'java.security','api':'java.security.Signature.getInstance','operation':'prepare_signature','purpose':'signature'},rule=None,message_ref=None),[ev('src:task095-jdk24-signature','getInstance(String); fully qualified class identity')]),rec('det:task095-java-rsa-selector',dict(kind='detection',channel='source_api',adapter='lookup.v1',language='java',key='source.java.signature:SHA256withRSA',target_ref=None,values={'source_api':'RSA'},rule=None,message_ref=None),[ev('src:task095-jdk24-standard-names','SHA256withRSA signature algorithm')])]
dest=OUT/'knowledge-draft-v3';dest.mkdir(exist_ok=True)
for kind,records in rows.items():dump(dest/(kind+'.json'),records)
print({k:len(v) for k,v in rows.items()})
if sys.argv[1:]==['promote']:
 for kind,records in rows.items():
  folder={'sources':'sources','capabilities':'capabilities','messages':'messages','migration':'migration','detection':'detection'}[kind]
  dump(ROOT/'knowledge/curated'/folder/'reference-java-node.yml',records)
