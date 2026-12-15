"""Build a non-adopted KB draft from task096's fixed TLS fixtures and receipts."""
from pathlib import Path
import copy,hashlib,json,sys
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/096/evidence/20261207-tls-01';FIX=ROOT/'tasks/096/fixtures'
sha=lambda data:hashlib.sha256(data).hexdigest()
load=lambda p:json.loads(p.read_text())
def dump(p,v):p.parent.mkdir(parents=True,exist_ok=True);p.write_text(json.dumps(v,ensure_ascii=False,indent=2)+'\n')
def record(id,body,evidence=None):return dict(id=id,verification='verified',reviewed_by='PENDING independent task096 admission',reviewed_at='2026-12-07',valid_from=None,valid_until=None,supersedes=[],evidence=evidence or [],body=body)
def equal(field,value):return dict(operator='equal',field=field,value=value)
def ev(src,locator):return dict(source_ref=src,locator=locator,scope='Exact TLS configuration API and conditions; no deployed peer negotiation or PQC certificate-authentication claim.')
def draft(tag):
 dest=OUT/('knowledge-draft-'+tag);assert not dest.exists()
 rows={k:[] for k in ['sources','capabilities','messages','migration','detection']}
 index=load(ROOT/'tasks/091/evidence/20261206-api-freeze-01/source-index.json')
 for old,new in [('new:go124-release','src:task096-go124-release'),('new:go124-tls-api','src:task096-go124-tls-api'),('new:rustls027-common-state','src:task096-rustls027-common-state')]:
  v=index[old];assert sha((ROOT/v['path']).read_bytes())==v['sha256']
  rows['sources'].append(record(new,dict(kind='source',authority='primary',publisher='Go project' if 'go124' in old else 'rustls project',document=new.split(':')[1],edition=v['edition'],publication_status='documentation',uri=v['uri'],retrieved_at='2026-12-06',sha256=v['sha256'],license='Metadata and locators only; publisher terms apply to retained primary bytes.')))
 helpers={}
 for filename in ['independent-helper-source-review.json','independent-helper-source-review-addendum.json','independent-pki-source-review-v2.json']:
  receipt=load(OUT/filename)
  for v in receipt.get('sources',[receipt]):
   if 'error' in v:continue
   id='src:task096-'+v['id'];helpers[id]=v
 for filename in ['independent-go-defaults-review.json','independent-go-fips-review.json']:
  receipt=load(OUT/filename)
  for v in receipt.get('sources',[receipt]):
   if 'error' not in v:helpers['src:task096-'+v['id']]=v
 for id,v in helpers.items():
  assert sha((ROOT/v['path']).read_bytes())==v['sha256']
  rows['sources'].append(record(id,dict(kind='source',authority='primary',publisher='Official Go / rustls / rcgen / rustls-pki-types project',document=v['id'],edition=v['uri'].split('/src/')[0],publication_status='released_source',uri=v['uri'],retrieved_at='2026-12-07',sha256=v['sha256'],license='Metadata/locators only; publisher source license applies.')))
 for case,lang,library,api,receipt in [('go-tls','go','crypto/tls','tls.Config.CurvePreferences','go-v9'),('rustls-tls','rust','rustls','rustls.aws_lc_rs.kx_groups','rust-default-v6')]:
  go=lang=='go';source='src:task096-go124-tls-api' if go else 'src:library-history-rustls27-provider';refs=[ev(source,'CurvePreferences / RootCAs / ServerName / VersionTLS13' if go else 'kx_group / default_provider / CryptoProvider')]
  if go:refs.append(ev('src:task096-go124-release','crypto/tls / X25519MLKEM768'))
  else:refs.extend([ev('src:library-history-rustls27-cargo','aws_lc_rs / prefer-post-quantum / std / tls12'),ev('src:task096-rustls027-common-state','negotiated_key_exchange_group / protocol_version')])
  refs.extend(ev(id,'; '.join(x['needle'] for x in v['locators'])) for id,v in helpers.items() if ('go124' in id)==go)
  rec=OUT/(receipt+'.json');assert load(rec)['passed']
  execution='src:task096-execution-'+case
  rows['sources'].append(record(execution,dict(kind='source',authority='implementation_evidence',publisher='pqc-scan task096 owned fixture runner',document='Remediation execution receipt v1',edition=str(rec.relative_to(ROOT)),publication_status='local_test_evidence',uri='https://github.com/wakaken/pqc-scan#local-execution-receipt-sha256-'+sha(rec.read_bytes()),retrieved_at='2026-12-07',sha256=sha(rec.read_bytes()),license='Repository test evidence; no user-deployment support claim.')))
  conditions=[equal('library.version','1.24.0' if go else '0.23.27'),equal('tls.version','1.3')]
  if go:conditions.extend([equal('implementation','go_standard_library'),equal('runtime.godebug.tlsmlkem','enabled'),equal('tls.fips_only','disabled')])
  else:conditions.extend([equal('provider','aws-lc-rs'),equal('provider.version','1.13.0'),equal('backend.version','0.28.2'),equal('feature.aws_lc_rs','enabled'),equal('feature.std','enabled'),equal('feature.tls12','enabled'),equal('feature.fips','disabled')])
  cap='cap:guidance-go124-explicit-hybrid-group-configuration' if go else 'cap:guidance-rustls027-explicit-hybrid-group-configuration'
  rows['capabilities'].append(record(cap,dict(kind='capability',subject='protocol:go-crypto-tls' if go else 'library:rustls',operation='configure_groups',algorithm_ref='construction:tls-x25519mlkem768',when=conditions,support='supported',requirements=['authenticated_certificate_and_hostname','peer_interoperability','actual_negotiation_required','explicit_classical_fallback_is_not_hybrid']),refs))
  caps={'configure_groups':cap}
  if not go:
   inspect='cap:guidance-rustls027-inspect-negotiated-group'
   rows['capabilities'].append(record(inspect,dict(kind='capability',subject='library:rustls',operation='inspect_negotiated_group',algorithm_ref='construction:tls-x25519mlkem768',when=conditions,support='supported',requirements=['completed_authenticated_tls13_handshake']),[ev('src:task096-rustls027-common-state','CommonState::negotiated_key_exchange_group')]))
   caps['inspect_negotiated_group']=inspect
  rows['detection'].append(record('det:task096-context-'+lang,dict(kind='detection',adapter='lookup.v1',channel='source_api',language=lang,key='source.remediation.rule:TS_TLS_RSA_CIPHER_LITERAL:'+api,values=dict(binding_ref='det:rule-ts_tls_rsa_cipher_literal',kind='api_call_reference',library=library,api=api,operation='configure_groups',purpose='tls_key_agreement'),target_ref=None,message_ref=None,rule=None),refs))
  facts={'binding':'known','kind':'api_call_reference','language':lang,'library':library,'api':api,'operation':'configure_groups','purpose':'tls_key_agreement','algorithm_ref':'alg:x25519'}
  rows['migration'].append(record('guidance:reference-'+case,dict(kind='recommendation',match_field='source.language',match_value=lang,when=[equal('occurrence.'+k,v) for k,v in facts.items()],order=220 if go else 230,terminal=False,action_ref='action:reference-'+case+'-en'),refs))
  before=(FIX/('go/before/client.go' if go else 'rustls/src/before.rs')).read_text();after=(FIX/('go/after/client.go' if go else 'rustls/src/after.rs')).read_text()
  for locale in ['en','ja']:
   ja=locale=='ja'
   if go:
    title='Go標準TLSの古典group制限を見直す' if ja else 'Review the classical group override in Go standard TLS'
    prerequisites='crypto/tlsを維持し、必要ならGo 1.24以降の対応版へ更新してください。実行例はGo 1.24.0で検証しました。配備版・ビルドの対応は別途確認し、検証版への固定やダウングレードは行わないでください。信頼するroot証明書を認証済みの経路で配布し、接続先hostnameを指定します。' if ja else 'Keep crypto/tls; update to a supported Go 1.24-or-later release when required. This exact example was executed on Go 1.24.0; check the deployed release/build separately, without pinning or downgrading to the test version. Provision the trusted root certificate through an authenticated channel and supply the expected hostname.'
    caution='CurvePreferencesの配列順は優先順位を保証しません。既定設定もhybridを提供できますが、tlsmlkemと明示overrideを区別してください。例はX25519 fallbackを明示的に許可します。接続成功だけではhybridの証明になりません。Go 1.24には公開ConnectionState.CurveIDがありません。tlsmlkem=0では明示したhybrid groupも無効になるため、実効設定を確認してください。この例は非FIPS TLS向けです。FIPS必須環境ではポリシーを維持したまま別の対応策を評価してください。' if ja else 'CurvePreferences order does not guarantee preference. Defaults can offer hybrid too; distinguish tlsmlkem from explicit overrides. The example explicitly permits X25519 fallback. Connection success alone is not hybrid proof. Go 1.24 has no public ConnectionState.CurveID. tlsmlkem=0 disables even explicitly listed hybrid groups; check the effective setting. This example requires non-FIPS TLS; preserve mandatory FIPS policy and assess a separate supported route.'
    validation='TLS 1.3かつX25519MLKEM768だけを許す専用peerで、証明書・hostname検証を有効にした接続を確認してください。非重複group、誤ったtrust・hostnameは拒否し、古典fallbackは別結果として記録します。' if ja else 'Use a dedicated peer permitting only TLS 1.3 and X25519MLKEM768, with certificate and hostname verification enabled. Reject nonoverlapping groups, wrong trust and wrong hostnames; record classical fallback separately.'
   else:
    title='rustlsのaws-lc providerで古典group制限を見直す' if ja else 'Review the classical group override with the rustls aws-lc provider'
    prerequisites='rustlsと明示選択したaws-lc-rs providerを維持します。所属プロジェクトのcrate指定を確認し、必要な版・featureを更新した後の参考例です。実行環境はRust 1.93.1、rustls 0.23.27、aws-lc-rs 1.13.0、aws-lc-sys 0.28.2、非FIPSです。固定lockとaws_lc_rs・prefer-post-quantum・std・tls12 featuresで検証しました。信頼するroot証明書を認証済み経路で配布し、hostname検証を維持してください。' if ja else 'Keep rustls and the explicitly selected aws-lc-rs provider; check the scoped crate declaration and update that route and its features when needed before using this future-target example. Execution used Rust 1.93.1, rustls 0.23.27, aws-lc-rs 1.13.0 and aws-lc-sys 0.28.2, non-FIPS, with the frozen lock and aws_lc_rs, prefer-post-quantum, std and tls12 features. Provision the root certificate through an authenticated channel and preserve hostname verification.'
    caution='prefer-post-quantumはprovider既定groupの優先順を変えます。無効でもhybrid自体は利用可能です。例の明示group設定と既定優先順は別です。X25519 fallbackを明示的に許可しています。ringやFIPS、別backendへの変更は別の移行です。依存関係の存在から実providerや交渉結果を推定しないでください。' if ja else 'prefer-post-quantum changes provider default preference; hybrid remains available without it. Explicit example groups and default preference are separate. X25519 fallback is explicitly permitted. Switching to ring, FIPS or another backend is a separate migration. Dependency presence does not establish the selected provider or negotiated outcome.'
    validation='専用TLS 1.3 peerと接続し、negotiated_key_exchange_groupでX25519MLKEM768を確認してください。非重複group、誤ったtrust・hostname、groupのないproviderを拒否し、ringとhybrid専用peerの不一致、feature無効化、古典fallbackを区別します。' if ja else 'Connect to a dedicated TLS 1.3 peer and observe X25519MLKEM768 using negotiated_key_exchange_group. Reject nonoverlap, wrong trust/hostname and an empty provider; distinguish ring incompatibility, feature disabling and classical fallback.'
   caution+=(' TLS1.2のRSA suiteは同じ設定を調べる入口であり、hybrid suiteへの置換対象ではありません。hybrid鍵交換はPQC証明書認証を意味しません。' if ja else ' The TLS1.2 RSA suite is an entry point for inspecting this configuration, not a suite to replace with a hybrid suite. Hybrid key exchange does not imply PQC certificate authentication.')
   fields={'output_id':'reference.'+case,'title':title,'priority':'advisory','rationale':title,'remediation.kind':'code','example.language':lang,'example.before':before,'example.after':after,'remediation.prerequisites':prerequisites,'remediation.cautions':caution,'remediation.validation':validation,'remediation.migration.role':'primary','remediation.migration.stage':'after_upgrade','remediation.migration.version_field':'project.runtime.go' if go else 'project.library.rustls','remediation.migration.minimum_version':'1.24.0' if go else '0.23.27','remediation.migration.tested_version':'1.24.0' if go else '0.23.27'}
   fields.update({'remediation.capability.'+k:v for k,v in caps.items()})
   values=['advice.reference.'+case]+[fields[k] for k in ['remediation.kind','example.language','example.before','example.after']]
   for prefix in ['remediation.capability.','remediation.migration.']:
    for k in sorted(k for k in fields if k.startswith(prefix)):values.extend([k,fields[k]])
   binding=ev(execution,str(rec.relative_to(ROOT)));binding['scope']='remediation.execution.v1:'+sha(json.dumps(values,ensure_ascii=False,separators=(',',':')).encode())
   rows['messages'].append(record('action:reference-'+case+'-'+locale,dict(kind='message',action_id='advice.reference.'+case,language=locale,fields=fields,steps=[prerequisites,caution,validation],references=[index['new:go124-tls-api']['uri'] if go else index['new:rustls027-common-state']['uri']]),refs+[binding]))
 manifest=load(ROOT/'knowledge/manifest.json')
 for e in manifest['files']:
  p=dest/e['path'];p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes((ROOT/'knowledge'/e['path']).read_bytes())
 for kind,v in rows.items():
  path=f'curated/{kind}/reference-go-rustls.yml';dump(dest/path,v);manifest['files'].append(dict(path=path,sha256=sha((dest/path).read_bytes()),role='curated'))
 manifest['files'].sort(key=lambda e:e['path'])
 dump(dest/'manifest.json',manifest)
 print(dest)
if __name__=='__main__':draft(sys.argv[1])
