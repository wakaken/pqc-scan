# ユビキタス言語・ドメイン用語集

[English](glossary.md)

要求仕様では以下の用語を使います。コード上の名称は現行実装での表現です。関連概念を手掛かりに[ドメインモデル](domain-model.ja.md)と[ルール一覧](domain-rules.ja.md)を参照できます。

| 日本語名 | 英語名・コード上の名称 | 定義 | 関連概念 |
|---|---|---|---|
| 静的検査 | Inspection · `ScanDocument` （結果） | 対象範囲を定めてローカルの入力を1回検査すること | 選択ファイル、検査状況、棚卸し結果 |
| 検査範囲 | Inspection scope · `InspectionScope` | 検査対象を決めるルートと選択方針 | ファイル選択、検査状況 |
| 選択ファイル | Selected file · `selected_files` | 検査用に読み込む前の段階で、検査対象に選ばれたファイル | 検査範囲、ファイル検査区分 |
| 除外 | Exclusion · `excluded_enumerated_files` | 列挙されたファイルを方針に従って対象から外すこと。列挙されなかったファイルの総数は数えられない | 検査範囲、ファイル選択 |
| 検出器の結果 | Detector outcome · `DetectorOutcome` | 検出器が返す状態と得られた根拠。エラーで結果を返せない場合もある | 検出、観測 |
| ファイル検査区分 | File disposition · `FileDisposition` | 選択ファイルごとに1つ決まる最終的な区分 | 検出器の結果、検査状況 |
| 検査状況 | Coverage · `CoverageSummary` | 検査範囲内の件数と全体の検査状態 | ファイル検査区分、診断情報 |
| 検査状態 | Inspection status · `InspectionStatus` | 範囲内で完了、部分成功、失敗、不明のいずれか | 検査状況、終了条件 |
| 診断情報 | Diagnostic · `ScanDiagnostic` | 検査に制限が生じた理由と処理段階を、機密を含めずに示す情報 | 検査状況 |
| 検出ルール | Detection rule · `Rule` | 分類、リスク分類、信頼度、重大度を伴う照合条件 | 検出、暗号知識 |
| 検出 | Detection · `Detection` | 正規化する前の、ある位置でのルールへの一致 | 検出ルール、検出根拠 |
| 検出根拠 | Evidence · `Evidence` / `SafeEvidence` | 検出や観測の裏付け。検出結果と棚卸し結果では記録できる項目が異なる | 検出、観測 |
| 検出結果 | Finding · `Finding` | レビューやしきい値判定に使う正規化済みの記録 | 検出、推奨対応 |
| リスク分類 | Risk · `Risk` | ルールが定める懸念の種類 | 検出ルール、検出結果 |
| 信頼度 | Confidence · `confidence` | 重大度の調整に使う、ルールに設定された目安 | 検出ルール、重大度 |
| 重大度 | Severity · `Severity` | 検出結果に付く、info から critical までの順序付きの段階 | 検出結果、しきい値 |
| 推奨対応 | Recommendation · `RecommendedAction` | 検出結果に付随する対応の指針 | 検出結果、暗号知識 |
| 暗号資産・検出根拠レポート | Inventory · `NativeScan` | 1回の実行で得た資産、観測、対応関係をまとめた任意の棚卸し結果 | 検出結果との対応、棚卸し比較 |
| 観測 | Observation · `Observation` | 対象、確からしさ、利用状況を観測方法ごとに記録したもの | 暗号資産、出現箇所の照合キー |
| 観測の確からしさ | Assurance · `assurance` | その観測方法でどこまで裏付けられるかを示す情報 | 観測、制約 |
| 暗号資産 | Asset · `CryptoAsset` | 棚卸し結果の中で識別されるアルゴリズム、公開鍵、証明書などの記録 | 識別根拠、資産間の関連 |
| アルゴリズム仕様 | Algorithm specification · `AlgorithmSpec` | 識別子、用途、パラメーターに関する情報 | 暗号資産、技術的な事実 |
| 証明書 | Certificate · `certificate` | 公開証明書の DER バイト列を基に識別する資産 | 主体の公開鍵、署名アルゴリズム |
| 公開鍵 | Public key · `public_key` | 公開情報の SubjectPublicKeyInfo（SPKI）を基に識別する鍵 | 証明書、鍵のアルゴリズム |
| 依存関係の根拠 | Dependency facts · `DependencyFacts` | 宣言、ロックファイルに記録された解決結果、外部から提供されたバージョン情報とその出所 | 暗号資産、観測 |
| 検出結果との対応 | Association · `LegacyAssociation` | 検出結果の配列位置と観測 ID を結ぶ記録 | 検出結果、棚卸し結果 |
| リポジトリ識別範囲 | Repository scope · `repository_scope` | 実行間の照合に使う、機密を含まない明示的なプロジェクト名 | 出現箇所の照合キー、棚卸し比較 |
| 出現箇所の照合キー | Occurrence key · `occurrence_key` | 異なる実行で得た照合可能な観測を比較するための任意のキー | リポジトリ識別範囲、差分 |
| 棚卸し比較 | Comparison · `DiffReport` | 報告された資産と出現箇所の差分に加え、比較条件の変化と限界を示す結果 | 棚卸し結果、差分 |
| 差分 | Change · `RecordChange` | 変更前後の ID、照合状態、その理由を示す記録 | 棚卸し比較 |
| 暗号知識 | Knowledge snapshot · `KnowledgeSnapshot` | 定義と指針を収録し、版を特定して選択したオフラインの知識パッケージ | 検出ルール、評価 |
| スキャン時の助言評価 | Scan policy assessment · `policy::AssessmentReport` | 選択した評価プロファイルで棚卸し結果を評価し、別途出力するもの | 棚卸し結果、評価方針の前提情報 |
| エンドポイント観測 | Probe attempt · `ProbeCommand` （要求） | TLS、SSH の提示内容、SSH 鍵交換のいずれかを明示的に観測する試行 | 保存済み証拠 |
| 保存済み証拠 | Saved evidence · `SavedEvidence` | 選択した1つの入力を検証し、識別情報とともに扱えるようにしたもの | 評価対象、入力のダイジェスト |
| 評価対象 | Target · `migration::Target` | 1つの保存済み入力の中で移行を検討する単位 | 技術的な事実、移行判断 |
| 移行評価の前提情報 | Migration context · `MigrationContext` | 適用範囲を指定した利用者の申告と、対象への関連付け | 評価対象、申告 |
| 申告 | Claim · `ResolvedClaim` | 適用範囲を解決した後の回答と、その出所や評価時点での有効性 | 移行評価の前提情報、移行判断 |
| 移行評価 | Migration assessment · `MigrationAssessment` | 保存済み証拠と任意の申告を基に、特定の時点で行う評価 | 暗号知識、移行判断 |
| 移行判断 | Decision · `migration::Decision` | 対象ごとの結論と、その理由、不足情報、次の行動 | 評価対象、移行候補 |
| 緊急度 | Urgency · `Urgency` | 検討や移行をどの程度急ぐかを示す指標 | 移行判断 |
| 情報の充足状況 | Information · `Information` | 入力が十分か、不足しているか、矛盾しているかの区分 | 申告、移行判断 |
| 移行準備状況 | Readiness · `Readiness` | 適用される前提条件から判断した対応状況 | 申告、移行候補 |
| 移行候補 | Candidate · `Candidate` | 用途に応じた選択肢。採用には検証が必要 | 前提条件、次の行動 |
| 次の行動 | Action · `migration::Action` | 移行判断に応じた次の対応と、関係する阻害要因 | 移行判断、移行候補 |

