# Independent initial-data review continuation

Reviewer: `/root/implementation_review_088`, `gpt-6.1-sol / medium`.
Overall implementation decision: changes requested. No replacement reviewer.
The exact admitted sets, original reviewed hashes and corrected-record hashes
are captured in evidence/primary-sources/review-approved-content-batch01.json
and review-approved-content-batch02.json. The following original reviewer text
is retained in its original language. Its content approvals do not approve code
fixes, testing, packaging, accuracy or completion. Tables of exact IDs and hashes
are also retained in those machine-readable receipts for admission checks.

## First data batch: original decision and limits (excerpts)

同じ実装レビューID `/root/implementation_review_088` で、**非source 325件とsource 18件の内容確認を承認**します。全体の判定は引き続き`changes_requested`です。登録時には、各レコードの依存出典も正式登録済みである必要があります。

対象版は **`9343a0fca8971f37ece3d139b76417461befc99e`** です。以下はサンプルからの推定ではなく、指定集合の全レコードについて値・対応先・条件・日付・引用範囲を照合した結果です。

### 承認集合の定義

次の集合を使用します。

- **F** = `ML-KEM`, `ML-DSA`, `SLH-DSA`
- **P** = `ML-KEM-{512,768,1024}`、`ML-DSA-{44,65,87}`、`SLH-DSA-{SHA2,SHAKE}-{128s,128f,192s,192f,256s,256f}`：18名称
- **S** = F ∪ P：21名称
- **A** = `AES-{128,192,256}`, `SHA-1`, `SHA-256`, `SHA-384`, `SHA-512`：7名称
- **C** = `P-256`, `P-384`, `P-521`

`alg:<名称>`などのIDでは名称を小文字化します。

| checkpoint内のファイル（`knowledge/curated/`以下） | 正確な選択条件 | 件数 |
|---|---|---:|
| `algorithms/initial.yml` | `alg:S`、`family:F`、`alg:A`、`family:{aes,sha-1,sha-2}` | 34 |
| `assessments/initial.yml` | `subject_ref ∈ alg:(S∪A)`。`property=classical_concerns`を除外 | 145 |
| `assessments/pqc-encoding.yml` | ファイル全件 | 33 |
| `detection/identifiers.yml` | `target_ref ∈ alg:S`。`identity.v1`の純粋方式OID、または`source.recognized:<Sの正式名称>`／`source.source_api:<Sの正式名称>`の完全一致 | 48 |
| `detection/public-der.yml` | `target_ref ∈ alg:S`の30件、および`target_ref ∈ curve:C`の3件 | 33 |
| `assessments/parameters.yml` | `subject_ref ∈ alg:P`。ML-KEMの3件を除外 | 15 |
| `algorithms/public-der.yml` | `id ∈ curve:C` | 3 |
| `assessments/public-der.yml` | `subject_ref ∈ curve:C` | 3 |
| `detection/protocol.yml` | `tls.version:{771,772}`と`tls.cipher_suite:{4865,4866,4867,49195,49196,49199,49200,52392,52393}` | 11 |
| **合計** | | **325** |

### 確認した根拠と限界

- FIPS 203／204／205の保持PDFを直接読み、用途、全18パラメーター集合、33件の公開鍵／署名長、耐量子設計という限定分類を照合しました。FIPS 203／204の保持errata原xlsxも確認しました。実装の正当性や稼働環境の安全性は承認していません。
- CSORの純粋ML-KEM／ML-DSA／SLH-DSAの18 OIDを全件照合しました。prehash方式は別物として除外しています。
- RFC 9881／9909から、承認した15方式のASN.1 parameters不在と公開鍵・署名のraw表現を照合しました。`legacy_scope: oid`は旧実装の互換表示規約として確認しました。
- AES／SHAの識別・用途・長さはFIPS 197／180-4、曲線3種のfield bitsとOIDはSP 800-186／RFC 5480で確認しました。
- 理想攻撃モデルの指数はGrover／BHTのoracleモデルと入力長の数学的解釈として確認しました。記録された限定条件どおり、運用上のsecurity bitsや古典的弱点がないことを意味しません。
- TLSの11対応はrustls原ソースのenum値と、該当9 cipher suiteのIANA登録を全件照合しました。rustls原ソースのGit blob SHA-1も再計算して一致を確認しました。対応状況・有効設定・交渉成功の承認ではありません。

