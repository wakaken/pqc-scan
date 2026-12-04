# 対応する入力と検査範囲

[English](COVERAGE.md) · [README](../../README.ja.md)

入力形式ごとの対応範囲と、検査の制約を確認できます。\
スキャナーと同じ版のルールを使ってください。\
[入力の概要](../../README.ja.md#targets)と[スキャン手順](SCANNING.ja.md)も参照してください。

## 目次

- [依存関係ファイル](#dependencies)
- [SBOM](#sbom)
- [公開証明書と公開鍵](#certificates)
- [設定ファイルとルール](#configuration)
- [ソースコード](#source-limits)
- [秘密情報と除外範囲](#privacy)

<a id="dependencies"></a>

## 依存関係ファイル

次のファイルから、関連ライブラリとバージョン情報を調べます。

- Rust: `Cargo.toml`、`Cargo.lock`
- Ruby: `Gemfile`、`Gemfile.lock`、`gems.rb`、`gems.locked`、`*.gemspec`
- Java: `pom.xml`、`build.gradle`、`build.gradle.kts`、`gradle.lockfile`
- Go: `go.mod`
- JavaScript／TypeScript: `package.json`、`package-lock.json`、`pnpm-lock.yaml`
- Python: `requirements.txt`、`Pipfile.lock`、`poetry.lock`
- PHP: `composer.json`、`composer.lock`
- C#: `*.csproj`、`Directory.Packages.props`、`Directory.Build.props`、`packages.config`、`packages.lock.json`、`global.json`
- C/C++: `vcpkg.json`、`vcpkg-configuration.json`、`conanfile.txt`、`conan.lock`、`CMakeLists.txt`、`*.cmake`の静的な参照

依存関係ファイルで指定されたバージョンと、ロックファイルに記録されたバージョンは区別します。\
動的に決まる値は、確定済みの値として扱いません。\
ライブラリが見つかっても、その暗号方式が実際に使われているとは限りません。

<a id="sbom"></a>

## SBOMの読み込み

CycloneDX JSON（1.4〜1.7、`*.cdx.json`／`*bom*.json`）と
SPDX JSON（2.2〜2.3、`*.spdx.json`／`*sbom*.json`）に対応します。\
SBOMに記録されたコンポーネントやパッケージを調べます。\
実際にインストールされているかは確認しません。

<a id="certificates"></a>

## 公開証明書と公開鍵

`.pem`、`.crt`、`.cer`、`.der` の公開証明書から、署名と公開鍵の方式を調べます。\
対応する鍵長・曲線と、有効期間も確認できます。\
証明書の署名と公開鍵は別々に表示します。\
期限の判定はスキャン時点の日時に基づきます。\
証明書の信頼性や接続先での利用を保証するものではありません。

v0.6から秘密鍵のスキャンとヘッダーの検出を廃止しました。\
PKCS#12/PFXなどの既知の鍵ストアは読み込み前に除外します。\
公開証明書を別に書き出してスキャンし、秘密鍵やパスワードは渡さないでください。\
暗号APIや公開鍵への参照は、引き続き検出します。\
詳しくは[秘密鍵ファイルの除外と制約](SCANNING.ja.md#secret-files)を参照してください。

<a id="configuration"></a>

## 設定ファイルとルール

Kubernetes／Ingress、nginx、Apache httpd、Envoy、Istio、HAProxy、Traefikの設定ファイルに対応します。\
TLS・暗号スイート・鍵交換グループなどの設定を調べます。\
ファイル上の設定であり、稼働中の接続で有効な方式を確認した結果ではありません。

組み込みルールは135件です。\
同梱の `rules/default` を指定して使ってください。\
別の暗号知識ベースの検出定義を使う場合は、[検証とルールの出力手順](KNOWLEDGE.ja.md)に従ってください。

<a id="source-limits"></a>
<a id="source-facts"></a>

## ソースコードの検査範囲

対応する言語は、Java、Go、JavaScript、TypeScript／TSX、Python、Rust、Ruby、PHP、C#、C/C++です。\
ソースコードにある暗号APIや方式名への参照を調べます。\
コードは実行しません。\
検出できる利用パターンには制限があるため、すべての暗号処理を発見できるわけではありません。\
方式名が見つかっても、実行時の利用やPQC対応の完了を意味しません。

<a id="privacy"></a>

## 秘密情報の扱いと検査の除外範囲

### レポートを共有する前に確認すること

認識した秘密鍵や認証情報はレポート上でマスクしますが、すべての秘密情報を検出するものではありません。\
レポートには、検出箇所を含むコード抜粋、ファイルのパス、証明書の公開情報などが残ります。\
組織内や第三者と共有する前に、内容を十分に確認してください。

### 検査対象から外れる条件

| 条件 | 既定の扱い・変更方法 |
|---|---|
| Gitの除外設定 | 設定に従って対象から除外します |
| ディレクトリ・形式 | `.git`、`node_modules`、`target`、`dist`、`docs`、Markdown、既知の画像・アーカイブ・バイナリなどを除外します |
| ファイルサイズ | 既定は2 MiBまでです。CLIとフォルダ選択画面で1〜64 MiBに変更できます |
| テストコード | 既定で含みます。`--exclude-tests` または画面の「テストコードを除外」で除外できます |
| 独自のパス | `.pqcignore` に指定できます |
| シンボリックリンク | リンク先のファイルは読み取りません |

設定方法は[サイズ上限](SCANNING.ja.md#ファイルサイズの上限)と[対象の選び方](SCANNING.ja.md)を参照してください。\
除外された範囲や未対応の入力もあるため、検出件数が0件でも、安全性は判断できません。
