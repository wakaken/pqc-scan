# D · 現行のドメインモデル

[English](domain-model.md)

[システム関連図](system-context.ja.md)・[利用者の目的](use-cases.ja.md)・[用語集](glossary.ja.md)・[ルールと根拠](domain-rules.ja.md)・[具体例](object-models.ja.md)・[実装との対応表](implementation-mapping.ja.md)

各図は同じ製品を異なる観点から表しています。特記がない限り、多重度は1回の処理で確定した結果または1回の比較に含まれる関連の数です。水色の枠は各図の中心となる記録です。選択ファイル（SelectedFile）のように、集計後は件数だけが残る概念も図に含めています。こうした概念とコードの違いは[実装との対応表](implementation-mapping.ja.md)で確認できます。

| 領域 | 責務 | 必要な情報・機能 | この領域だけでは判断できないこと |
|---|---|---|---|
| 検査 | ファイルの選択、検出器の結果、検査状況の集計 | ローカルの選択方針、利用可能な読み込み機能 | 検出ゼロ件なら安全か |
| 検出結果の確認 | ルールとの一致、重大度、推奨対応 | ルール定義、保持した根拠 | 文字列に現れた技術が稼働環境で使われているか |
| 棚卸しと比較 | 資産の識別、観測との関連付け、実行間の照合 | 任意の棚卸し記録、比較時に明示する識別範囲 | 記録の消失が対策の完了を意味するか |
| エンドポイント観測 | 制限を設けた試行、提示内容や合意内容の記録 | 明示的な許可、プロトコルごとの信頼条件 | リポジトリの所有者 |
| 移行評価 | 評価対象、有効な申告、移行候補、移行判断 | 保存された事実、暗号知識、評価時点 | 対応済みという申告どおりに導入が成功したか |

ルールと暗号知識は複数の領域で利用します。終了コードの判定は CLI が担います。レポートは記録を用途に応じた形式で出力します。画面上で複数の記録をまとめても、各記録の識別方法は変わりません。

## 全体図と各領域のつながり

```mermaid
classDiagram
  direction TB
  class KnowledgeSnapshot["暗号知識"]
  class MigrationAssessment["移行評価"]
  class ProbeAttempt["エンドポイント観測"]
  class SavedEvidence["保存済み証拠"]
  class ScanPolicyAssessment["スキャン時の助言評価"]
  class Inventory["棚卸し結果"]
  class Inspection["静的検査"]
  Inspection "1" --> "0..1" Inventory : 生成
  Inventory "1" --> "0..1" ScanPolicyAssessment : 評価の根拠
  Inventory "0..1" --> "0..*" SavedEvidence : 入力
  ProbeAttempt "0..1" --> "0..*" SavedEvidence : 入力
  SavedEvidence "1" --> "0..*" MigrationAssessment : 評価の根拠
  KnowledgeSnapshot "1" <-- "0..*" MigrationAssessment : 参照
  KnowledgeSnapshot "1" <-- "0..*" ScanPolicyAssessment : 参照
  style Inventory fill:#e1f0fa,stroke:#346483,color:#102c43
  style SavedEvidence fill:#e1f0fa,stroke:#346483,color:#102c43
```

現行の CLI では、スキャン時に助言評価を1件依頼できます。得られた棚卸し結果はオフラインで何度でも再利用できます。保存済み証拠として1回に読み込むのは、棚卸し結果とエンドポイント観測記録の**どちらか一方だけ**です。再評価に使う暗号知識ベース（KB）は収集時と異なる版でも構いません。図の KB は各レポートの評価に使った版を表します。収集時の検出や解釈にも KB を使います（R16）。接続先と通信するのはエンドポイント観測を明示的に実行したときだけです（R17）。

## D1 · 検査と検出結果

```mermaid
classDiagram
  direction TB
  class Inspection["静的検査"] {
    scope
    selectionPolicy
  }
  class SelectedFile["選択ファイル"] {
    relativePath
    finalDisposition
  }
  class Detection["検出"] {
    ruleId
    location
  }
  class Coverage["検査状況"] {
    selectedCount
    failureCounts
    status
  }
  class DetectorOutcome["検出器の結果"] {
    method
    status
  }
  class Rule["検出ルール"] {
    ruleId
    risk
    confidence
    baseSeverity
  }
  class Finding["検出結果"] {
    findingId
    location
    evidence
    severity
  }
  Inspection "1" *-- "1" Coverage : 集計
  Inspection "1" *-- "0..*" SelectedFile : 選択
  SelectedFile "1" --> "0..*" DetectorOutcome : 取得
  SelectedFile "1" --> "0..*" Finding : 検出箇所
  DetectorOutcome "1" --> "0..*" Detection : 報告
  Rule "1" <-- "0..*" Finding : 参照
  style Coverage fill:#e1f0fa,stroke:#346483,color:#102c43
  style Finding fill:#e1f0fa,stroke:#346483,color:#102c43
```