### 内容確認を承認するsource 18件

```text
src:baseline-assessment
src:baseline-certificate-projection
src:fips203-2024
src:fips204-2024
src:fips205-2024
src:nist-csor-20261202
src:reference-s203-errata
src:reference-s204-errata
src:reference-r9881
src:reference-r9909
src:reference-f197-upd1
src:reference-f180-4
src:reference-sp800-186
src:reference-r5480
src:grover-9605043v3
src:reference-bht1997
src:reference-iana-tls
src:rustls-0-23-46-enums
```

保持原本のSHA-256、版・URI・取得receiptとの対応を確認しました。baselineの2件は**実装証跡**としての承認であり、暗号学的な一次根拠には扱いません。

### 修正確認待ち・未承認

- **取得日の不一致**：`src:cyclonedx`は`2026-12-02`ですが、取得receiptはUTCの`2026-12-01`です。この1項目を修正した版の確認待ちです。上記325件のうち、このsourceへの依存を持つレコードは修正・登録後に昇格してください。
- **存在しない節番号の引用**：`claim:ml-kem-{512,768,1024}-parameter-rule`の`Sections 3-5`はCSOR HTMLに存在しません。事実はML-KEM節末尾で確認できましたが、正確なlocatorへの修正確認まで3件を保留します。
- **RFCの版月が不一致**：`src:rfc6194-2011`はAprilですが、保持原本は**March 2011**です。`claim:sha-1-classical_concerns`の本文はSection 4で支持されますが、source修正確認まで両件を保留します。
- **SSHマーカーの一次根拠が未登録**：`ext-info-{c,s}`と`kex-strict-{c,s}-v00@openssh.com`の4件は旧実装のみを引用しています。元仕様への照合・出典登録が必要です。

DSA restriction claimは指示どおり保留しました。残りの古典方式、ハイブリッド構成、SSH対応、公式ライブラリ／API対応、助言・翻訳・ルール等へ承認を広げていません。前回承認した3件とも重複しません。ファイル変更・昇格操作・広いテスト再実行は行っていません。

## Second data batch: original response excerpts (hash tables in batch02 receipt)

同じレビューID `/root/implementation_review_088` で、**今回245件を追加で内容承認**します。

- 前回保留分：修正版5件とSHA-1懸念1件＝6件
- 今回の新規集合：非source 227件＋source 12件＝239件

全体判定は引き続き`changes_requested`です。R1解消、実装修正の受入れ、最終検証完了は承認していません。

### 修正確認：6件

保持原本・receiptと照合し、以下を承認します。SHA-256は、確認時のレコード全体を`json.dumps(record, ensure_ascii=False, sort_keys=True, separators=(',', ':')).encode()`で表した値です。

- `src:cyclonedx`
- `src:rfc6194-2011`
- `claim:ml-kem-1024-parameter-rule`
- `claim:ml-kem-512-parameter-rule`
- `claim:ml-kem-768-parameter-rule`
- `claim:sha-1-classical_concerns`

修正された取得日・版月・locatorは適切です。SHA-1の懸念はRFC 6194 Section 4に対応し、HMACやpreimageへの同一の弱点を主張していません。

### 新規承認：227非sourceレコード

基本版は`9343a0fca8971f37ece3d139b76417461befc99e`です。ただし、`alg:ecdsa-sha1`とSSHマーカー4件は下記の修正版を対象にします。

**T**を次の21 IDの集合とします。

```text
alg:dh
alg:dsa
alg:dsa-sha1
alg:ec
alg:ecdh
alg:ecdsa
alg:ecdsa-sha1
alg:es256
alg:ed25519
alg:md5
alg:rs256
alg:rs384
alg:rs512
alg:rsa
alg:rsa-md5
alg:rsa-pss
alg:rsa-sha1
alg:rsa-sha256
alg:rsa-sha384
alg:rsa-sha512
alg:x25519
```

