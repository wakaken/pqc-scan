# 耐量子暗号への移行調査レポート

作成日時: 2026-12-04 12:09:19 +09:00 (UTC+09:00)

確認が必要な指摘（件）: 7 / 参考情報（件）: 0 / 検査対象ファイル数: 5

|重大度|件数（全検出）|
|---|---:|
|緊急|3|
|高|1|
|中|3|

## 対応候補の索引

|ルール・説明|重大度|判断の目安|件数|ファイル数|
|---|---|---|---:|---:|
|[CERT_RSA_2048](#rule-0) 証明書の公開鍵に2048ビットRSAが使われています。|緊急|量子計算によるリスクあり|1|1|
|[CERT_RSA_SIGNATURE](#rule-1) 証明書のRSA系署名方式が見つかりました。|緊急|量子計算によるリスクあり|1|1|
|[JWT_RS256](#rule-2) JWT・JOSEのRS256署名方式への参照が見つかりました。実際の署名処理で使われるかは未確認です。|緊急|量子計算によるリスクあり|1|1|
|[SSH_RSA_ALGO](#rule-3) SSHのRSA関連設定・方式名が見つかりました。|高|量子計算によるリスクあり|1|1|
|[SSH_AUTHORIZED_KEYS_RSA](#rule-4) ssh-rsaというトークンで始まる行が見つかりました。ファイルの用途と鍵本体の妥当性は未確認です。|中|量子計算によるリスクあり|1|1|
|[SSH_CONFIG_HOSTKEY_RSA](#rule-5) SSHのHostKey指定にssh_host_rsa_keyを含むパス参照が見つかりました。実鍵の種類は未確認です。|中|量子計算によるリスクあり|1|1|
|[TS_PY_RSA_USAGE](#rule-6) PythonのRSA関連APIの参照が見つかりました。|中|量子計算によるリスクあり|1|1|

## 参考情報の索引

|ルール・説明|重大度|判断の目安|件数|ファイル数|
|---|---|---|---:|---:|

<a id="rule-0"></a>

## CERT_RSA_2048

証明書の公開鍵に2048ビットRSAが使われています。

確認すること: 認証局と検証側が対応するPQC署名への移行を計画してください。従来型の鍵を大きくするだけでは量子脆弱性は解消しません。

|検出箇所|検出した記述|対応・詳細|
|---|---|---|
|<a id="finding-0"></a>[public.der:1:1](#finding-0)|RSA 2048-bit|認証局と検証側が対応するPQC署名への移行を計画してください。従来型の鍵を大きくするだけでは量子脆弱性は解消しません。 / 周辺コードなし|

このルールの全箇所に共通する確認・計画（各行で確認済みの事実ではありません）:

- [既存方式とPQCを併用し、段階的に移行する](#action-0)
- [証明書の発行と信頼設定の更新を計画する](#action-1)

この位置の検出記録: 2 · 異なるルールと根拠を確認してください。記録の件数は、独立した暗号利用の数とは限りません。


### public.der:1:1 — 一致したルール

- `CERT_RSA_2048` (緊急): 証明書の公開鍵に2048ビットRSAが使われています。 — 認証局と検証側が対応するPQC署名への移行を計画してください。従来型の鍵を大きくするだけでは量子脆弱性は解消しません。

<a id="rule-1"></a>

## CERT_RSA_SIGNATURE

証明書のRSA系署名方式が見つかりました。

確認すること: 認証局・検証側・鍵形式の対応を確認し、標準化されたPQC署名への移行候補を評価してください。

|検出箇所|検出した記述|対応・詳細|
|---|---|---|
|<a id="finding-1"></a>[public.der:1:1](#finding-1)|sha256WithRSAEncryption|認証局・検証側・鍵形式の対応を確認し、標準化されたPQC署名への移行候補を評価してください。 / 周辺コードなし|

このルールの全箇所に共通する確認・計画（各行で確認済みの事実ではありません）:

- [既存方式とPQCを併用し、段階的に移行する](#action-0)
- [証明書の発行と信頼設定の更新を計画する](#action-1)

この位置の検出記録: 2 · 異なるルールと根拠を確認してください。記録の件数は、独立した暗号利用の数とは限りません。


### public.der:1:1 — 一致したルール

- `CERT_RSA_SIGNATURE` (緊急): 証明書のRSA系署名方式が見つかりました。 — 認証局・検証側・鍵形式の対応を確認し、標準化されたPQC署名への移行候補を評価してください。

<a id="rule-2"></a>

## JWT_RS256

JWT・JOSEのRS256署名方式への参照が見つかりました。実際の署名処理で使われるかは未確認です。

確認すること: 署名・検証・テストのどの記述かを確認し、JOSE形式と利用するライブラリ・検証側の対応を調べてください。

|検出箇所|検出した記述|対応・詳細|
|---|---|---|
|<a id="finding-2"></a>[mixed.txt:1:1](#finding-2)|RS256|JWTの署名方式と検証側の移行手順を決める / [JWTの署名方式と検証側の移行手順を決める](#action-2) / [周辺コード](#source-2)|

このルールの全箇所に共通する確認・計画（各行で確認済みの事実ではありません）:

- [既存方式とPQCを併用し、段階的に移行する](#action-0)
- [暗号方式を切り替えられる共通処理を設ける](#action-3)

この位置の検出記録: 2 · 異なるルールと根拠を確認してください。記録の件数は、独立した暗号利用の数とは限りません。


### mixed.txt:1:1 — 一致したルール

- `JWT_RS256` (緊急): JWT・JOSEのRS256署名方式への参照が見つかりました。実際の署名処理で使われるかは未確認です。 — 署名・検証・テストのどの記述かを確認し、JOSE形式と利用するライブラリ・検証側の対応を調べてください。
- `API_JOSE_RSA_ALG` (高): RSA系のJWT・JOSE方式識別子の参照が見つかりました。 — 移行先を選ぶ前に、JOSEの方式識別子、鍵の符号化、JWT・JOSEライブラリと全検証側の対応を確認してください。PQCプリミティブの対応だけで互換性は確定しません。

<a id="source-2"></a>

### mixed.txt:1:1

    > 1 RS256
      2 [masked-sensitive-value]
      3 [masked-sensitive-value]

<a id="rule-3"></a>

## SSH_RSA_ALGO

SSHのRSA関連設定・方式名が見つかりました。

確認すること: ホスト認証のPQC対応とハイブリッド鍵共有を分けて計画してください。ssh-ed25519も古典暗号の署名方式です。

|検出箇所|検出した記述|対応・詳細|
|---|---|---|
|<a id="finding-3"></a>[id_rsa.pub:1:1](#finding-3)|ssh-rsa|ホスト認証のPQC対応とハイブリッド鍵共有を分けて計画してください。ssh-ed25519も古典暗号の署名方式です。 / [周辺コード](#source-3)|

このルールの全箇所に共通する確認・計画（各行で確認済みの事実ではありません）:

- [既存方式とPQCを併用し、段階的に移行する](#action-0)

この位置の検出記録: 2 · 異なるルールと根拠を確認してください。記録の件数は、独立した暗号利用の数とは限りません。


### id_rsa.pub:1:1 — 一致したルール

- `SSH_RSA_ALGO` (高): SSHのRSA関連設定・方式名が見つかりました。 — ホスト認証のPQC対応とハイブリッド鍵共有を分けて計画してください。ssh-ed25519も古典暗号の署名方式です。

<a id="source-3"></a>

### id_rsa.pub:1:1

    > 1 ssh-rsa SYNTHETIC_PUBLIC_REFERENCE

<a id="rule-4"></a>

## SSH_AUTHORIZED_KEYS_RSA

ssh-rsaというトークンで始まる行が見つかりました。ファイルの用途と鍵本体の妥当性は未確認です。

確認すること: ファイルと用途を特定し、公開鍵の妥当性と必要なアクセスを確認してから、更新を計画してください。

|検出箇所|検出した記述|対応・詳細|
|---|---|---|
|<a id="finding-4"></a>[id_rsa.pub:1:1](#finding-4)|ssh-rsa|ファイルと用途を特定し、公開鍵の妥当性と必要なアクセスを確認してから、更新を計画してください。 / [周辺コード](#source-4)|

このルールの全箇所に共通する確認・計画（各行で確認済みの事実ではありません）:

- [既存方式とPQCを併用し、段階的に移行する](#action-0)

この位置の検出記録: 2 · 異なるルールと根拠を確認してください。記録の件数は、独立した暗号利用の数とは限りません。


### id_rsa.pub:1:1 — 一致したルール

- `SSH_AUTHORIZED_KEYS_RSA` (中): ssh-rsaというトークンで始まる行が見つかりました。ファイルの用途と鍵本体の妥当性は未確認です。 — ファイルと用途を特定し、公開鍵の妥当性と必要なアクセスを確認してから、更新を計画してください。

<a id="source-4"></a>

### id_rsa.pub:1:1

    > 1 ssh-rsa SYNTHETIC_PUBLIC_REFERENCE

<a id="rule-5"></a>

## SSH_CONFIG_HOSTKEY_RSA

SSHのHostKey指定にssh_host_rsa_keyを含むパス参照が見つかりました。実鍵の種類は未確認です。

確認すること: 参照先のファイル、実鍵の種類、有効なSSH設定と接続クライアントを確認してから、鍵の更新を計画してください。

|検出箇所|検出した記述|対応・詳細|
|---|---|---|
|<a id="finding-5"></a>[sshd_config:1:1](#finding-5)|HostKey ***sa_key|参照先のファイル、実鍵の種類、有効なSSH設定と接続クライアントを確認してから、鍵の更新を計画してください。 / [周辺コード](#source-5)|

このルールの全箇所に共通する確認・計画（各行で確認済みの事実ではありません）:

- [既存方式とPQCを併用し、段階的に移行する](#action-0)

### sshd_config:1:1 — 一致したルール

- `SSH_CONFIG_HOSTKEY_RSA` (中): SSHのHostKey指定にssh_host_rsa_keyを含むパス参照が見つかりました。実鍵の種類は未確認です。 — 参照先のファイル、実鍵の種類、有効なSSH設定と接続クライアントを確認してから、鍵の更新を計画してください。

<a id="source-5"></a>

### sshd_config:1:1

    > 1 HostKey /etc/ssh/ssh_host_rsa_key

<a id="rule-6"></a>

## TS_PY_RSA_USAGE

PythonのRSA関連APIの参照が見つかりました。

確認すること: 暗号ライブラリのバージョンと実装を確認し、署名・鍵共有それぞれのPQC移行候補を調べてください。

|検出箇所|検出した記述|対応・詳細|
|---|---|---|
|<a id="finding-6"></a>[api.py:2:7](#finding-6)|rsa.gene***te_key|暗号ライブラリのバージョンと実装を確認し、署名・鍵共有それぞれのPQC移行候補を調べてください。 / [周辺コード](#source-6)|

このルールの全箇所に共通する確認・計画（各行で確認済みの事実ではありません）:

- [既存方式とPQCを併用し、段階的に移行する](#action-0)
- [暗号方式を切り替えられる共通処理を設ける](#action-3)
- [実行環境と通信相手のPQC対応を確認する](#action-4)

### api.py:2:7 — 一致したルール

- `TS_PY_RSA_USAGE` (中): PythonのRSA関連APIの参照が見つかりました。 — 暗号ライブラリのバージョンと実装を確認し、署名・鍵共有それぞれのPQC移行候補を調べてください。

<a id="source-6"></a>

### api.py:2:7

      1 from cryptography.hazmat.primitives.asymmetric import rsa
    > 2 key = rsa.generate_private_key(public_exponent=65537, key_size=2048)

## 対応案の詳細

各検出箇所から、その箇所に該当する対応案だけを参照します。同じ内容は一度だけ掲載します。

<a id="action-0"></a>


#### 既存方式とPQCを併用し、段階的に移行する (早めに対応)

検出した方式には、量子計算による将来のリスクがあります。接続相手との互換性を確かめながら移行を進めてください。

1. 利用箇所と担当チームを洗い出してください。
2. 既存のPQC・複合構成を確認し、移行が必要なら新旧方式の併用を試してください。
3. 旧方式を廃止する条件と時期を決めてください。

参考資料:

- https://csrc.nist.gov/projects/post-quantum-cryptography
- https://csrc.nist.gov/pubs/fips/203/final
- https://csrc.nist.gov/pubs/fips/204/final
<a id="action-1"></a>


#### 証明書の発行と信頼設定の更新を計画する (早めに対応)

FIPS 204/205は署名方式の規格であり、共通のハイブリッド証明書形式を定めていません。

1. CBOMで証明書の署名方式と鍵情報を確認してください。
2. 具体的な構成と符号化形式を選び、プロバイダー、認証局、クライアント、信頼ストアの対応を確認してから発行を計画してください。
3. 対応が確認できた構成だけを本番以外で試してください。形式や利用環境が非対応なら未検証のままとし、別の対応済みの移行方法を検討してください。
4. ルート・中間・サーバー証明書の再発行手順を決めてください。

参考資料:

- https://csrc.nist.gov/pubs/fips/204/final
- https://csrc.nist.gov/pubs/fips/205/final
<a id="action-2"></a>


#### JWTの署名方式と検証側の移行手順を決める (早めに対応)

RSA・ECDSAなどの署名には、量子計算による将来のリスクがあります。署名側だけを変えると認証に失敗するため、検証側と合わせて計画してください。

1. 許可するalgを明示し、弱い方式や意図しない既定値を受け付けない設定にしてください。
2. 移行中はトークンの有効期間を短くすることを検討してください。
3. JOSEの方式名・鍵形式とライブラリの対応を確認し、署名側より先に検証側を更新してください。

参考資料:

- https://www.rfc-editor.org/rfc/rfc7519
<a id="action-3"></a>


#### 暗号方式を切り替えられる共通処理を設ける (早めに対応)

方式に依存する呼出しを分離すると、古典暗号からPQCへ段階的に移行しやすくなります。

1. 署名・検証・鍵共有を共通の処理にまとめてください。
2. 設定で古典・ハイブリッド・PQCの各実装を選べる構成を検討してください。
3. 実装の変更を結合テストで確認してください。

参考資料:

- https://csrc.nist.gov/projects/post-quantum-cryptography
<a id="action-4"></a>


#### 実行環境と通信相手のPQC対応を確認する (計画して対応)

コードに方式名があるだけでは、その環境で動くか、接続相手が対応しているかは分かりません。

1. cryptography 47.0.0で追加されたAPIと、48.0.0で追加されたOpenSSL 3.5.0以降への対応を確認してください。実際の暗号処理を担うライブラリにも依存します。
2. 実際に配備しているバージョン、プロバイダー、機能設定を確認してください。
3. 本番設定を変える前に、接続相手との互換性を試してください。

参考資料:

- https://cryptography.io/en/48.0.0/changelog/
- https://cryptography.io/en/48.0.0/hazmat/primitives/asymmetric/mlkem/
- https://cryptography.io/en/48.0.0/hazmat/primitives/asymmetric/mldsa/

## 棚卸しデータ

- [CBOM](cbom.json): 8
- [Dependency SBOM](dependency-sbom.json): 0


## 検査範囲と完了状況

完了は、ignore設定・除外・サイズ制限を適用した範囲内で、対応する検査を終えたという意味です。実際の稼働、証明書の信頼性、安全性を保証しません。列挙されなかったファイルは不明です。

|項目|内容|
|---|---|
|検査状態|宣言した範囲内で検査完了 (complete_within_scope)|
|選択したファイル|5|
|読み込み成功|5|
|読み込み失敗|0|
|解析完了ファイル数|5|
|部分成功|0|
|解析失敗|0|
|未対応|0|
|検出器の対象外|0|
|不明|0|
|列挙できた除外|8|
|列挙失敗|0|
|列挙されなかった範囲|不明|

## 検査の診断情報

理由ごとの件数と最大3件のファイル例を示します。全件の記録は診断JSONに残ります。

|項目|内容|
|---|---|
|既定の設定で対象外です (excluded_path): Path is excluded by the default scan policy.|8件; id_ed25519_sk; id_rsa; privkey.pem|

## 観測の確認根拠と利用状態

確認根拠は情報を集めた方法、利用状態は観測した内容を示します。静的な参照や証明書の解析だけでは、稼働や信頼性を確認したことにはなりません。

|項目|内容|
|---|---|
|observation-v1-025d62e6f8537c499ec7b3c73215b1f1db037faf65d35b93a0cea37c40cccd98|確認根拠: 構文パターンの一致 (syntactic); 利用状態: 参照あり (referenced)|
|observation-v1-b7292880f1baf39231d58b70707b577e9bff52e8871b3f68f4645bd3aa1fd03d|確認根拠: 文字列の一致 (lexical); 利用状態: 参照あり (referenced)|
|observation-v1-f5e4700c4b0548450242ebc3f32e549b3e39e3142af81efc5d9142ac3ad2f90f|確認根拠: 文字列の一致 (lexical); 利用状態: 参照あり (referenced)|
|observation-v1-f2d5eab59db196a4403d54724851f614c26f22738e7d58ca61aa06c71e996d7c|確認根拠: 文字列の一致 (lexical); 利用状態: 参照あり (referenced)|
|observation-v1-7a2c3d223e911f22c5d20e1bf348cfd31e19261d97caf3e6f6c39dafc710e5ab|確認根拠: 文字列の一致 (lexical); 利用状態: 参照あり (referenced)|
|observation-v1-b9fbadf72abbe4af1e23d11fa52f147360eef74af155d6858047f665bfddaaa9|確認根拠: 公開情報を解析済み (parsed); 利用状態: 不明 (unknown)|
|observation-v1-7b11b13afb035d5e77c0a1776b943834676262063fd9e64620c95b7bd31cc7e3|確認根拠: 文字列の一致 (lexical); 利用状態: 参照あり (referenced)|

## ローカルの参考評価

収集した事実と、利用者が申告した未検証の条件に基づくローカル方針の評価です。稼働確認や移行完了を保証しません。条件を満たす判定も、その評価方針の範囲に限ります。

|項目|内容|
|---|---|
|評価方針|migration-review-v2|
|全体の判定|ローカル方針で要確認 (fail)|
|理由コード|inventory_not_exhaustive, applicable_asset_violation|
|asset-v1-dae48197d26ca7335bd9cfb1cb9f7777aaeedd585645f6cf68af6b5450eff8d8|ローカル方針で要確認 (fail); observed_primitive_quantum_vulnerable|
|asset-v1-21bb03bffb268e7b5726fdb5ff7bfc95036a64a99256d51d55fc7af879da6cb5|ローカル方針で要確認 (fail); observed_primitive_quantum_vulnerable|
|asset-v1-f9b0807c83fcd58d4c493d946e52184ab54da923f01d82b0a4d4e7fd59f8658e|ローカル方針で要確認 (fail); observed_primitive_quantum_vulnerable|
|asset-v1-7bbf1f29e19625b0e55aab993b0f879f9b6e4412b02839f7727cae2aadf29cd3|ローカル方針で要確認 (fail); observed_primitive_quantum_vulnerable|
|asset-v1-8f840a694ce3a2aabc09a6c926ba150227da1967ad9ea770b8d1da6e8d9e7fa1|ローカル方針で要確認 (fail); observed_primitive_quantum_vulnerable|
|asset-v1-70040dd83548ebe9db3bc9797c050f9e331241f6289c246b0d2a0e3c0c3e80a0|ローカル方針で要確認 (fail); observed_primitive_quantum_vulnerable|
|asset-v1-2ba7a4faa481ace59786bd0dfdadb51b2cca75c2fb70bacee8b68c5cae66a0ad|評価対象外 (not_applicable); not_a_primitive_policy_target|
|asset-v1-f39ef111ca6f99ac9782de150d5ce94283f19606058d9bfac352f72f6ee5644d|評価対象外 (not_applicable); not_a_primitive_policy_target|
|asset-v1-a618015884f9f0a565c84138597bb06f479b248184d44b26df3aa9fb8c4d9eb2|評価対象外 (not_applicable); not_a_primitive_policy_target|
|asset-v1-a09c4aa4c8de1a99cfa5e9945b9d7c393d1742372db177091b9b6f1c597719d4|評価対象外 (not_applicable); not_a_primitive_policy_target|
|asset-v1-67a8ff79c45cf991c06e2b3ef4fb50b13f2f8a96e3f6303713a87231d99c0081|評価対象外 (not_applicable); not_a_primitive_policy_target|
|asset-v1-b01f775548d695169c7de18f816a8d475c74863f0d1b638f1561da027eaccbbc|評価対象外 (not_applicable); not_a_primitive_policy_target|
|asset-v1-fbdd489c4e4900c07ff6e6a00bebd370f7cfc35cfbd4bcfcc53843f76cd7c722|評価対象外 (not_applicable); not_a_primitive_policy_target|