選択ファイルの読み込みに失敗すると、検出器の結果は得られません。検出器は0件以上の検出を返しますが、結果を返せずエラーになることもあります。正規化ではルールの識別子、位置、一致した根拠を使います。複数の検出が1件の検出結果にまとまる場合があります。棚卸しを有効にすると、検出器の結果は D2 にも使われます。検査状況と検出結果の重大度は別々の終了条件に関わります（R01–R07）。処理を続行できないエラーが起きると、検査結果自体が得られない場合があります。

## D2 · 棚卸しと記録の照合

```mermaid
classDiagram
  direction TB
  class Inventory["棚卸し結果"] {
    runId
    repositoryScope
    identityScheme
  }
  class Observation["観測"] {
    observationId
    method
    assurance
    usage
    occurrenceKey
  }
  class Asset["暗号資産"] {
    assetId
    kind
    identityBasis
  }
  class Association["検出結果との対応"] {
    findingIndex
    findingId
  }
  class Comparison["棚卸し比較"] {
    repositoryScope
    drift
  }
  class Change["差分"] {
    status
    beforeIds
    afterIds
  }
  Inventory "2" <-- "0..*" Comparison : 変更前と変更後
  Comparison "1" *-- "0..*" Change : 記録
  Inventory "1" *-- "0..*" Association : 検出結果と関連付け
  Inventory "1" *-- "0..*" Observation : 保持
  Inventory "1" *-- "0..*" Asset : 記載
  Observation "0..*" <-- "0..*" Association : 参照
  Asset "0..*" <-- "0..*" Observation : 参照
  Asset "0..*" --> "0..*" Asset : 種類別の関連
  style Inventory fill:#e1f0fa,stroke:#346483,color:#102c43
  style Observation fill:#e1f0fa,stroke:#346483,color:#102c43
```

1回の検査から生成される棚卸し結果は最大1件です。作成時には D1 の検出結果の配列位置ごとに対応レコードを1件作ります。関連する観測がない場合も同様です。どの検出結果にも結び付かない観測もあります。図中の暗号資産は1つの棚卸し結果に含まれる記録で、別の棚卸し結果の資産と同一と判断できる場合があります。証明書は他の証明書と共有する公開鍵と、署名アルゴリズムを別々に参照できます。出現箇所の照合キーは任意です。比較では入力のバイト列が同じでも、変更前と変更後の2つの役割を区別します（R08–R11、R18）。

スキャン時の助言評価では、明示した評価方針と任意の前提情報に基づいて棚卸し結果を評価します。検出結果と棚卸し結果の内容は変わりません。棚卸し結果を保存すると D3 の入力にも使えます。

## D3 · 保存済み証拠の再評価

```mermaid
classDiagram
  direction TB
  class SavedEvidence["保存済み証拠"] {
    format
    digest
    collectionOutcome
  }
  class Target["評価対象"] {
    targetId
    technicalFacts
    limitations
  }
  class MigrationAssessment["移行評価"] {
    asOf
    knowledgeVersion
  }
  class Decision["移行判断"] {
    urgency
    information
    readiness
    action
  }
  class Claim["申告"] {
    field
    value
    scope
    freshness
  }
  class Candidate["移行候補"] {
    purpose
    prerequisites
    validationSteps
  }
  SavedEvidence "1" --> "0..*" Target : 特定
  SavedEvidence "1" <-- "0..*" MigrationAssessment : 使用
  MigrationAssessment "1" *-- "0..*" Decision : 含む
  Decision "1" --> "1" Target : 判断の対象
  Decision "0..*" --> "0..*" Claim : 適用
  Decision "1" --> "0..*" Candidate : 提案
  style Decision fill:#e1f0fa,stroke:#346483,color:#102c43
  style Target fill:#e1f0fa,stroke:#346483,color:#102c43
```

保存済みの入力1件は、D2 の棚卸し結果、TLS の観測記録、SSH の提示内容、SSH 鍵交換の記録のいずれかです。同じ入力を複数回の評価に使えます。検証済みの評価ごとに、**評価対象1件につき移行判断は1件**という制約が適用されます。対象がゼロ件なら判断もゼロ件です。評価対象はその入力の中で検討できる事実を表します。業務全体で通用する識別子は持ちません。任意の前提情報を使って、利用者の申告をシステムや選択した対象に結び付けます。システム共通の申告は複数の判断に適用できます。根拠に不足や期限切れ、矛盾があると、技術的な事実を保持したまま次の行動が変わる場合があります（R12–R20）。