| `knowledge/curated/`以下 | 正確な承認集合 | 件数 |
|---|---|---:|
| `algorithms/initial.yml` | T、および`family:`の全件から前回承認済みの`family:{aes,sha-1,sha-2,ml-kem,ml-dsa,slh-dsa}`を除いた93件 | 114 |
| `assessments/initial.yml` | `subject_ref ∈ T`の全件 | 95 |
| `assessments/parameters.yml` | `subject_ref ∈ T`の全件 | 6 |
| `algorithms/public-der.yml` | `alg:ed448`, `alg:x448` | 2 |
| `assessments/public-der.yml` | `subject_ref ∈ {alg:ed25519,alg:ed448,alg:x25519,alg:x448}` | 6 |
| `detection/protocol.yml` | 下記SSHマーカー4件の修正版 | 4 |
| **合計** | | **227** |

全99 familyは、保持Registry原本の全99 familyと、名前・upstream hash・legacy projection・空componentsを一件ずつ照合しました。**Registry上の分類名だけの承認**です。各方式の安全性、実装対応、推奨、スキャナーの対応範囲を意味しません。

古典方式は、RFC 3279／5480／7518／7748／8017／8032、FIPS 186-5、IR 8547、Shor原論文などの保持本文を照合しました。95評価について値・条件・適用日を全件確認しました。

- `classical_standard`は公開された方式の歴史的分類です。現在のNIST承認や新規DSA署名の許可ではありません。
- RSA／ECの汎用識別だけで用途を確定していません。証明書署名の用途claimは`observed_role=certificate_signature`に限定されています。
- 6 parameter_ruleの閾値は、SP 800-131A Rev.2を参照する**ローカル助言閾値**です。数値上限は既存実装の処理制限として確認し、規格上の最大鍵長としては承認していません。
- Ed25519／Ed448の長さはRFC 8032、X25519／X448の長さはRFC 7748で確認しました。prehash方式との同一視や鍵の有効性の承認ではありません。

227件をID昇順で並べた全レコード配列の、上記と同じcanonical JSON形式によるSHA-256は次です。

```text
4b123e8d647b90785f68daaa57a53ca08463f8af15ab37e584207135dc814f11
```

SSHマーカーはRFC 8308 Sections 2.1／2.2とOpenSSH PROTOCOLの「1.9 transport: strict key exchange extension」で確認しました。OpenSSHの保持原本についてGit blob SHA-1を独立再計算し、`1894d573d739a497f9ad4220ff15171cb4d0488f`と一致しました。拡張の実際の交渉やpeerの動作を証明するものとしては扱いません。

### 新規承認：12 sourceレコード

```text
src:reference-r3279
src:reference-r8017
src:reference-r7518
src:reference-r8032
src:reference-r7748
src:reference-r6151
src:reference-ir8547
src:shor-9508027v2
src:reference-r5280
src:reference-s131a2
src:reference-r8308
src:openssh-9-6-protocol
```

`src:reference-r7748`の`publication_status=informational`への修正を確認しました。

12件をID昇順で並べた全レコード配列のcanonical SHA-256：

```text
b0ba50024ddd7e93bef3c5df80831ce1934beb47d12f7f606ec4ed3e7ea9ced3
```

ハイブリッド、残るAPI／handler／ライブラリ対応、migration／advice／paired messages／rulesの内容は今回承認していません。DSA restriction claimも保留です。コード修正の受入れ確認、ファイル変更、昇格操作、広いテスト再実行は行っていません。

## Third data batch and scoped fixes: original response excerpts

全体判定は **changes_requested** のままです。今回、新規 **164件（内容147件＋source17件）** を独立確認し、以下の限定集合について内容承認します。依存レコードを含む登録closureや、未確認カテゴリの承認を意味しません。

担当identityは `/root/implementation_review_088`、指定モデルは `gpt-6.1-sol / medium` です。対象worktree内の保持一次資料と各レコードを照合しました。追加エージェント、スキル、ファイル変更、広いテスト再実行は行っていません。

