"""Create a non-adopted draft from fixed executed signature fixtures."""
from pathlib import Path
import hashlib, json, sys
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/097/evidence/20261207-signatures-01';FIX=ROOT/'tasks/097/fixtures'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
def dump(p,v):p.parent.mkdir(parents=True,exist_ok=True);p.write_text(json.dumps(v,indent=2,ensure_ascii=False)+'\n')
def record(id,body,evidence=()):return dict(id=id,verification='verified',reviewed_by='PENDING independent task097 admission',reviewed_at='2026-12-07',valid_from=None,valid_until=None,supersedes=[],evidence=list(evidence),body=body)
def equal(k,v):return dict(operator='equal',field=k,value=v)
def ev(id,locator):return dict(source_ref=id,locator=locator,scope='Exact operation/API and reviewed edition; no installed-user-environment or protocol interoperability inference.')
def draft(tag):
 dest=OUT/('knowledge-draft-'+tag);assert not dest.exists()
 rows={k:[] for k in ['sources','capabilities','messages','migration','detection']}
 known={r['id'] for e in load(ROOT/'knowledge/manifest.json')['files'] if e.get('role')=='curated' for r in load(ROOT/'knowledge'/e['path'])}
 helpers={}
 for name in ['independent-api-review','independent-rsa-api-review']:
  for v in load(OUT/(name+'.json'))['sources']:
   assert sha(ROOT/v['path'])==v['sha256']
   if v['id'] not in known:
    id='src:task097-'+v['id'];helpers[v['id']]=id
    rows['sources'].append(record(id,dict(kind='source',authority='primary',publisher='Python Cryptographic Authority' if 'pyca' in id else 'Microsoft .NET project',document=v['id'],edition=v.get('edition') or ('48.0.0' if 'pyca' in id else 'v10.0.0'),publication_status='released_source',uri=v['uri'],retrieved_at='2026-12-07',sha256=v['sha256'],license='Metadata and locators only; publisher source terms apply.')))
 for case,lang in [('pyca-mldsa','python'),('dotnet-mldsa','csharp')]:
  py=lang=='python';src='src:pyca48-mldsa-docs' if py else 'src:dotnet10-mldsa'
  before_src=helpers['pyca480-rsa-docs' if py else 'dotnet100-rsa']
  refs=[ev(src,'MLDSA65PrivateKey.generate / sign; MLDSA65PublicKey.verify / public_bytes_raw / from_public_bytes' if py else 'MLDsa.IsSupported / GenerateKey / SignData / VerifyData / ExportSubjectPublicKeyInfo / ImportSubjectPublicKeyInfo; Experimental SYSLIB5006 on SPKI APIs'),ev(before_src,'RSA generate_private_key / sign / PSS' if py else 'RSA.Create / SignData / VerifyData / ExportSubjectPublicKeyInfo / ImportSubjectPublicKeyInfo')]
  if not py:refs.append(ev(helpers['dotnet100-experimentals'],'PostQuantumCryptographyDiagId = SYSLIB5006'))
  receipt=OUT/('python-positive-v3.json' if py else 'dotnet-positive-v3.json');assert load(receipt)['passed']
  negative=OUT/('python-unsupported-v3.json' if py else 'dotnet-unsupported-v2.json');assert load(negative)['passed']
  execution='src:task097-execution-'+case
  rows['sources'].append(record(execution,dict(kind='source',authority='implementation_evidence',publisher='pqc-scan task097 fixed owned fixture runner',document='Remediation execution receipt v1',edition=str(receipt.relative_to(ROOT)),publication_status='local_test_evidence',uri='https://github.com/wakaken/pqc-scan#local-execution-receipt-sha256-'+sha(receipt),retrieved_at='2026-12-07',sha256=sha(receipt),license='Repository test evidence; no user-deployment support claim.')))
  prefix='cap:pyca48-openssl-ml-dsa-65-' if py else 'cap:dotnet10-ml-dsa-65-'
  caps={op:prefix+op for op in ['generate-keypair','sign','verify']};caps['generate_keypair']=caps.pop('generate-keypair')
  conditions=[equal('library.version','48.0.0' if py else '10.0.0'),equal('backend','openssl'),equal('backend.version','4.0.0' if py else '3.5.4')]
  conditions.append(equal('backend.algorithm_available' if py else 'runtime.parameter_supported','true'))
  if not py:conditions.extend([equal('os','linux'),equal('implementation','dotnet_builtin'),equal('experimental.spki_acknowledged','true')])
  for op in ['export_public_key','import_public_key']:
   cap=('cap:guidance-pyca480-raw-public-' if py else 'cap:guidance-dotnet100-spki-public-')+('export' if op.startswith('export') else 'import')
   caps[op]=cap
   rows['capabilities'].append(record(cap,dict(kind='capability',subject='library:pyca-cryptography' if py else 'runtime:dotnet',operation=op,algorithm_ref='alg:ml-dsa-65',when=conditions,support='supported',requirements=['matching_parameter_set','authenticated_public_key_provisioning','valid_operation_inputs']+([] if py else ['experimental_SYSLIB5006_acknowledged'])),refs[:1]))
  api='rsa.generate_private_key' if py else 'System.Security.Cryptography.RSA.SignData';binding='det:rule-ts_py_rsa_usage' if py else 'det:csharp-1'
  sourcekey='rule:TS_PY_RSA_USAGE:'+api if py else 'source.csharp.class:System.Security.Cryptography.RSA:api_call_reference:'+api
  rows['detection'].append(record('det:task097-context-'+lang,dict(kind='detection',adapter='lookup.v1',channel='source_api',language=lang,key='source.remediation.'+sourcekey,target_ref=None,values=dict(binding_ref=binding,kind='api_call_reference',library='cryptography' if py else 'dotnet',api=api,operation='generate_keypair' if py else 'sign',purpose='signature'),message_ref=None,rule=None),[ev(before_src,'Direct RSA key binding plus signature use; generation alone does not establish purpose')]))
  facts={'binding':'known','kind':'api_call_reference','language':lang,'library':'cryptography' if py else 'dotnet','api':api,'operation':'generate_keypair' if py else 'sign','purpose':'signature','algorithm_ref':'alg:rsa'}
  rows['migration'].append(record('guidance:reference-'+case,dict(kind='recommendation',match_field='source.language',match_value=lang,when=[equal('occurrence.'+k,v) for k,v in facts.items()],order=240 if py else 250,terminal=False,action_ref='action:reference-'+case+'-en'),refs))
  before=(FIX/('python/before.py' if py else 'dotnet/before/Program.cs')).read_text();after=(FIX/('python/after.py' if py else 'dotnet/after/Program.cs')).read_text()
  for locale in ['en','ja']:
   ja=locale=='ja'
   title=('cryptographyでRSA署名からML-DSAへ移行する' if py else '.NET標準APIでRSA署名からML-DSAへ移行する') if ja else ('Migrate RSA signatures to ML-DSA with cryptography' if py else 'Migrate RSA signatures to ML-DSA with built-in .NET APIs')
   if py:
    prerequisites='cryptographyの実装系列を維持し、必要ならML-DSA対応版とbackendへ更新してください。この例はPython 3.12.12、cryptography 48.0.0 wheel、wheel内OpenSSL 4.0.0で実行しました。システムのlibssl版から対応を推定せず、実際に読み込むbackendを確認してください。' if ja else 'Keep cryptography and update that implementation and backend when needed. This example ran on Python 3.12.12 with the cryptography 48.0.0 wheel and its bundled OpenSSL 4.0.0. Inspect the loaded backend; the system libssl version does not establish wheel support.'
    caution='RSA鍵は再利用せず、新しいML-DSA-65鍵を生成します。例の公開鍵転送は同一プロセス内です。配備時は1952-byte raw公開鍵と方式の識別情報を認証済み経路で検証側へ渡してください。未対応backendのUnsupportedAlgorithm、provider設定エラー、公開鍵形式のValueError、署名不一致のInvalidSignatureは区別し、成功として継続しないでください。' if ja else 'Generate new ML-DSA-65 keys; RSA keys cannot be reused. The example transfers a public key within one process. In deployment, provision the 1952-byte raw public key and algorithm identity through an authenticated channel. Distinguish UnsupportedAlgorithm on an unsupported backend, provider configuration failures, ValueError for invalid public encoding and InvalidSignature for mismatch; none permits continuing as success.'
   else:
    prerequisites='.NET標準APIの系列を維持し、必要なら.NET 10と対応platform/backendへ更新してください。この例はSDK 10.0.100、runtime 10.0.0、Alpine 3.22.2 linux/arm64、OpenSSL libcrypto3 3.5.4-r0で実行しました。MLDsa.IsSupportedがtrueでも、実際の鍵生成・署名・検証が必要です。' if ja else 'Keep the built-in .NET API family and update to .NET 10 and a compatible platform/backend when needed. Execution used SDK 10.0.100, runtime 10.0.0, Alpine 3.22.2 linux/arm64 and OpenSSL libcrypto3 3.5.4-r0. MLDsa.IsSupported=true still requires actual key generation, signing and verification.'
    caution='RSA鍵は再利用せず、新しいML-DSA-65鍵を生成します。公開鍵は認証済み経路で配布してください。例のSPKI転送は同一プロセス内です。.NET 10.0.0のSPKI import/exportは実験的API（SYSLIB5006）です。該当行だけで診断を明示的に受け入れており、安定した形式・protocol互換性を保証しません。未対応platform/backendのPlatformNotSupportedExceptionと不正なencodingのCryptographicExceptionを区別し、IsSupported=falseやskipを成功に数えないでください。' if ja else 'Generate new ML-DSA-65 keys; RSA keys cannot be reused. Provision public keys through an authenticated channel; the SPKI transfer here is within one process. The .NET 10.0.0 SPKI import/export APIs are experimental (SYSLIB5006). Only their lines acknowledge that diagnostic; no stable encoding or protocol interoperability is promised. Distinguish PlatformNotSupportedException on unsupported platforms/backends from CryptographicException for invalid encoding. IsSupported=false or a skipped operation is not success.'
   caution+=(' この例は非JWTの署名用です。JWT・TLS・証明書への対応は別途確認してください。検証版へのダウングレードは行わず、配備する対応版で再検証してください。' if ja else ' This is a non-JWT signature reference. Check JWT, TLS and certificate support separately. Do not downgrade to the test edition; revalidate the supported release being deployed.')
   validation='鍵生成・署名の後、公開鍵だけを持つ検証器で正しい署名を確認してください。本文改ざん、署名改ざん・切り詰め、別鍵、不正な公開鍵形式と未対応環境は拒否されることを個別に確認します。' if ja else 'Generate and sign, then verify with a public-only verifier. Separately reject a changed message, modified or truncated signature, wrong key, invalid public encoding and unsupported environment.'
   fields={'output_id':'reference.'+case,'title':title,'priority':'advisory','rationale':title,'remediation.kind':'code','example.language':lang,'example.before':before,'example.after':after,'remediation.prerequisites':prerequisites,'remediation.cautions':caution,'remediation.validation':validation,'remediation.migration.role':'primary','remediation.migration.stage':'after_upgrade','remediation.migration.version_field':'project.library.cryptography' if py else 'project.runtime.dotnet','remediation.migration.minimum_version':'48.0.0' if py else '10.0.0','remediation.migration.tested_version':'48.0.0' if py else '10.0.0'}
   fields.update({'remediation.capability.'+k:v for k,v in caps.items()})
   values=['advice.reference.'+case]+[fields[k] for k in ['remediation.kind','example.language','example.before','example.after']]
   for prefix in ['remediation.capability.','remediation.migration.']:
    for k in sorted(k for k in fields if k.startswith(prefix)):values.extend([k,fields[k]])
   bound=ev(execution,str(receipt.relative_to(ROOT)));bound['scope']='remediation.execution.v1:'+hashlib.sha256(json.dumps(values,ensure_ascii=False,separators=(',',':')).encode()).hexdigest()
   rows['messages'].append(record('action:reference-'+case+'-'+locale,dict(kind='message',action_id='advice.reference.'+case,language=locale,fields=fields,steps=[prerequisites,caution,validation],references=['https://cryptography.io/en/48.0.0/hazmat/primitives/asymmetric/mldsa/' if py else 'https://learn.microsoft.com/en-us/dotnet/api/system.security.cryptography.mldsa?view=net-10.0']),refs+[bound]))
 manifest=load(ROOT/'knowledge/manifest.json')
 for e in manifest['files']:
  p=dest/e['path'];p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes((ROOT/'knowledge'/e['path']).read_bytes())
 for kind,v in rows.items():
  p=f'curated/{kind}/reference-python-dotnet.yml';dump(dest/p,v);manifest['files'].append(dict(path=p,role='curated',sha256=sha(dest/p)))
 manifest['required_capabilities'].append('signature-reference-context.v1');manifest['required_capabilities'].sort();manifest['files'].sort(key=lambda e:e['path']);dump(dest/'manifest.json',manifest)
 print(dest)
if __name__=='__main__':draft(sys.argv[1])
