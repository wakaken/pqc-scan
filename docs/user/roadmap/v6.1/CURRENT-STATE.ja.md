# v0.6.1修正・移行ガイダンス：developの調査結果

## 2026-12-08 タスク102の統合受入

タスク102は、101の最終ソースで全RG01〜RG30と15系統21ケースを検証しました。\
同一実行ファイルでKBだけを更新する比較、安全性・互換性の統合検証、091で固定した資源比較は、実装の正しさ・テストの妥当性の独立評価に合格しています。\
既存のテスト・任意機能・英日ブラウザー証跡は、ソース・入力・実行ファイルとの一致を確認した範囲で再利用しました。\
今回追加した表示文字列の安全性確認、計測値、個別に説明した差分と最終照合は、[結果](../../../../tasks/102/RESULTS.md)と[独立評価](../../../../tasks/102/REVIEW.md)に記録しています。

完了状態の正本は[タスク102](../../../../tasks/102/task.yaml)です。\
以下の過去の日付の登録・状態記録は、その時点の履歴として保持しています。\
この結果は、リリースの公開、利用者環境での対応、本番配備、未測定のOSS全般の品質を確認したものではありません。\
保留中の作業も再開していません。

## 調査基準と証跡の範囲

調査基準はdevelopの`6f993143747397ae0b39c649c007e07e2b7b0fb6`です。
2026-12-06に、文書作成前の変更がない作業ツリーで、以下の実装と件数を確認しました。
今回の登録は文書とタスク定義だけです。v0.6.1の機能実装、参考例の実行、製品ビルド、コーパスのスキャン、ブラウザでの受入確認は行っていません。
保存先は指定された`docs/user/roadmap/v6.1/`、製品の対象版は**v0.6.1**です。この文書は実装計画であり、公開済みの対応状況を表すものではありません。

## 既存の処理と拡張箇所

表のパスはリポジトリ直下を基準とします。

| 対象 | 現在の処理 | 不足する機能 |
| --- | --- | --- |
| `crates/pqc_scan_core/src/recommendation.rs` | 言語・ランタイムの手掛かり、リポジトリ全体の依存情報、上限付きのmanifest読み取り | 最初に見つかった版を全体へ使わず、所属プロジェクトの宣言・ライブラリ版・競合を扱う処理 |
| `crates/pqc_scan_core/src/recommendation/knowledge.rs` | 有限の前提情報から選択したKBを照会し、Applicableだけを適用。orderとレコードIDで整列し、外部action IDで重複を除去 | 箇所固有のAPI・用途・設定の前提情報と、ソース情報の不足とは別の条件付き案内 |
| `crates/pqc_scan_core/src/model.rs` | 公開RecommendedActionに理由・手順・参照・CodeExample配列。CodeExampleは言語と変更前後、SourceSnippetは行番号と強調情報を保持 | 公開型の構築方法を変えずに適用状態・前提条件・注意事項・検証方法を表示する補足 |
| `crates/pqc_scan_core/src/knowledge/presentation.rs` | Messageからactionへ変換し、選択したKBと正確なペイロードに対応する英日版を取得 | 選択したレシピとactionに結び付いた補足情報 |
| `crates/pqc_scan_core/src/pipeline.rs` | 推奨付与前にFindingとIDを正規化。snippetを付与し、公開ソースラベルと秘密保護の文脈を関連付け | ID入力を変えず、別の観測を借用せずに、推薦コンテキストを推奨処理へ渡す接続 |
| `crates/pqc_scan_knowledge/src/` | 不変スナップショット、有限条件、承認・日付付き照会、既存レコード、manifest、参照追跡 | 修正案内の予約項目、Capabilityの直接参照、採用・fixture検証の規約 |
| `crates/pqc_scan_report/src/compact.rs` | 英日共通のHTML・Markdown描画で検出ソース、推奨、変更前後を表示 | 適用状態、比較・コピー操作、検出箇所から参考例への移動 |
| `crates/pqc_scan_report/src/grouping.rs` | actionの全直列化ペイロードの共通部分だけを集約 | 補足情報と翻訳の識別も含む同一性の判定 |
| `crates/pqc_scan_report/src/json_report.rs` | 既存スキャン結果、action、例、snippetを直列化 | ScanDocumentからの任意のremediation投影 |
| `crates/pqc_scan_report/src/sarif_report.rs` | Findingのmessageと、最大4件のactionタイトルをpropertiesへ出力 | fixesを使わずに箇所固有の案内全体を出力 |

`recommendation/languages.rs`は現在存在しません。過去の言語別案内はKBへ移っており、Rustに並行する知識テーブルを復活させません。
source factsやライブラリ・設定の参照は既にありますが、推薦条件には一様に接続されていません。表示用の公開ラベルだけでは、呼び出せるAPI、配備されたprovider、実効設定を確認できません。