Main-agent indexing note: the exact147 content IDs,17 source IDs, reviewed file
hashes and both canonical set hashes are retained in
`evidence/primary-sources/review-approved-content-batch03.json`. Its precise
selected sets cover Node Crypto18/WebCrypto6, OpenJDK18, Go8 capabilities,
Node API39, digest normalization2, six current TLS/SSH hybrid identities,
30 scoped hybrid claims and20 protocol identifiers. No other content was approved.

- Node公式Crypto/WebCryptoの版固定原文で、正確なパラメーター名、生成API、導入版、OpenSSL要件を確認しました。OpenSSL 3.5の保持ソース3件では、`RSA-SHA256/384/512` が対応digestへ登録される経路まで確認しました。これらの文字列からRSA鍵の使用を推論する承認ではありません。
- JEP 496/497の原文で、Release 24、各パラメーター、鍵生成・署名・検証・KEM操作を確認しました。旧Kyber/Dilithiumとの互換性やJSSE対応には拡張しません。
- Go 1.24/1.27の保持リリースノートで、ML-KEM、ML-DSA、X.509、TLSの記載と条件を確認しました。既定offerと実際の交渉成立を区別しています。
- RFC 10024/10042の原文で6ハイブリッドの正確な構成、成分、用途、識別子を確認しました。構成全体の安全性や実装のcombinerを検証した承認ではありません。
- RFC 5656/8332/4253/8709/8731およびIANA資料で、Dの古典方式・曲線・署名ハッシュ・群番号を確認しました。保存識別子の対応に限定し、有効な実行経路や実行時対応は含めません。
- capabilityの上限版は確認範囲の境界として扱い、その後の非対応を意味すると解釈しません。

今回の集合に新たな未修正の内容上の指摘はありません。残存するAPI、handler、139 rules、library定義、その他capability、advice、paired messages、migration、旧方式・残algorithmは未承認です。DSA restriction claimも今回の集合に含めていません。

### R2〜R5の限定修正確認

`db7c2820554622b4fec29e9830c68e1037dd121a` の修正と、その後の予約接頭辞修正を読み取り専用で確認しました。

- **R2/R4**：Unknownの適用不明をIndeterminateへ反映し、標準上の注記を古典方式の失敗判定から分離する修正を確認しました。既存公開フィールドを維持する方針にも追加のblocking findingはありません。
- **R3**：`render_message` の利用、宣言依存・実利用依存のtrace、利用不能candidateの抑止を確認しました。元の指摘は解消しています。
- **R5**：有限handlerから実際の登録rule IDへdispatchする経路、128登録上限、既存解析木と残予算の共有、Go import selectorのデータ化を確認しました。元の指摘は解消しています。

途中で発見した予約接頭辞の追加経路は、`parameter_rule.below_minimum_concern` でした。既知の小鍵長懸念を標準注記などへ偽装できるためP1相当でしたが、共通 `concern_token` の適用により修正済みです。

確認した修正版：

```text
validation.rs SHA-256
60089e389cb2cf7ceb4d4411cfa892216dd5743c8eb5e2fe517f8541815e6d18

tests.rs SHA-256
cb96439888472ddb7c065eefa2d22254b5b8bc10800b6f2a5fd877c157fc425a
```

`review-r2-r4-parameter18.log` の対象テスト1件成功を確認しました。3 property × 2 prefixを拒否する内容です。既存の開発チェック証跡も確認しましたが、最終ソース全体のテストレビューを代替しません。

**R1は未解消です。** 今回の164件の内容承認とR2〜R5の限定確認から、初期KB全体、既定機能の回帰、または実装全体の受入れを推論しません。

## Fourth data batch: original response excerpts

全体判定は **changes_requested** を維持します。今回は **83件（内容79件＋source4件）** を独立内容承認します。追加の未修正findingはありません。

Main-agent index: exact IDs, fixed file hashes, canonical set hashes and all
pre-promotion record hashes are retained in
`evidence/primary-sources/review-approved-content-batch04.json`. The selected set
contains62 identifier/normalization and17 remaining public-DER descriptors;
four source IDs cover RFC4055/5758/8410 and the retained OpenSSL3.5 AES document.
The contents and limits of the original independent response follow.

