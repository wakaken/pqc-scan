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
