# インストールと配布物

[English](DISTRIBUTION.md) · [README](https://github.com/wakaken/pqc-scan/blob/develop/README.ja.md)

macOS Apple Silicon（`aarch64-apple-darwin`）向けの導入方法を説明します。\
バージョンごとの変更点は[v0.6.1のリリースノート](../releases/v0.6.1.ja.md)を参照してください。

<a id="release-status"></a>

## 配布物を選ぶ

[GitHub Releases](https://github.com/wakaken/pqc-scan/releases)で、利用するバージョンと構成を選びます。\
配布物が公開されているかどうかは、リリースページで確認してください。\
GitHub Actionsの成果物は、公開済みのリリースとは別のものです。

配布用の圧縮ファイル（`.tar.gz`）には、実行ファイル・ルール・利用ガイドなどをまとめています。

| 構成 | ファイル名 | 使える機能 |
|---|---|---|
| `static` | `pqc-scan-0.6.1-aarch64-apple-darwin-static.tar.gz` | ローカルスキャン、ローカルWeb画面、移行確認 |
| `network` | `pqc-scan-0.6.1-aarch64-apple-darwin-network.tar.gz` | `static` 版の全機能に加え、指定したTLS・SSH接続先の診断 |

同じリリースページの **Assets** から、圧縮ファイルと対応する `.sha256` ファイルをダウンロードしてください。\
`.sha256` は、圧縮ファイルの破損を確認するためのファイルです。\
圧縮ファイル名の末尾に `.sha256` を付けた名前で、別に配布しています。

例：`static`版では、次の2ファイルを取得します。

- `pqc-scan-0.6.1-aarch64-apple-darwin-static.tar.gz`
- `pqc-scan-0.6.1-aarch64-apple-darwin-static.tar.gz.sha256`

TLS・SSH接続先を診断する場合は、[診断ガイド](PROBING.ja.md)に沿って実行してください。\
他のOS・CPU向けバイナリとcrates.ioからの導入は対象外です。

<a id="アーカイブから導入する"></a>

## 圧縮ファイルから導入する

1. 圧縮ファイルと `.sha256` を同じフォルダに保存します。
2. そのフォルダで `shasum -a 256 -c FILE.sha256` を実行します。<br>
   `FILE.sha256` はダウンロードしたファイル名に置き換え、照合が成功したことを確認します。
3. 新しい空のディレクトリを用意し、`tar -xzf FILE.tar.gz -C EMPTY_DIRECTORY` で展開します。<br>
   ファイル名と展開先を置き換えてください。
4. 展開先の `bin/pqc-scan` を直接使うか、PATHの通った場所へコピーします。<br>
   外部のルールや暗号知識ディレクトリは必須ではありません。<br>
   展開しただけではPATHは変更されません。

配布物には、ルール、ライセンス資料、利用ガイド、画面付き手順とリリースノートが含まれます。\
以下の `/absolute/path/to/bundle` は展開した配布物の最上位ディレクトリに置き換えてください。

```sh
/absolute/path/to/bundle/bin/pqc-scan rules list
/absolute/path/to/bundle/bin/pqc-scan scan /absolute/path/to/authorized/repository --format json --out-dir /absolute/path/outside/repository/reports
```

## v0.6配布物の暗号知識データ

v0.6の配布物には、バージョンを固定した暗号知識データ（`knowledge/`）も含まれます。\
マニフェストと独自の知識データに加え、CycloneDX Registryの原本、スキーマ、原本のライセンスを収録しています。\
実行ファイルにも内蔵しているため、外部のコピーは内容の確認、明示的な選択、過去の結果の再現に使います。

`PROVENANCE.json` には、暗号知識ベースのバージョンと内容のハッシュを記録します。\
配布物の作成時に、収録したデータが実行ファイルに同梱された暗号知識ベースと一致し、公開用の検証に合格していることを確認します。

次のコマンドで、同梱の暗号知識ベースと展開したデータを確認できます。\
ネットワークへの接続は不要です。

```sh
/absolute/path/to/bundle/bin/pqc-scan kb info
/absolute/path/to/bundle/bin/pqc-scan kb validate /absolute/path/to/bundle/knowledge --publishable
```

必要なデータがすべて揃った別のローカル暗号知識ベースを使う場合は、スキャン時に `--kb-dir` を指定します。\
`--rules-dir` を省略すると、選んだKBの標準ルールを使います。\
編集用のルールファイルが必要な場合は、`kb export-rules` で書き出せます。

過去の結果を再現できるよう、以前の暗号知識ベースも保管してください。\
スキャン中に自動で取得・更新することはありません。

## ブラウザで使う

```sh
/absolute/path/to/bundle/bin/pqc-scan serve --root /absolute/path/to/projects
```

1. ターミナルに表示された完全なセッションURLを開きます。
2. 対象フォルダを選び、**選択したフォルダをスキャン**を押します。<br>
   通常モードでは、選択したフォルダが1つならスキャンレポートが自動で開きます。<br>
   複数の場合は、フォルダ名を付けた結果一覧を表示します。
3. 終了時はターミナルでCtrl+Cを押します。

移行確認も使う場合は、起動時に `--migration` を加えます。\
詳しい操作は[画面付きの8ステップ](SCANNING.ja.md#web-migration-walkthrough)を参照してください。

<a id="standalone-executable"></a>

## 実行ファイル1つで使う

更新後のv0.6.1配布物は、標準ルールと暗号知識ベースを内蔵しています。\
インストール後は `pqc-scan` だけをコピーして使えます。\
以前にダウンロードしたv0.6.1は、新しい配布物へ差し替えてください。\
バージョンとファイル名は同じですが、SHA256は変わります。\
圧縮ファイルと対応するチェックサムファイルを一緒にダウンロードしてください。

```sh
pqc-scan rules list
pqc-scan scan /absolute/path/to/authorized/repository --out-dir /absolute/path/outside/repository/reports
pqc-scan serve --root /absolute/path/to/projects
```

`--rules-dir` を省略すると、選択した暗号知識ベースの標準ルールを使います。\
作業ディレクトリの `rules/` は自動では読み込みません。\
独自ルールは `--rules-dir PATH`、別の完全な暗号知識パッケージは `--kb-dir PATH` で指定できます。\
明示した場所が不正な場合はエラーになり、内蔵データへは切り替わりません。

## ソースから導入する

リポジトリを取得し、その直下で次のコマンドを実行します。\
Rustは `rust-toolchain.toml` で指定されたバージョンを使ってください。\
導入後は、外部のルールや暗号知識ディレクトリを必要としません。

```sh
cargo install --locked --path crates/pqc_scan_cli
pqc-scan rules list
pqc-scan scan /absolute/path/to/authorized/repository --format all --out-dir /absolute/path/outside/repository/reports
```

ビルド時には依存パッケージの取得が必要になる場合があります。\
スキャン結果は対象リポジトリの外へ保存してください。

## v0.4で導入された移行確認機能を使う

| やりたいこと | 使う機能・参照先 |
|---|---|
| 用途・利用状況を入力し、やることと次に進める条件を確認する | `serve --migration`。[移行確認の読み方](REPORTS.ja.md#saved-assessment) |
| 保存済みの検出結果を再評価する | `context-template` で入力のひな形を作り、`assess` で評価。[保存済み入力の使い方](SAVED-EVIDENCE.ja.md) |


## 更新と差し戻し

1. 新しい配布物を別の空ディレクトリに展開します。<br>
   以前の実行ファイル・ルール・暗号知識ベースは、一組で残してください。<br>
   新旧の配布物を同じ場所に上書きして混在させないでください。<br>
   参考例の適用条件や出力形式など、[v0.6.1の互換性に関する注意](../releases/v0.6.1.ja.md#compatibility)も確認します。
2. 新しい実行ファイルで `--version`、`--help`、`rules list` を実行し、秘密情報を含まないフォルダをスキャンして動作を確認します。
3. 確認後に利用するパスを切り替え、比較用に設定とレポートを残します。
4. 差し戻す場合は、以前の配布物のパスを指定します。


## ライセンスと問い合わせ

同梱の `DEPENDENCY-LICENSES.json` と `licenses/` に依存パッケージのライセンス資料を収録しています。\
共有するレポートにはソース断片やパスが含まれるため、内容を確認してください。\
脆弱性の報告は[SECURITY.ja.md](https://github.com/wakaken/pqc-scan/blob/develop/SECURITY.ja.md)を参照してください。