保持一次資料のRFC 3279/4055/5480/5758/8410を照合し、RSA、RSA-PSS、DSA、ECDSA、Ed25519/Ed448、X25519/X448のOIDと公開鍵・署名形式の対応を確認しました。RSA-PSSの公開鍵パラメーターと署名パラメーターを混同していません。

public DERの承認は既存の解析範囲に限定します。

- RSAの `absent_or_null` は記録された互換許容です。
- DSAの `dsa_sequence` はパラメーター付き公開鍵を解析する範囲です。標準が認めるパラメーター省略形式への完全対応を意味しません。
- 古典署名の `opaque` は既存の外形観測方針です。署名値、パラメーター、暗号学的妥当性の検証を意味しません。
- Ed/X系のabsent parametersとraw形式、ECDSA-with-SHA2のabsent parametersは原文と一致しています。

46件の正規化は、対応する既承認方式の一次根拠、RFC 7518のJOSE名・曲線対応、保持OpenSSL AES文書、およびbaselineの正規化実装と照合しました。大文字小文字・区切り文字の変換は明記された局所方針として承認し、外部APIがその綴りを受理する主張には拡張しません。`EdDSA → EC` も、曲線やEd25519を推論しない既存の粗い射影として確認しました。

OpenSSL AES原本については内容に加えて、次を独立再計算しました。

```text
SHA-256:
4e261a316eba74fd08e6a1e01eec0f60960597f858acd636ffc439e4e4f979c3

Git blob SHA-1:
7bd3746c9ba2787bb43ae93c1195b90c06289b1b
```

今回、rules、handler登録、その他API・library・capability、advice、paired messages、migration、旧draft方式、残algorithmは承認していません。DSA restriction claimも集合外です。

読み取り専用の内容照合とハッシュ計算を実施し、コマンドは正常終了しました。広いテストは再実行していません。登録時には上記固定集合の完全一致と依存closureを確認してください。**R1および初期KB全体の受入れは未解消です。**

## Subsequent exact data-review index

The same implementation reviewer provided scoped approvals for batches05–13.
The immutable receipts below identify their exact selected sets and pre-admission
hashes. They do not constitute acceptance of the combined implementation or R1.
Content approval is distinct from activation: batch05 matchers await paired-message
closure; three batch10 PHP capabilities waited for the batch13 X-Wing identity.