## manifestに対応する知識の件数

データ版は`0.6.0`、スキーマ版は`1`、評価カタログ版は`2.0.0`、基準日は`2026-12-02`、宣言ファイルは110件です。
manifestが選択したcuratedファイルのレコードは3,256件で、すべてverifiedです。

| 種別 | 件数 |
| --- | ---: |
| Algorithm | 175 |
| Detection | 1,612 |
| Assessment | 385 |
| Capability | 254 |
| Migration | 60 |
| Recommendation | 131 |
| Message | 372 |
| Source | 267 |

これはcuratedレコードの件数です。取り込んだ全識別子の数や、動作検証済みの修正例の数ではありません。レコードの承認だけで、v0.6.1で提案する環境の参考例が動作したことにはなりません。

254件のCapabilityは、OpenJDK、Bouncy Castle Java、Node crypto・WebCrypto、Go、rustls、OpenSSL、pyca cryptography、.NET、PHP sodium、Ruby OpenSSLを対象に、操作・版・provider・backend・buildなどの条件を記録しています。
現在の版情報は、数値の宣言、未解決の制約、欠落を区別します。宣言があることだけでは、インストール済み環境の対応を確認できません。

## 既存の変更前後の参考例

`knowledge/curated/messages/recommendations.yml`に、参考例の項目を含むMessageが英日合計12件あります。6バリアントの英日ペアで、外部action IDは3種類です。

| 英語Messageレコード | 外部action ID | v0.6.1での扱い |
| --- | --- | --- |
| `action:legacy-advice-10-en` | `java.bouncycastle-pqc` | BC署名の断片。正確なAPIとfixtureを検証し、選択条件を狭めてから採用 |
| `action:legacy-advice-11-en` | `java.jca-ml-dsa-ml-kem` | JCA署名の断片。新しい鍵の扱いと署名・検証の用途を確認 |
| `action:legacy-advice-18-en`、`action:legacy-advice-19-en` | `node.webcrypto.pqc` | JavaScriptのJWT擬似コード。動作するAPI例として採用しない |
| `action:legacy-advice-20-en`、`action:legacy-advice-21-en` | `node.webcrypto.pqc` | TypeScriptのJWT擬似コード。動作するAPI例として採用しない |

JWTの4バリアントは、相互運用できるJWTやNode・WebCrypto APIではなく、仮の処理であることを明記しています。過去に存在したことを理由に、v0.6.1の具体例へ残しません。過去の記録・証跡を保存し、既存のレビュー付き更新手順で有効な案内を修正します。

Messageが表現できる例は文字列項目の1組です。RecommendedActionが配列を持っていても、適用条件の異なる例はMessageを分け、新しい例生成エンジンを作りません。

## 互換性と品質証跡

現在の選択には、ルール・カテゴリ・リスク・参照種別、言語、scope、依存のecosystem・名前、上限付きの公開ラベルを使います。正確な方式ID、操作、API、ライブラリ、設定形式による一致は一様には判定していません。
前提条件が不明な推奨は適用せず、後続の推奨を止めません。既存のterminal規則には表示テキスト向けの抑止と特定の旧ルール向けの停止があります。条件付き案内の追加でも、この性質を維持します。

既存の承認・出典・互換性の契約は、[v0.6設計](../../../roadmap/v0.6/KB-DESIGN.ja.md)、[知識の編集手順](../../../../knowledge/README.md)、[タスク088の結果](../../../../tasks/088/RESULTS.md)にあります。
[OSS結果](../../../quality/oss-corpus/README.ja.md)は主評価27件・比較8件を対象とし、Partialの検査や版固有の観測を含みます。タスク088には、その後のv0.6ソースに結び付いた比較と限界が記録されています。
優先順位には、適用可能なソースラベル、APIの不足、設定の対応範囲を使います。異なるソース版の過去件数を混ぜず、参照を実行時利用と扱わず、件数から適合率・再現率を推定しません。停止中の性能研究も再開しません。

## 必要な変更

1. 信頼できる検出箇所と、所属プロジェクトの宣言を推奨へ関連付けます。
2. ソース・APIの一致と配備環境の前提条件を分け、matched・conditional・strategyを正確に出力します。
3. 必須12系統の例を承認・動作検証し、その他の候補にも移行方針を用意します。
4. 既存のレポート経路へ案内を接続し、ID、機械出力、秘密保護、集約、英日表示を維持します。
5. 同一バイナリでのデータ更新と最終ソースの互換性を、ロードマップの証跡で確認します。
