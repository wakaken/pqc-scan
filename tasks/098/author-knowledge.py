"""Build a non-adopted data draft from reviewed, executed owned TLS fixtures."""
from pathlib import Path
import hashlib,json,sys
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/098/evidence/20261207-openssl-01'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
def dump(p,v):p.parent.mkdir(parents=True,exist_ok=True);p.write_text(json.dumps(v,ensure_ascii=False,indent=2)+'\n')
def eq(k,v):return dict(operator='equal',field=k,value=v)
def record(id,body,evidence=()):return dict(id=id,verification='verified',reviewed_by='PENDING independent task098 admission',reviewed_at='2026-12-07',valid_from=None,valid_until=None,supersedes=[],evidence=list(evidence),body=body)
def ev(id,locator):return dict(source_ref=id,locator=locator,scope='Exact tested edition and documented API/build conditions; no deployed-environment or PQC certificate-authentication inference.')
def main(tag):
 dest=OUT/('knowledge-draft-'+tag);assert not dest.exists()
 rows={k:[] for k in ['sources','capabilities','messages','migration','detection']}
 sr=load(OUT/'source-review.json')['sources']
 for src in sr:
  assert sha(ROOT/src['path'])==src['sha256']
  rows['sources'].append(record('src:task098-'+src['id'],dict(kind='source',authority='primary',publisher='Ruby OpenSSL project' if 'ruby' in src['id'] else 'OpenSSL project',document=src['id'],edition=src['edition'],publication_status='released_source',uri=src['uri'],retrieved_at='2026-12-07',sha256=src['sha256'],license='Metadata and locators only; publisher source terms apply.')))
 native_refs=[ev('src:task098-'+s['id'], '; '.join(x['needle'] for x in s['locators'])) for s in sr if not 'ruby' in s['id']]
 ruby_refs=[ev('src:task098-'+s['id'], '; '.join(x['needle'] for x in s['locators'])) for s in sr if 'ruby' in s['id']]
 for case,lang in [('openssl-c','c'),('openssl-cxx','cpp'),('ruby-tls','ruby')]:
  ruby=lang=='ruby';refs=ruby_refs if ruby else native_refs
  receipt=OUT/('ruby-v2.json' if ruby else 'native-v4.json');assert load(receipt)['passed']
  extra=['old-wrapper-v1.json','missing-getter-v1.json','restricted-ruby-v1.json'] if ruby else ['native-controls-v1.json']
  assert all(load(OUT/f)['passed'] for f in extra)
  execution='src:task098-execution-'+case
  rows['sources'].append(record(execution,dict(kind='source',authority='implementation_evidence',publisher='pqc-scan task098 owned fixture runner',document='Remediation execution receipt v1',edition=str(receipt.relative_to(ROOT)),publication_status='local_test_evidence',uri='https://github.com/wakaken/pqc-scan#local-execution-receipt-sha256-'+sha(receipt),retrieved_at='2026-12-07',sha256=sha(receipt),license='Repository test evidence; no user deployment attestation.')))
  conditions=[eq('library.version','4.0.0' if ruby else '3.5.4'),eq('provider','default'),eq('backend.algorithm_available','true'),eq('tls.version','1.3')]
  if ruby: conditions.extend([eq('backend','openssl'),eq('backend.version','3.5.4'),eq('wrapper.groups_setter_available','true'),eq('wrapper.group_getter_available','true')])
  caps={'configure_groups':'cap:guidance-ruby400-configure-hybrid-tls-groups' if ruby else 'cap:guidance-openssl354-configure-hybrid-tls-groups','inspect_negotiated_group':'cap:guidance-ruby400-report-negotiated-group' if ruby else 'cap:guidance-openssl354-report-negotiated-group'}
  if lang!='cpp':
   for op,id in caps.items():rows['capabilities'].append(record(id,dict(kind='capability',subject='implementation:ruby-openssl-4.0.0-openssl-3.5.4' if ruby else 'library:openssl',operation=op,algorithm_ref='construction:tls-x25519mlkem768',when=([c for c in conditions if not c['field'].startswith('wrapper.')] + [eq('wrapper.groups_setter_available' if op=='configure_groups' else 'wrapper.group_getter_available','true')]) if ruby else conditions,support='supported',requirements=['authenticated_peer_and_hostname','enabled_EC_ECX_ML_KEM_build','dedicated_TLS13_negotiation']),refs))
  api='OpenSSL::SSL::SSLContext.groups' if ruby else 'SSL_CTX_set1_groups_list'
  sourcekey='rule:PQC_RUBY_CLASSICAL_GROUPS:'+api if ruby else 'source.c.api:'+api+':api_call_reference'
  facts={'binding':'known','kind':'api_call_reference','language':lang,'library':'ruby:openssl' if ruby else 'openssl','api':api,'operation':'configure_groups','purpose':'tls_key_agreement','algorithm_ref':'alg:x25519'}
  if ruby:facts['package']='openssl'
  if lang!='cpp':rows['detection'].append(record('det:task098-context-'+lang,dict(kind='detection',adapter='lookup.v1',channel='source_api',language='ruby' if ruby else None,key='source.remediation.'+sourcekey,target_ref=None,values={k:v for k,v in facts.items() if k not in ['binding','language','algorithm_ref']}|{'binding_ref':'det:rule-pqc_ruby_classical_groups' if ruby else 'det:c-api-ssl_ctx_set1_groups_list'},message_ref=None,rule=None),refs))
  rows['migration'].append(record('guidance:reference-'+case,dict(kind='recommendation',match_field='source.language',match_value=lang,when=[eq('occurrence.'+k,v) for k,v in facts.items()],order=260+['c','cpp','ruby'].index(lang),terminal=False,action_ref='action:reference-'+case+'-en'),refs))
  folder=ROOT/'tasks/098/fixtures'/('ruby' if ruby else 'native');extension='rb' if ruby else 'c'
  before=(folder/('before.'+extension)).read_text();after=(folder/('after.'+extension)).read_text()
  for locale in ['en','ja']:
   ja=locale=='ja'
   title=('Ruby OpenSSLでTLSのhybrid groupを設定する' if ruby else ('C++' if lang=='cpp' else 'C')+'のOpenSSLでTLSのhybrid groupを設定する') if ja else 'Configure a hybrid TLS group with '+('Ruby OpenSSL' if ruby else ('C++' if lang=='cpp' else 'C')+' OpenSSL')
   prerequisites=('元のOpenSSLインターフェースを維持し、必要なら対応版へ更新してください。' + ('実行環境はRuby 3.4.7、openssl gem 4.0.0、linked OpenSSL 3.5.4です。backendだけでgroups=とgroupの有無を判断せず、両メソッドを確認します。' if ruby else '実行環境はGCC/G++ 14.2.0、headersとlinked OpenSSL 3.5.4、default providerです。EC・ECX・ML-KEMを有効にしたbuildを確認し、setterの戻り値を検査します。')) if ja else 'Keep the original OpenSSL interface and upgrade its components when necessary. '+('Execution used Ruby 3.4.7, openssl gem 4.0.0 and linked OpenSSL 3.5.4. Check groups= and group separately; backend support does not establish wrapper methods.' if ruby else 'Execution used GCC/G++ 14.2.0, headers and linked OpenSSL 3.5.4, default provider. Check EC, ECX and ML-KEM build availability and setter return values.')
   caution='引数は認証済み経路で入手したCAファイル、接続port、期待するDNS hostnameです。4番目の引数は試験用group overrideです。専用相手は別途証明書・鍵を用意し、そのCAだけを信頼します。証明書とhostname検証を維持してください。この例はTLS 1.3のhybrid鍵共有であり、PQC証明書認証ではありません。固定版は検証記録です。ダウングレードせず、配備する対応版で再検証してください。' if ja else 'Arguments are an authenticated CA file, connection port and expected DNS hostname; the fourth argument is a test-only group override. Provision a dedicated peer certificate/key separately and trust its CA. Preserve certificate and hostname validation. This is TLS 1.3 hybrid key establishment, not PQC certificate authentication. Pins record testing; do not downgrade and revalidate the supported deployment release.'
   validation='信頼する専用相手とのTLS 1.3接続を実行し、合意groupがX25519MLKEM768であることを確認します。X25519のBeforeも別途実行します。無効名・未対応draft名、非共通group、信頼先・hostname不一致と未対応wrapper/backend/providerを区別して拒否し、設定受付・コンパイル・skipを接続成功に数えないでください。' if ja else 'Run authenticated TLS 1.3 with a dedicated peer and confirm X25519MLKEM768 negotiation; run the X25519 Before separately. Distinguish invalid and unsupported draft names, non-overlap, untrusted peer, hostname mismatch and unavailable wrapper/backend/provider. Configuration acceptance, compilation or skipping is not connection success.'
   fields={'output_id':'reference.'+case,'title':title,'priority':'advisory','rationale':title,'remediation.kind':'code','example.language':lang,'example.before':before,'example.after':after,'remediation.prerequisites':prerequisites,'remediation.cautions':caution,'remediation.validation':validation,'remediation.migration.role':'primary','remediation.migration.stage':'after_upgrade','remediation.migration.version_field':'project.library.ruby:openssl' if ruby else 'project.library.openssl','remediation.migration.minimum_version':'4.0.0' if ruby else '3.5.4','remediation.migration.tested_version':'4.0.0' if ruby else '3.5.4'}
   fields.update({'remediation.capability.'+k:v for k,v in caps.items()})
   values=['advice.reference.'+case]+[fields[k] for k in ['remediation.kind','example.language','example.before','example.after']]
   for prefix in ['remediation.capability.','remediation.migration.']:
    for k in sorted(k for k in fields if k.startswith(prefix)):values.extend([k,fields[k]])
   bound=ev(execution,str(receipt.relative_to(ROOT)));bound['scope']='remediation.execution.v1:'+hashlib.sha256(json.dumps(values,ensure_ascii=False,separators=(',',':')).encode()).hexdigest()
   rows['messages'].append(record('action:reference-'+case+'-'+locale,dict(kind='message',action_id='advice.reference.'+case,language=locale,fields=fields,steps=[prerequisites,caution,validation],references=[next(s['uri'] for s in sr if ('ruby' in s['id']) == ruby)]),refs+[bound]))
 manifest=load(ROOT/'knowledge/manifest.json')
 for e in manifest['files']:
  p=dest/e['path'];p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes((ROOT/'knowledge'/e['path']).read_bytes())
 for kind,v in rows.items():
  name=f'curated/{kind}/reference-openssl-ruby.yml';dump(dest/name,v);manifest['files'].append(dict(path=name,role='curated',sha256=sha(dest/name)))
 manifest['required_capabilities'].append('native-tls-reference-context.v1');manifest['required_capabilities'].sort();manifest['files'].sort(key=lambda e:e['path']);dump(dest/'manifest.json',manifest)
 print(dest)
if __name__=='__main__':main(sys.argv[1])
