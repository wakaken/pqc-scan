<!-- README hero -->
<p align="center">
  <img src="docs/images/pqc-scan-banner.webp" alt="pqc-scan / 耐量子暗号移行スキャナー" width="100%">
</p>

<p align="center">
  <a href="https://github.com/wakaken/pqc-scan/actions/workflows/pqc-scan.yml"><img alt="CI" src="https://github.com/wakaken/pqc-scan/actions/workflows/pqc-scan.yml/badge.svg?branch=develop"></a>
  <a href="https://github.com/wakaken/pqc-scan/releases"><img alt="Release" src="https://img.shields.io/github/v/release/wakaken/pqc-scan?display_name=tag"></a>
  <a href="LICENSE"><img alt="MITライセンス" src="https://img.shields.io/badge/license-MIT-blue"></a>
  <img alt="Rust" src="https://img.shields.io/badge/built%20with-Rust-CE422B?logo=rust&logoColor=white">
</p>

<p align="center">
  <a href="#quick-start">クイックスタート</a> ·
  <a href="#report-preview">レポート画面</a> ·
  <a href="docs/user/COVERAGE.ja.md">対応範囲と制約</a> ·
  <a href="README.md">English</a>
</p>

| 発見 | 調査 | レポート |
| :--- | :--- | :--- |
| 対応するソースコード・設定・証明書・依存ファイル内の暗号利用を調査。 | 検出場所・移行時の確認事項・検査の完了状況を確認。 | HTML・Markdownで結果を読み、JSON・SARIFで他のツールと連携。 |

<!-- /README hero -->

# pqc-scan

[English](README.md)

`pqc-scan` は、耐量子暗号（PQC）への移行調査に使うRust製のコマンドラインツールです。\
ローカルのプロジェクトを解析し、暗号方式やライブラリへの参照、その位置、確認すべき点をレポートにまとめます。\
JWT、TLS、PKI、SSHなどの暗号処理を変更する前に、調査する箇所を絞り込むために使います。

スキャンとレポート生成はローカルで完結します。\
AI・LLMを含む外部サービスへの接続やソースコードの外部送信などは一切行いません。

## 目次