```json
[
  {
    "batch": 5,
    "receipt": "tasks/088/evidence/primary-sources/review-approved-content-batch05.json",
    "sha256": "a34015d8f502b743f03911c23370087a49466bb56eb5c5c46108a1dd965b2f2c",
    "scope": null,
    "content_set_sha256": "9d79f9ead18dd44758f08ccd3f12b039c01612d15b140d30baa551e351052b20",
    "source_set_sha256": "1cd788db17c37c1f54c4bf5e9a421fd99b79558dfa4a15408d5f3b06b8acc3a9",
    "content_count": 0,
    "source_count": 13
  },
  {
    "batch": 6,
    "receipt": "tasks/088/evidence/primary-sources/review-approved-content-batch06.json",
    "sha256": "e067185c52cafeee2e56d49d5d8e3da4f2c18ed8bc3b6f57fd5444bef8bd3bdc",
    "scope": "Exact96 pyca/Python/normalization records plus6 sources",
    "content_set_sha256": "c369b8d0c8d5d1f00ddd17e85660308f0694dc38e8536d5bb6d9b3b88fbc56d3",
    "source_set_sha256": "b343938ba992531ade03e928bf1d0d559b08d94f3c5d4f64d580f7f4a44fc523",
    "content_count": 96,
    "source_count": 6
  },
  {
    "batch": 7,
    "receipt": "tasks/088/evidence/primary-sources/review-approved-content-batch07.json",
    "sha256": "801b81757fbe91e8c6e362b9444e81259f385c9964e8c8c6759826e59bd6b55a",
    "scope": "Exact limited content/source approval only; R1 and overall implementation changes_requested",
    "content_set_sha256": "68e5116a0db1cb506ed0832266feaa1f535c0aadb44761e6fe38445f2d6049e4",
    "source_set_sha256": "ae7202407241dbda2a13c00a8124f7cd07a25b48e8208cffb5957fad7b3e8f99",
    "content_count": 57,
    "source_count": 13
  },
  {
    "batch": 8,
    "receipt": "tasks/088/evidence/primary-sources/review-approved-content-batch08.json",
    "sha256": "c515d41fc511ca387adf7dac6b53d25c9a526baefa8389f1ee748e12ce054f02",
    "scope": "Exact limited content/source approval only; R1 and overall implementation changes_requested",
    "content_set_sha256": "e9988679375fe5a8d1ed3c87085f82a171a4d637a45824d21cf0a94a097c4314",
    "source_set_sha256": "88877bf39f8cc52c3c15ea80d613da306fc544159a38e17c1d0e35c42df16599",
    "content_count": 34,
    "source_count": 10
  },
  {
    "batch": 9,
    "receipt": "tasks/088/evidence/primary-sources/review-approved-content-batch09.json",
    "sha256": "9d52cf92f7bbb597e008006a61249fae5ad8ae2f8d846aa0b9cbb541aeacd1e4",
    "scope": "Exact64 scoped messages and13 sources; no activation of pending139 descriptors or overall acceptance",
    "content_set_sha256": "4802f2d5f013536f377f61e265938be7c6fc718980861ae114953f311bdad2e7",
    "source_set_sha256": "db0a208aa4bebf73d612a9f23b972ed9e28855f06696b3f505a93d75f9762917",
    "content_count": 64,
    "source_count": 13
  },
  {
    "batch": 10,
    "receipt": "tasks/088/evidence/primary-sources/review-approved-content-batch10.json",
    "sha256": "3e8b16f5226d56714505b3955d0aa77ac2c5a764d790bcb4164ac7871c40d66d",
    "scope": "Exact93 content plus13 sources; neither other C# APIs nor overall completion",
    "content_set_sha256": "8de9cd37848b00e076b575b9a52803f8f306e97cc6973552e012bcf066d28a93",
    "source_set_sha256": "53b0fb63dc1f2200d3aa905679b33cfb47048aca47cd58680305860c1a1922ce",
    "content_count": 93,
    "source_count": 13
  },
  {
    "batch": 11,
    "receipt": "tasks/088/evidence/primary-sources/review-approved-content-batch11.json",
    "sha256": "a2b51d7ab0fdda6b5362ae7ce36aa71ac578439193eb04b8636105fe2945ab49",
    "scope": "Exact60 migration candidates,4 scoped action messages and1 source; no other facts or overall acceptance",
    "content_set_sha256": "bd5a5b4f3a5e5285233268b6e958a156c8ded0f69b1354417e91f1d20ce64b2d",
    "source_set_sha256": null,
    "content_count": 64,
    "source_count": 1
  },
  {
    "batch": 12,
    "receipt": "tasks/088/evidence/primary-sources/review-approved-content-batch12.json",
    "sha256": "8475f477b8ecb309c76e251a7519a11ff7aee4f0de8f6fd9d95006ecaca7298e",
    "scope": "Exact314 local display/flags/C#factory descriptors plus2 implementation sources only",
    "content_set_sha256": "44fce9995710cb3827a37e7e61b41f3b582b924a7b85a5762ef94af5b24a8711",
    "source_set_sha256": "3694bc6f77cb663a46c615c1202aad742e2141e71a3b06cd184e65fb71a606d0",
    "content_count": 314,
    "source_count": 2
  },
  {
    "batch": 13,
    "receipt": "tasks/088/evidence/primary-sources/review-approved-content-batch13.json",
    "sha256": "8f89d16de27c890a65ccf53e2e49489662fbe3c34ad46f605d757ba0c206dd5c",
    "scope": "Exact83 remaining identity/assessment/identifier records and11 primary sources; three previously content-approved PHP capabilities activated after identity closure",
    "content_set_sha256": "163c49eb66099114b894cdb8e0abeee7f7b170a482ae304781b2d95724300454",
    "source_set_sha256": "c9bf0fc6881b4ede683e38e9d0b340cee37425292d679977ad5058b2366d7bb1",
    "content_count": 83,
    "source_count": 11
  }
]
```

