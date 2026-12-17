# O · 7つの具体例で判断の違いを確かめる

[English](object-models.md) · [Phase 2 レビュー案](README.ja.md) · [モデル](domain-model.ja.md) · [目的](use-cases.ja.md)

架空の入力と期待する説明です。ID は図の中の呼び名です。現行のテスト結果、実製品の対応表、特定方式の採用推奨を示すものではありません。

## EX2 · 取引先が未対応でも、署名方式の移行は急ぐ（UC2–UC5、M1–M3）

[送金指図の事例](../problem-domain.ja.md)を発展させます。決済会社の本番サービスは送金指図を含む JWT に RS256 で署名します。取引先の受付サービスは受信した JWT の署名を検証します。事業への影響から移行を急ぐ判断があり、取引先は新方式に未対応と回答しました。

```mermaid
flowchart TB
  E["send.rs 42行"] --> A["決済会社 · 通常送信時の署名"]
  R["retry.rs 18行"] --> D["決済会社 · 再送時の署名"]
  F["取引先の回答"] --> B["取引先 · 受信時の署名検証"]
  A --> N["評価 1 · 対応可能<br/>移行を急ぐ"]
  D --> H["評価 2 · 対応可能<br/>移行を急ぐ"]
  B --> G["評価 3 · 未対応<br/>対応時期を照会"]
  style H fill:#e2f4eb,stroke:#36735a,color:#143b2a
  style N fill:#e2f4eb,stroke:#36735a,color:#143b2a
  style G fill:#fff1cd,stroke:#986416,color:#4b3107
```

決済会社の担当者は両方の署名箇所と実行環境が新方式に対応できることを確認済みです。製品は通常送信、再送、取引先の署名検証について計3件の評価を返します。両社の調整や送金経路全体の判断は企業側で行います。

| 変える条件 | 変わる判断 | 維持する区別 |
|---|---|---|
| 通常送信だけが新方式に対応し、再送は旧方式しか使えない | 通常送信は対応可能、再送は未対応と表示する | 同じ目的でも実装ごとに対応状況が異なる（Q1） |
| 取引先が未回答だった | 取引先の対応状況は不明 | 未回答と未対応。緊急度の根拠は変わらない |
| 取引先の回答が対応済みに変わった | 対応版を照合し、共同試験の条件を確認する | 申告と試験の成功（Q2） |

## EX6 · 試験は成功したが、本番での旧方式の停止は未確認（UC6、M1・M3）

EX2 の後、両社が検証環境で共同試験を行ったと仮定します。

```mermaid
flowchart LR
  X["取引先の受信処理"] --> P1["条件 1 · 新方式の受け入れ"]
  Y["決済会社の送信処理"] --> P2["条件 2 · 旧方式での新規署名停止"]
  P1 --> T["試験 T1 · 検証環境 v2<br/>成功"]
  P2 --> U["本番 v1 · 未試験"]
  style U fill:#fff1cd,stroke:#986416,color:#4b3107
```

本番で同じ版に更新した場合でも、何をどの環境で確認したかは残します。旧署名の検証を続ける必要性は、旧方式で新たに署名する必要性と別に評価します。変更後の記録が見つからないだけでは、条件 2 を満たしたとは判断できません（Q3）。

### Q3 · 同等性の確認で変わること

次の例では検証環境での試験 T1 だけを使います。担当者は取引先の構成のうち、新方式の署名受け入れに関わる部分を確認します。

```mermaid
flowchart TB
  T["T1 · 検証環境で条件 1 に合格"] --> A["同等性が未確認<br/>本番への適用は保留"]
  T --> E["確認 EQ1 · 担当者が本番 v2 との<br/>同等性を条件 1 について確認"]
  E --> B["本番 v2 の条件 1 の判断に適用可能<br/>本番での実地試験は未実施"]
  E --> C["条件 2 は確認範囲外<br/>旧方式の停止は未確認"]
  style B fill:#e2f4eb,stroke:#36735a,color:#143b2a
```