- [スキャンできる成果物](#targets)
- [ツールの主な機能](#features)
- [使い始める](#quick-start)
- [ブラウザでスキャンする](#web-scan)
- [レポートの画面](#report-preview)
- [結果を確認する](#results)
- [移行確認機能を使う](#migration-review)
- [TLS・SSH接続先を診断する](#endpoint-probing)
- [利用ガイド](#guides)
- [制約と秘密情報の扱い](#limits)
- [ライセンス](#license)

<a id="targets"></a>

## スキャンできる成果物

ローカルのリポジトリを指定して、次の成果物を検査します。\
検出できるパターンや解析範囲は、ファイル形式によって異なります。

| 成果物 | 対象言語・ファイルの例 | 確認する内容 |
|---|---|---|
| ソースコード | Java、Go、JavaScript、TypeScript／TSX、Python、Rust、Ruby、PHP、C#、C、C++ | 暗号API、方式名、関連する利用パターン |
| 各種ミドルウェアの設定ファイル | Kubernetes／Ingress、nginx、Apache httpd、Envoy、Istio、HAProxy、Traefik | TLS、暗号スイート、鍵交換グループなどの設定 |
| 証明書ファイル | `.pem`、`.crt`、`.cer`、`.der` | 署名方式と公開鍵の方式、対応する鍵長・曲線、有効期間、公開情報のフィンガープリント |
| 依存関係の定義・ロックファイル | `Cargo.toml`、`Cargo.lock`、`package.json`、npm／pnpmのロック、Python・Ruby・Java・Goのファイル、Composer、NuGet／MSBuild、vcpkg、Conan、CMakeの静的な参照 | 関連ライブラリ、指定されたバージョン条件、対応する解決済みの依存関係の記録 |
| SBOM | CycloneDX JSON、SPDX JSON | スキャン対象の成果物で利用しているSBOM（依存コンポーネントやパッケージ） |

ファイルのサイズ上限はデフォルトで2MiBです。\
詳しくは[ファイルサイズの上限](docs/user/SCANNING.ja.md#ファイルサイズの上限)を参照してください。

v0.6から秘密鍵ファイルのスキャンと秘密鍵ヘッダーの検出を廃止しました。\
既知の秘密鍵名・形式とPKCS#12/PFXなどの鍵ストアは、`--include-non-scannable`を指定しても読み込み前に除外します。\
公開鍵・公開証明書、暗号API、鍵の参照先の検出は維持します。\
詳しくは[秘密鍵ファイルの除外と制約](docs/user/SCANNING.ja.md#secret-files)を参照してください。

<a id="features"></a>

## ツールの主な機能

- 暗号利用の手掛かりを探し、重大度・リスク・ソースの位置を示します。
- 耐量子暗号（PQC）への移行に向け、言語や実行環境に応じた確認事項を提示します。
- 調査用のHTML・Markdownと、他のツールとの連携に使えるJSON・SARIFを出力します。
- 暗号利用の検出結果とソフトウェアの依存関係を、別々の一覧にまとめます。
- バージョンを固定したオフラインの[暗号知識ベース](docs/user/KNOWLEDGE.ja.md)を使い、別のローカル暗号知識ベースを選択したり、使用したバージョンを記録したりできます。
- 暗号の用途・利用状況を入力し、PQCへの移行に必要な確認事項を整理できます。

v0.6.1は組み込み137ルールを備えています。\
変更点は[v0.6.1のリリースノート](docs/releases/v0.6.1.ja.md)を参照してください。\
スキャナー・ルール・暗号知識ベースは同じ配布物のものを使い、別の暗号知識ベースを選ぶ場合は[暗号知識ベースの更新手順](docs/user/KNOWLEDGE.ja.md)に従ってください。

レポートでは通常の引数と前後のコードを表示し、認識できた秘密情報をマスクします。\
詳しくは[コード抜粋の表示と保護](docs/user/REPORTS.ja.md#source-excerpts)を参照してください。

なお、スキャン時にPQC方式の名前が見つかっても、アプリケーションで正しく使われているとは限りません。
このような検出結果は、[結果の読み方](docs/user/REPORTS.ja.md#pqc-findings)で例を使って説明しています。

<a id="quick-start"></a>

## 使い始める

利用方法は次の3つです。

| 利用方法 | 必要なもの・手順 |
|---|---|
| ソースからインストールする | Rust環境を用意し、以下の手順でインストール・実行します |
| macOS Apple Silicon向けのバイナリ版を使う | Rust環境は不要です。<br>[インストールガイド](docs/user/DISTRIBUTION.ja.md)に沿って、公開アーカイブを取得・展開して使います |
| インストールせずにソースから実行する | Rust環境が必要です。<br>`cargo install`の代わりに、`cargo run`でビルド・実行します。<br>[実行手順](docs/user/SCANNING.ja.md#from-source)を参照してください |

以下は、**ソースからインストールしてスキャンする場合**の手順です。

### 1. インストールする

このリポジトリを取得し、以下のコマンドでインストールします。

```bash
cd /path/to/pqc-scan
cargo install --locked --path crates/pqc_scan_cli
```

標準ルールと暗号知識ベースを内蔵しているため、実行ファイルだけで使えます。\
更新後のv0.6.1配布物にも対応を含めています。\
以前にダウンロードした場合は、新しい配布物へ差し替えてください。\
詳しくは[導入ガイド](docs/user/DISTRIBUTION.ja.md#standalone-executable)を参照してください。\
`pqc-scan --help` または `pqc-scan --version` で導入を確認できます。\
コマンドが見つからない場合は、`~/.cargo/bin` が `PATH` に含まれているか確認してください。

### 2. スキャンする

上でインストールした `pqc-scan` を使います。\
次のパスを自分の環境に合わせて置き換えてください。

- `/path/to/your-product`：調べたいプロジェクトのフォルダ
- `/path/to/reports/product-scan`：レポートの保存先。<br>
  スキャン対象の外に新しいフォルダを指定します

スキャンは以下のコマンドで実行します。

```bash
pqc-scan scan /path/to/your-product --format all --out-dir /path/to/reports/product-scan
```

なお、HTML・Markdownを日本語で出力する場合は、コマンドに `--lang ja` を加えます。

### 3. レポートを開く

指定した保存先にある `report.html` をブラウザで開き、検出結果を確認します。\
HTMLを別の場所に移して読む場合は、`report.rules.html` も一緒に保管してください。\
テキストで閲覧・共有する場合は `report.md` を使えます。

出力形式や対象・保存先の詳しい指定方法は[スキャン手順](docs/user/SCANNING.ja.md)、
結果の意味は[結果の読み方](docs/user/REPORTS.ja.md)を参照してください。\
ブラウザでフォルダを選んでスキャンする場合は、次の手順へ進みます。

<a id="web-scan"></a>

## ブラウザでスキャンする

ソースからインストールした場合は、次のコマンドで簡易Webサーバーを起動します。\
バイナリ版の起動例は[インストールガイド](docs/user/DISTRIBUTION.ja.md#ブラウザで使う)を参照してください。

```bash
pqc-scan serve --root /path/to/projects
```

1. 既定のブラウザでトップ画面が開きます。<br>
   開かない場合は、ターミナルに表示された `http://127.0.0.1:8787/<session>/` のURLをブラウザにコピーして開いてください。
2. `--root` 内の一覧やチェックボックスで対象フォルダを選びます。<br>
   macOS・Linux でグラフも出力する場合は、「スキャン設定」の「PQC移行影響グラフを生成」（既定はオフ）をオンにします。<br>
   **選択したフォルダをスキャン**を押します。<br>
   ダブルクリックで開き、「戻る」「進む」や一覧上のパスで階層を移動できます。<br>
   指定したルートの外へは移動できず、シンボリックリンクも表示しません。
3. 対象フォルダを選択した順にスキャンします。<br>
   結果はフォルダごとに残ります。<br>
   複数の場合は結果一覧の各フォルダから、そのフォルダのスキャンレポートを開くか、利用できる場合は移行の確認へ進めます。<br>
   ブラウザで戻ると、別のフォルダもスキャンできます。
4. 終了するときは、コマンドを実行したターミナルで **Ctrl+C** を押し、サーバーを停止します。<br>
   レポートはターミナルに表示された `pqc-scan-web-*` ディレクトリに残ります。<br>
   オフラインで読む場合は `report.html` と `report.rules.html` を一緒に保管してください。グラフを生成した場合は `crypto-graph.html` も同じ場所に置くと、スキャンレポートから開けます。

サーバーは `127.0.0.1` だけで待ち受け、CLIと同じ静的スキャンを実行します。\
スキャンはサーバーを起動した環境内で完結し、ソースコードやレポートを外部サービスに送信しません。\
詳しい制約やオプションは[ローカルWebスキャン](docs/user/SCANNING.ja.md#ローカルwebスキャン)を参照してください。

<a id="report-preview"></a>

## レポートの画面

スキャンのHTMLレポートでは、重大度の分布、ルールごとの一覧、検索・絞り込み、検出件数付きのファイルツリーを表示します。\
検出結果を展開すると、検出箇所、根拠となるコード、推奨する確認事項が表示されます。ルールの意味は解説ページで確認できます。\
日本語・英語の切り替え、ライト・ダーク表示、閲覧環境のタイムゾーンでの時刻表示もオフラインで利用できます。

Keycloak、Kubernetes、OpenSSLの各プロジェクトから、以下のファイルを選び、v0.6.1でスキャンした例です。\
検出箇所と前後のソースコードを開いています。\
件数は対象ファイル内の検出件数です。\
OpenSSLの例には、解析を完了できていない箇所があります。

### Keycloak

`KeyUtils.java`のRSA鍵処理（70行目）を開いた例です。

![Keycloakの検出箇所とソースコードを表示したライトモード](docs/images/v0.6/v061-oss-keycloak-light-ja.jpg)

<details>
<summary>ダークモードを見る</summary>

![Keycloakの検出箇所とソースコードを表示したダークモード](docs/images/v0.6/v061-oss-keycloak-dark-ja.jpg)

</details>

### Kubernetes

`pki_helpers.go`のRSA鍵生成（597行目）を開いた例です。

![Kubernetesの検出箇所とソースコードを表示したライトモード](docs/images/v0.6/v061-oss-kubernetes-light-ja.jpg)

<details>
<summary>ダークモードを見る</summary>

![Kubernetesの検出箇所とソースコードを表示したダークモード](docs/images/v0.6/v061-oss-kubernetes-dark-ja.jpg)

</details>

### OpenSSL

`rsa_gen.c`のRSA鍵生成APIの定義（42行目）を開いた例です。

![OpenSSLの検出箇所とソースコードを表示したライトモード](docs/images/v0.6/v061-oss-openssl-light-ja.jpg)

<details>
<summary>ダークモードを見る</summary>

![OpenSSLの検出箇所とソースコードを表示したダークモード](docs/images/v0.6/v061-oss-openssl-dark-ja.jpg)

</details>

<a id="results"></a>

## 結果を確認する

`report.html` をブラウザで開き、次の順に確認します。

1. 「検査範囲と完了状況」で、どこまで検査できたか、追加の確認が必要なファイルがあるかを確かめます。
2. 検出結果を開き、ファイル位置、周辺のコード、推奨する確認事項を読みます。<br>
   実際の用途を調べたうえで、修正が必要かどうかを判断してください。
3. 同じ種類の結果が多ければ、検索・絞り込みを使います。<br>
   検出したルールの意味は、レポート内のルール解説で確認できます。

CLIで `--format all` を指定すると、次のファイルを保存します。

| ファイル | 用途 |
|---|---|
| `report.html` | ブラウザで検出結果と検査状況を確認する |
| `report.rules.html` | 検出したルールの解説を読む。<br>`report.html` と一緒に保管する |
| `report.md` | 検査状況と検出結果をテキストで確認・共有する |
| `report.json` | 検出結果を他のツールで扱う |
| `report.sarif` | SARIF対応ツールへ検出結果を渡す |
| `cbom.json` | 暗号利用の検出結果を一覧で確認する |
| `dependency-sbom.json` | ソフトウェアの依存関係を一覧で確認する |
| `scan.knowledge.v2.json` | 使用した暗号知識ベースの版・出典と、出力ファイルのハッシュを保存する |

HTML・Markdownは、同じ箇所の同等な検出を1件にまとめ、より具体的に一致したルールを残します。\
検査対象の件数はファイル数です。

詳しい棚卸し・評価・診断の追加、CycloneDX 1.7出力（`--cyclonedx-17`）、棚卸しの比較（`diff`）は
[結果の読み方](docs/user/REPORTS.ja.md)を参照してください。

テストコードはデフォルトでスキャン対象となります。\
`--exclude-tests` や画面の「テストコードを除外」、独自の除外パスを
指定する `.pqcignore` の使い方は、[スキャン手順](docs/user/SCANNING.ja.md#テストコードを除外する)で説明しています。

<a id="migration-review"></a>

## 移行確認機能を使う

スキャンで見つかった暗号の用途・利用状況を入力すると、PQCへの移行に向けた「やること」と
「次に進める条件」を確認できます。\
ソースからインストールした場合は、次のコマンドで起動します。

```bash
pqc-scan serve --migration --root /path/to/projects
```

1. 開いた画面で対象フォルダを選び、スキャンします。<br>
   結果の「移行の確認へ進む」を押してください。<br>
   複数フォルダや履歴では、対象名を確認して選びます。<br>
   「スキャンレポートを開く ↗」では元の検出結果を確認できます。
2. 暗号の用途・利用状況を入力し、「確認事項を作成」を押します。
3. 移行確認で評価日時と日程を確かめ、早急な調査項目から読みます。<br>
   各判断の「やること」と
   「次に進める条件」を確認し、「検出箇所を見る」で根拠を調べてください。

「評価する時点」は、通常は「作成時の現在時刻」のまま使います。\
過去の状況を確認する場合は「日時を指定」を選びます。\
申告日時が評価日時より後の場合は、その申告が今回の評価に使われない旨を画面に表示します。

保存する内容に応じて、操作を選びます。

| 操作 | 保存する内容 |
|---|---|
| レポートを保存（HTML） | 後から閲覧するための移行確認レポート |
| 入力内容を保存（JSON） | 用途・利用状況など、再評価に使う入力内容 |
| 評価データを保存 | 全件の評価結果。<br>再評価用の入力JSONとは別のファイルです。 |
| 暗号知識ベースの版と出典を保存 | 評価の根拠を残す `scan.knowledge.v2.json` |

「入力内容を保存（JSON）」を押すとダウンロードの状況を表示します。\
保存開始のメッセージが表示されたら、ブラウザの保存先で `migration-context.json` を確認してください。\
保存できなかった場合は画面の案内に従い、現在の結果からもう一度操作します。

操作は[画面付きの8ステップ](docs/user/SCANNING.ja.md#web-migration-walkthrough)、判断の意味は[移行確認の読み方](docs/user/REPORTS.ja.md#saved-assessment)で説明しています。\
保存した入力の使い方は、[入力と再評価](docs/user/SCANNING.ja.md#移行情報の任意入力と再評価)と[保存済み入力と申告](docs/user/SAVED-EVIDENCE.ja.md)を参照してください。

同じ修正箇所を使う業務処理を別々に確認するには、[暗号利用の登録と比較](docs/user/SAVED-EVIDENCE.ja.md#業務処理ごとに暗号利用を確認する)で `assess --use-context` を使います。

暗号方式の変更候補を調べるには、`scan --inventory-json --crypto-graph` で[PQC移行影響グラフ](docs/user/REPORTS.ja.md#crypto-graph)を出力します。スキャンレポートから方式を選び、指定箇所と、変更後の動作を確認する呼び出し元を別々に調べられます。方式が分からない場合はライブラリや暗号 API から調査できます。移行の要否や本番での利用状況は別途確認してください。

「方式群から調べる」で RSA などを選ぶと、操作・用途、根拠、テストの区分でファイルを絞り込み、該当箇所を CSV に保存できます。方式ごとに、知識ベースで確認できた量子計算の影響と移行先候補を表示します。

<a id="endpoint-probing"></a>

## TLS・SSH接続先を診断する

接続先の診断機能（`probe`）は、許可された接続先と通信し、TLS・SSHで使われる暗号方式を確認します。

### 1. 診断コマンドを用意する

バイナリ版を使う場合は、[インストールガイド](docs/user/DISTRIBUTION.ja.md)から `network` 版を選びます。\
以下の `pqc-scan` は、展開先の `bin/pqc-scan` のパスに置き換えてください。

ソースからインストールする場合は、リポジトリのルートで次を実行します。

```bash
cargo install --locked --path crates/pqc_scan_cli --features probe-tls,probe-ssh,probe-ssh-kex
```

### 2. 許可された接続先を診断する

`service.example` とポート番号を、管理者から検査の許可を得た接続先に置き換えます。\
レポートの保存先には、診断ごとに新しいフォルダを指定してください。

TLSの接続を確立し、選ばれたバージョン・暗号方式と公開証明書を確認します。

```bash
pqc-scan probe tls service.example --port 443 --lang ja --out-dir /path/to/reports/tls
```

SSHサーバーが利用可能として知らせる暗号方式を調べます。\
このコマンドでは鍵交換やログインは行いません。

```bash
pqc-scan probe ssh service.example --port 22 --lang ja --out-dir /path/to/reports/ssh
```

SSHのML-KEM768＋X25519ハイブリッド鍵交換を確認する場合は、信頼済みのEd25519ホスト公開鍵を指定します。\
公開鍵は管理者などから別の信頼できる経路で入手してください。\
秘密鍵は指定しません。

```bash
pqc-scan probe ssh-kex service.example --port 22 --host-key-file /path/to/trusted-host.pub --lang ja --out-dir /path/to/reports/ssh-kex
```

`ssh-kex` はホスト公開鍵と鍵交換を確認して切断し、ユーザー認証・ログインは行いません。

### 3. レポートを開く

指定した保存先の `report.html` で、結果と失敗・未完了の理由を確認します。\
テキストで読む場合は `report.md`、他のツールで扱う場合は同じフォルダのJSONを使います。

TLSは証明書と接続先の名前を検証します。\
`probe ssh` の結果は未認証の提示情報です。\
いずれも、サーバー全体の安全性やPQC移行完了を保証するものではありません。\
社内・ローカルの接続先を許可する方法、公開CAの指定、対応方式と診断の上限は
[TLS・SSH診断ガイド](docs/user/PROBING.ja.md)を参照してください。

2026年12月4日に実施した、クラウド事業者の公式公開サイト10件へのTLS確認は、[対象と結果](docs/user/PROBING.ja.md#cloud-tls-observations)を参照してください。

<a id="guides"></a>

## 利用ガイド

| ガイド | 確認できること |
|---|---|
| [インストールとローカル配布物](docs/user/DISTRIBUTION.ja.md) | バイナリ版・ソースからの導入、更新、以前のバージョンに戻す方法 |
| [リポジトリのスキャン方法](docs/user/SCANNING.ja.md) | 対象フォルダの選択、スキャンの実行、保存先の指定、検査できなかった箇所の確認 |
| [結果の読み方](docs/user/REPORTS.ja.md) | 検出結果と移行判断の読み方、出力ファイルの使い分け |
| [対応する入力と検査範囲](docs/user/COVERAGE.ja.md) | 対応する言語・ファイル、検査対象から外れるもの、レポートを共有する際の注意点 |
| [保存済み入力と申告](docs/user/SAVED-EVIDENCE.ja.md) | 用途・利用状況の入力を保存・再利用する方法、有効期限の設定、保存した検出結果の再評価 |
| [TLS・SSH接続先の診断](docs/user/PROBING.ja.md) | `network` 版を使い、許可された接続先をTLS・SSHで調べる方法 |
| [暗号知識の選択と保存](docs/user/KNOWLEDGE.ja.md) | 暗号知識ベースを確認・選択・更新し、評価の再現に必要な情報を保管する |


<a id="limits"></a>

## 制約と秘密情報の扱い

### 検出結果を判断するとき

検出結果は、暗号方式への参照や確認が必要な箇所を示します。\
実行時に利用されていることを示す証拠ではありません。\
誤検出や見逃しもあるため、見つかった箇所の用途を確かめてから対応を決めてください。\
検出件数が0件でも、安全性やPQCへの移行完了を保証するものではありません。

成果物のスキャンでは、接続先との通信や依存関係のインストール、証明書の信頼チェーンの検証は行いません。\
接続先の診断には、上記の `probe` を明示的に実行します。

### スキャン対象を選ぶとき

既知の秘密鍵名・形式と鍵ストアは、スキャン対象を拡張しても読み込み前に除外します。\
それ以外の選択された通常ファイルを、指定したサイズ上限内で読み取ります。\
Gitのignore設定、除外ディレクトリ、既知のバイナリ形式なども検査範囲から外れます。\
用途を識別できない名前や埋め込まれた秘密情報は読み込まれる場合があります。\
詳しくは[秘密鍵ファイルの除外と制約](docs/user/SCANNING.ja.md#secret-files)を参照してください。\
解析が途中で止まった場合も、読み取れた部分の検出結果は残します。\
検査できなかった箇所はレポートの「検査範囲と完了状況」で確認してください。

対応する言語・ファイルと上限は[対応する入力と検査範囲](docs/user/COVERAGE.ja.md)、
未完了の理由の調べ方は[検査状態の読み方](docs/user/SCANNING.ja.md#diagnostics)で説明しています。

### レポートを共有するとき

対応する秘密鍵・認証情報の構文はマスクしますが、すべての秘密情報を検出する機能ではありません。\
未知・難読化された内容や、パス・識別子に含まれる情報が残る場合があります。\
共有前にレポートの内容を確認し、[秘密情報の扱いと除外範囲](docs/user/COVERAGE.ja.md#privacy)も参照してください。

<a id="license"></a>

## ライセンス

[MIT](LICENSE)
同梱する依存パッケージにはそれぞれのライセンスが適用されます。\
配布物の `DEPENDENCY-LICENSES.json` と `licenses/` を参照してください。