## Batches14–17 and additional API corrections

The same implementation reviewer independently admitted exact bounded sets:

- Batch14:427 C/configuration/JOSE/include descriptors and23 sources.
- Batch15:170 C#/PHP/wrapper/advice descriptors and50 sources.
- Batch16:32 dispatch records with a distinct local-policy source, after the
  authoritative loader rejected implementation-only authority. The original
  source keeps ImplementationEvidence; no validator guard was weakened.
- Batch17:146 remaining C#/PHP descriptors and39 sources. Three Compat ML-DSA
  keygen projections remain outside that approval.

Each immutable receipt records exact IDs, file/canonical hashes, scope and
pre-admission record bytes. The reviewer also independently confirmed the17
retirement originals and dispositions in api-record-retirements19.json.

Original finding excerpts:

> C#の4 operationがECとDSAのAPIを混同しています。今回の承認集合には含めません。

> CompatのML-DSA keygen戻り値を数値位置の鍵ペアとして扱えません。

The first issue, two incorrect classical PEM factories, eight nonexistent
ParagonIE key imports and three nonexistent ParagonIE static generation methods
are removed from runtime data with complete originals retained. Their real
extension/Compat counterparts remain. The second issue is corrected to an
explicit reference-only keygen shape, gated by a required capability; it preserves
the known call and primitive while suppressing unsupported return-state tracking.
The reviewer has sent scoped confirmation, with explicit admission receipt still
pending. Unit53 and isolated same-binary CLI55 pass;54's failed synthetic fixture
metadata is retained separately. Default regressions await complete seed admission.

Global changes_requested and R1 remain open. These content approvals do not
replace final-source required checks or the independent test-review stage.

## Batches18–20 and closure

Same reviewer /root/implementation_review_088 content-approved bounded sets18–20;
immutable receipts preserve exact IDs, pre-admission canonical hashes and scope.
Batch20's199-record canonical SHA256 is
54f6053d9d4988c645ce5c436d4d5f6f546ce2acd51a74ad364b59558d5a49b0.
It first admits RFC8446, RFC8422 and Java25 JSSE primary-source records; the earlier
claim that these sources were already admitted was explicitly withdrawn.

The unchanged139 matcher records retain batch05 approval; the unchanged102 recipe
records retain batch19 approval. Batch20 activates both only after all paired
messages and source references become admitted. Runtime authoring67 validation
passes. All3,161 runtime records are now verified, but R1's default behavior,
final regressions and the required test review remain open.

The reviewer also scoped-confirmed source_api.rs SHA256
d66ec70ae02cabfdb6a941a4dd238b3ca40fa7034307997164ec2a379af56c71 and
source_api/tests.rs SHA256
3bf5886a4736245047b75bf9dc625ff25f2ef40274997c3face30177bb7eefa6.
The public enum/signatures/markers remain; selected-KB labels replace8 literals,
unknown/ambiguous bindings remain unknown, and strict legacy parameter rejection
is restored. Existing4 and added2 tests pass in59/60. This is scoped acceptance;
global changes_requested and both final-stage completion gates remain open.

## Regression admissions21–24

The same implementation reviewer content-approved exact canonical sets:

- Batch21: five bounded size/OIW-DSA corrections; canonical
  090d42bb64aad624728a2d9bdb14f36717b77cd4a838c6cc7add28e1fd3cc7de.
- Batch22: six dated hybrid monitor local-policy facts and one scoped source;
  canonical77861cc72fb85d0eb81d4897b2462f36dd4fc5ad252b91ec946e82c11cb9d2bc.
- Batch23:10 English rule-message grouping annotations and one scoped local
  source; canonicald0d27edddcf13f5276903683bc451728605a44b8342313a0c9dd85f8f1d0c9fe.