試験 T1 の実施先や結果は変わりません。版名の一致だけで EQ1 が成立するとはみなしません。本番の関連設定が後から変わったときは、適用範囲を再確認する案です。

## EX1・EX3・EX4 · 根拠を読み違えやすい例

```mermaid
flowchart LR
  A["EX1 · 検出 0件<br/>設定ファイル 1件が読めない"] --> B["未検査の設定を再確認"]
  C["EX3 · 証明書甲と証明書乙<br/>同じ公開鍵 K"] --> D["鍵は 1件<br/>両証明書の利用先を個別に確認"]
  E["EX4 · TLS の鍵確立<br/>長期の機密保持が必要"] --> F["記録された通信の将来の<br/>解読リスクを調べる"]
```

- **EX1 · UC1 / M1**　読み込み失敗を解消しても、その検査範囲を超えて安全とは判断できません。
- **EX3 · UC2・UC6 / M1・M3**　PKI 担当者が証明書甲の更新を確認しても、証明書乙の配備先まで更新されたとは限りません。
- **EX4 · UC3 / M2**　通信の保護期間が長く、現在の鍵確立方式は未確認です。実際の合意内容を確認します。TLS のバージョンや証明書の署名方式だけでは鍵確立方式を特定できません。

## EX5・EX7 · 変更するのはシステムか、方針か

```mermaid
flowchart TB
  A["EX5 · PQC 導入済みの署名サービス"] --> B["案 L · ライブラリ更新"]
  A --> C["案 H · 機器交換"]
  B --> D["現行機器では次の候補を扱えない"]
  C --> E["納期と接続試験を要確認"]
  F["EX7 · 保存済み根拠 E7"] --> G["社内方針 v1 · 期限未設定"]
  F --> H["社内方針 v2 · 期限を追加"]
```

- **EX5 · UC4・UC5 / M3**　現行機器の制約を供給元が確認した想定です。ライブラリ更新だけでは解決せず、機器交換案も検証前です。今回の PQC 導入実績と次の変更への対応力を分けます。
- **EX7 · UC3・UC7 / M2**　同じ評価日、同じ根拠で適用方針だけを変更します。期限まで6か月、所要時間9か月なら、計画上3か月不足します。評価が変わった理由は方針の改訂であり、再検査や配備変更を行った事実はありません。

<a id="v07"></a>

## v0.7 · EX2 の送金指図で共通設定を逆引きする