## 文脈によって意味が変わる用語

- **スキャン済み（scanned）**。`ScanSummary.scanned_files` は選択件数を表します。読み込めた数を示すには読み込み成功件数を使います。「完了」と書くときは、検出器単位か検査範囲全体かを明示します。
- **native と inventory**。同じ内部記録を指すことがあります。現行の利用者向けファイルには inventory を使います。従来の配列形式の CBOM と CycloneDX 形式の CBOM は別々の出力です。
- **範囲（scope）**。検査対象を選ぶ範囲、同一リポジトリの実行間で照合に使う識別範囲、申告が適用されるシステムや評価対象の範囲のどれかを明示します。
- **対象（target）**。ファイル内の位置（`NativeTarget`）、ネットワークの接続先、移行評価の単位、希望する移行先の構成（`migration_target`）を区別します。
- **評価（assessment）**。`scan.assessment.v2.json` はスキャン時の助言評価、`migration.assessment.v2.json` は保存済み証拠の移行評価です。検出結果に付く推奨対応と、移行判断に基づく次の行動も区別します。
- **不明（unknown）**。検査状態の不明、照合の未解決、暗号知識の不足、移行準備状況の不明は、それぞれ独立しています。利用者が明示的に「不明」と答えたこと自体が、未回答とは異なる意味を持つ場合があります。