- Batch24:60 requirements-to-procedures classifications, two paired procedure
  messages and one local source; canonical
  977d972f8ef27b804cbff46826013941538ef2b4cc95fe653f45b6dde5e094d3.

All receipts preserve pre-admission complete records, source hashes, scope and
review identity. No arbitrary unknown requirement is treated as true. The
mandatory implementation-validation constraint remains in canonical candidate
steps and human presentation; it does not claim the work is complete. Content
admission does not accept final-source runtime, privacy, corpus or release gates.

The same reviewer identified a P1 in the first selective-privacy correction:
leaf-only matching could borrow another language/namespace's key positions. That
intermediate patch is not accepted. The main agent restricts existing global
shapes by language/full canonical spelling and preserves conservative unknown
shape handling, adds same-executable namesake controls and exact KB public-key
static-import role checks. Final scoped confirmation remains required.

## Implementation follow-up at61fc

The same reviewer retained changes_requested for a P1 discarded boolean in
static-public-import privacy and P2 classification copy in four current quality
rows. Source101's498 hashes and139 snapshots/40 changed definitions were confirmed;
original076 nine-case source-backed corrections were accepted in scope. CPP
recovery, finite module preflight, v2 writers and paired step rendering had no new
static blockers. Main's boolean/named-slot fix and103 negative proof are prepared;
final scoped confirmation and all completion gates remain open.


## Batch25: residual source definitions and inventory identity

The same independent reviewer approved exact15 records, canonical SHA256
`3b3ac2f76e15c60f6db77d5ade67836dd6957a26b74d90ccff54036f3369d199`.
The12 detection descriptors and3 sources, complete pre-admission records,
acquisition bindings and unsupported ML-KEM-512 internal-symbol disposition are
preserved in `evidence/primary-sources/review-approved-content-batch25.json`.
All15 were then activated and the manifest refreshed,bringing the total to3192.

The reviewer's scoped conclusion was:

> exact15件の内容を承認します。指摘した2箇所と隣接する条件付き構成mappingは、静的確認上、正式lookupへ移行しています。新たな阻害事項はありません。
>
> 今回のR1追加指摘は実装上解消しています。ただし、正式登録後の閉包・生成整合・既定回帰と必須最終検証が残るため、R1全体・最終受入・test reviewの承認には拡張しません。

This is a scoped content/implementation confirmation;it is not final quality
acceptance or a test-stage review. Reviewer identity/model and budget are unchanged.


## Checkpoint160 exact DER display admission (batch26)

Reviewer `/root/implementation_review_088`, assigned `gpt-6.1-sol / medium`,
independently approved the exact25 draft records whose ID-sorted canonical SHA256
is `2f8fdfde97bfdfc51160629cc7dc1f0313ba001710867dc132c336243323e26e`.
The reviewer directly compared the retained certificate detector with baseline047;
its SHA256 is recorded in the admitted local-policy source. The24body changes
add only `display_name`; target, encoding, parameter conditions and legacy scope
are unchanged. The source explicitly governs legacy output projection only.
Admission is recorded in `evidence/primary-sources/review-approved-content-batch26.json`.
This scoped approval does not cover final ID-restoration evidence, full-source
regression, overall implementation acceptance or independent test review.

Original reviewer decision excerpt:

> exact25件の内容を承認します。baseline表示を保持するローカル互換性変更として妥当です。
> これは正式な方式名・評価を汎用名へ戻す承認ではありません。


## Batch27 exact display-text policies and retained sources

The retained implementation reviewer independently approved22 local presentation
records and2 sources, canonical SHA256
`b2f888448c63f9881a2fe6133843b78dd5b387555da8d8131d151b1d404ab037`.
All21 tokens exactly match baseline047; the TLS suite grammar and original
prefilter spelling are retained. The source raw bytes match both original Git
files and their recorded hashes. These records classify text only; they do not
identify algorithm use, runtime support or safety. The128-record guard and3
consumer fixes received scoped static confirmation. Full final execution and
overall acceptance were explicitly excluded from that confirmation.