[Phase 6-11](phase-6-11.ja.md) の通常送信 u1、再送 u2、共通署名箇所 l1 を USE1、USE2、`signToken` に置き換えます。業務上の区別は [SC04](scenarios.ja.md#sc04)、通常送信だけ本番確認済みという条件は [SC05](scenarios.ja.md#sc05) に沿います。既存例の検出 F1〜F3 はこの入力の予想件数には使いません。

同じ本番構成で2利用を登録します。`links` の各項目で順に `send.ts:2`、`retry.ts:2` を呼び出し元、`sign.ts:4` を共通の修正箇所と申告します。USE1 だけに有効な利用確認記録 r1 があります。両方の相手は partner と申告され、新方式の受け入れは未回答と仮定します。EX2 の取引先の回答は引き継ぎません。

### 追加する静的な事実

ファイル名のコメントを除いて各ファイルを1行目から数えます。以下は型注釈を省いた架空の入力です。設定の参照元、API の import、呼び出し式、独立した検証用の指定を手で照合します。

```ts
// config.ts
export const ALG = 'RS256';

// sign.ts
import jwt from 'jsonwebtoken';
import { ALG } from './config';
export function signToken(p, k) {
  return jwt.sign(p, k, { algorithm: ALG });
}

// send.ts
import { signToken } from './sign';
export function send(p, k) { return signToken(p, k); }

// retry.ts
import { signToken } from './sign';
export function retry(p, k) { return signToken(p, k); }

// verify.ts
import jwt from 'jsonwebtoken';
export function check(t, k) {
  return jwt.verify(t, k, { algorithms: ['RS256'] });
}
```

```mermaid
flowchart TB
  USE1["USE1 通常送信の署名<br/>本番確認済み"] -->|申告| Send["send.ts · send"]
  USE2["USE2 再送の署名<br/>本番未確認"] -->|申告| Retry["retry.ts · retry"]
  Send -->|直接呼び出し| Sign["sign.ts · signToken"]
  Retry -->|直接呼び出し| Sign
  Sign -->|API 呼び出し| API["jwt.sign"]
  API -->|import 元| Lib["jsonwebtoken"]
  Sign -->|設定参照| Config["config.ts · ALG"]
  Config -->|定数値| Scheme["RS256"]
  Check["verify.ts · check"] -->|検証用に直接指定| Scheme
```

図は[依存の向き](domain-model.ja.md#v07)を示し、申告した修正箇所は共通関数に重ねて示します。`verify.ts` は別業務のローカル検証です。取引先の実装とは結び付けません。図では検証側の API を省略しています。

[DT30〜DT32](decision-tables.ja.md#v07) が合意済みの判断です。業務申告をすべて外すと、図の USE1・USE2 と申告の矢印が消えます。直接呼び出し2か所は残りますが、業務利用数と本番状況は不明です。

### 表示案 · HTML で根拠を開いた状態と JSON 抜粋

左の設定元から矢印をさかのぼります。太線が選択中の関係です。

```mermaid
flowchart RL
  Sign["sign.ts · signToken"] -->|設定参照 · 選択中| Config["config.ts · ALG<br/>逆引きの起点"]
  Send["send.ts · send"] -->|直接呼び出し| Sign
  Retry["retry.ts · retry"] -->|直接呼び出し| Sign
  USE1["USE1 通常送信<br/>本番確認済み"] -->|申告| Send
  USE2["USE2 再送<br/>本番未確認"] -->|申告| Retry
  style Config fill:#dceeff,stroke:#316793,color:#112f47
  linkStyle 0 stroke:#316793,stroke-width:3px
```

| 操作 | 画面に表示する内容 |
|---|---|
| 方式名 RS256 を検索 | 指定は2か所。`config.ts:1` と `verify.ts:3`。方式の指定数と検出件数は別。 |
| `config.ts:1` の ALG を選択 → 逆引き | 共通署名関数1か所、呼び出し元2か所、登録2利用、本番確認済み1利用。選んだ方式の設定元は1か所。`verify.ts` は含まない。 |
| `signToken → ALG` を開く | `sign.ts:4` の algorithm 引数、`sign.ts:2` の名前付き import、`config.ts:1` の定義。静的な参照を確認。実行時の選択は不明。 |
| 次の確認 | 設定と署名 API の対応を調べ、通常送信と再送をそれぞれ確認する。再送の運用記録と partner の検証条件を求める。 |

次の JSON は経路の説明用です。逆引きでも矢印の向きは維持します。`links[0]`、`links[1]`、r1 は上の申告を指す略記です。表示名や配列の位置を永続 ID にする提案ではありません。[実際の出力](../../user/REPORTS.ja.md#crypto-graph)は入力内の数値 ID で対象を参照し、図で省略した検証 API とライブラリの関係も含みます。

```json
{
  "start": "config.ts#ALG",
  "direction": "reverse",
  "edges": [
    {"from":"sign.ts#signToken","to":"config.ts#ALG","kind":"reads","evidence":["sign.ts:2","sign.ts:4","config.ts:1"]},
    {"from":"send.ts#send","to":"sign.ts#signToken","kind":"calls","evidence":["send.ts:1-2","sign.ts:3"]},
    {"from":"retry.ts#retry","to":"sign.ts#signToken","kind":"calls","evidence":["retry.ts:1-2","sign.ts:3"]},
    {"from":"USE1","to":"send.ts#send","kind":"declared","evidence":["links[0]"]},
    {"from":"USE2","to":"retry.ts#retry","kind":"declared","evidence":["links[1]"]}
  ],
  "uses": [
    {"id":"USE1","confirmation":"active","evidence":["r1"]},
    {"id":"USE2","confirmation":"unknown","evidence":[]}
  ]
}
```

[条件を変えて同じ経路を確認する](scenarios.ja.md#v07)。
