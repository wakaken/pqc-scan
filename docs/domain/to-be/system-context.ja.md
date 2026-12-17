# S · 何を受け取り、誰の判断を支えるか

[English](system-context.md) · [Phase 2 レビュー案](README.ja.md) · [ユースケース](use-cases.ja.md)

送金サービスの開発者が署名処理を見つけても、取引先が新方式を受け入れるかは分かりません。pqc-scan は、手元で確認できた事実と、取引先に確認すべき条件を分けて示します。

```mermaid
flowchart TB
  Repo[ローカルの調査対象] -->|コード・設定・公開情報| Scan
  Operator[許可を受けた担当者] -->|対象を明示| Probe
  Peer[接続先] <-->|許可した観測のみ| Probe
  Org[組織の担当者] -->|方針・申告・試験記録| Review
  subgraph Tool[pqc-scan]
    Scan[オフライン静的検査] --> Review[根拠に基づく評価と再評価]
    Probe[任意の接続先観測] --> Review
  end
  Review -->|利用・懸念・不明点| People[開発・運用・セキュリティ担当者]
  Review -->|候補・阻害要因・検証範囲| Change[組織の変更管理]
  style Review fill:#dceeff,stroke:#316793,color:#112f47
```

| 境界 | 製品が扱うこと | 外部に残ること |
|---|---|---|
| 調査 | 読めた範囲、除外、失敗、不明を区別する。対象の実行、依存関係の解決、秘密値の収集は行わない。 | 調査範囲の許可、対象台帳の整備、本番への帰属確認。 |
| 外部の根拠 | 出所、時点、対象、限界を保つ。試験や取引先の回答は確認できる範囲だけを扱う。 | 取引先への照会、試験の実施、回答や記録の真正性の確認。 |
| 判断 | 適用した方針、変更の選択肢、残る制約を説明する。 | 方針の採用、経路全体の判断、承認、鍵管理、配備、リスク受容、完了判定。 |

矢印は情報の受け渡しを示します。自動連携、特定の入力形式、常駐監視は前提にしていません。保存済みの情報だけで再評価する場合は、再スキャンや外部接続を行いません。[製品ビジョン](../product-vision.ja.md)の責務を基準とします。

<a id="v07"></a>

## v0.7 · 送金の署名をどこまで調べるか

```mermaid
flowchart TB
  Dev["開発者"] -->|範囲を選択| Scan
  Repo["ローカルのコード・設定・依存定義"] -->|選択範囲のみ| Scan
  subgraph Tool["pqc-scan"]
    Scan["静的検査"] -->|観測・検出・検査範囲| Graph["暗号依存関係グラフ"]
    Graph --> Report["HTML / JSON<br/>経路・根拠・不明点"]
  end
  KB["KB（既定は同梱版）"] -.->|一般知識と版| Graph
  Owner["業務担当者"] -->|利用・対応箇所・相手・確認記録| Graph
  Report --> Dev
  Report --> Owner
  Owner -.->|製品外で照会| Peer["取引先の検証担当者"]
```

[v0.7 Q3](domain-rules.ja.md#v07) により、業務申告は任意です。申告がない場合もコード上の関係を表示し、業務利用数は不明とします。KB の説明だけでは対象での使用を認定できません。上の全体像にある接続先観測は今回の範囲外です。対象を実行せず、パッケージの解決や外部照会も行いません。相対参照は選択済みのファイル内に限り、パス、リンク、読み取り量、秘匿処理の制約を維持します。

### 着手時の基準版で分かること

`develop` の `d63129d5` で[アーキテクチャ](../../architecture.md)、[利用ガイド](../../user/SAVED-EVIDENCE.ja.md)、実装とテストを照合しました。以下はソースを読んだ結果です。

| 現行の手掛かり | 確認できる範囲と限界 |
|---|---|
| [棚卸し](../../../crates/pqc_scan_core/src/inventory.rs)・[観測](../../../crates/pqc_scan_core/src/observation.rs)・[テスト](../../../crates/pqc_scan_detectors/tests/native_inventory.rs) | `NativeScan` は検査範囲、資産間の関係、観測の `asset_ids` を保持します。観測と検出は別の ID で、`legacy_associations` で照合します。検出のない観測も残ります。 |
| [利用の申告](../../../crates/pqc_scan_core/src/migration/uses/mod.rs)・[利用別評価](../../../crates/pqc_scan_core/src/migration/uses/projection.rs)・[テスト](../../../crates/pqc_scan_core/tests/migration_uses.rs) | `assess --use-context` は棚卸しのダイジェストと参照を検証します。`links` で呼び出し元、修正箇所、根拠を明示でき、登録、確認、未確認、廃止、競合を区別します。共有箇所から確認を転記しません。 |
| [棚卸し差分](../../../crates/pqc_scan_core/src/diff.rs)・[テスト](../../../crates/pqc_scan_core/tests/inventory_diff.rs)・[利用比較](../../../crates/pqc_scan_core/src/migration/uses/history.rs)・[CLI テスト](../../../crates/pqc_scan_cli/tests/migration_assess.rs) | 資産や出現箇所の差、移動候補、照合不能を区別します。別の棚卸しにまたがる利用比較には確認済みの対応が必要です。ルール追加による検出増だけでは利用開始を示せません。 |
| [KB](../../../crates/pqc_scan_knowledge/src/model.rs)・[テスト](../../../crates/pqc_scan_knowledge/src/tests.rs) | 選択した版の知識で方式やライブラリの条件を説明できます。依存定義や KB だけから配備版や実行を確定できません。 |
| [JS/TS の仕様](../../architecture/STATIC-ANALYSIS.md)・[実装](../../../crates/pqc_scan_detectors/src/source_facts/cross_file.rs)・[テスト](../../../crates/pqc_scan_detectors/tests/cross_file_signing.rs) | 相対 ESM の名前付き import で文字列定数と、2引数をそのまま `jsonwebtoken.sign` に渡す限定的な関数を追えます。`TS_NODE_JOSE_USAGE` の呼び出し位置での検出や `referenced` の観測は実行の証明になりません。 |

基準版の申告と個々の検出だけでは「この定数を参照する署名関数を、どの業務のどの呼び出し元が使うか」を段階ごとの根拠付きで逆引きできません。[v0.7 の操作](use-cases.ja.md#v07)ではこの経路を扱います。既存の棚卸しだけから欠けた参照を復元できるとは仮定しません。
