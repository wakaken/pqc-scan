# Phase 4 · 合意した業務ルールと現行実装の差

[English](gap-analysis.md) · [合意事項](to-be/README.ja.md) · [15ルール](to-be/domain-rules.ja.md) · [判定表](to-be/decision-tables.ja.md) · [現行の型と責務](implementation-mapping.ja.md)

**最初に解く課題は、業務上の暗号利用と検出箇所の対応付けです。** これが決まると、どの処理を移行し、何が未確認かを利用ごとに追えます。現行の検出、棚卸し、申告と評価は再利用できます。

| 送金アプリの例 | 求める結果 | 現行データだけで数えた場合の問題 |
|---|---|---|
| 通常送信と再送が同じ署名関数を呼ぶ | 利用2件、修正箇所1か所 | 関数の検出が1件でも呼び出し元の業務処理数は分からない |
| 通常送信の署名から3種類の暗号技術を検出 | 利用1件、根拠3件 | ルール別の検出数を使うと同じ処理を重複計上する |
| 決済会社は対応可能、取引先は未対応 | 両者の状況を別々に返す | 相手の未対応が自社の準備状況にも影響し、自社で何ができるかが見えにくい |

**静的調査の結果**　対応2件、一部11件、未確認2件。基準は2026年12月13日、`d5006fbf`。対応は対象範囲で必要な処理を確認、一部は関連機能があるものの合意した判断に不足、未確認は中核の関係や処理を調査範囲で確認できなかったものです。実装率やテスト合格率を表す数値ではありません。

調査範囲は[検査](../user/SCANNING.ja.md)、[出力](../user/REPORTS.ja.md)、[保存済み根拠の評価](../user/SAVED-EVIDENCE.ja.md)、[現行ルールとテスト](domain-rules.ja.md)と下記の実装経路です。表のテストは現行挙動や制約を確認するために読んだ箇所です。SCは将来の受け入れ条件です。

## 1 · 棚卸しと利用の識別

| ルール・判定・例 | 状況 | 現行で確認したこと | 差と次に確かめること | コードと関連テスト |
|---|---|---|---|---|
| DR-DISC-001<br/>DT01<br/>[SC01](to-be/scenarios.ja.md#sc01) | 対応 | 選択、読取失敗、非対応、一部検査、除外を分け、範囲内の完了を集計する。 | 全ファイルの履歴復元まで保証しない。検出ゼロの表示に範囲と失敗理由を残す。 | [CoverageSummary](../../crates/pqc_scan_core/src/diagnostic.rs#L332) · [finish](../../crates/pqc_scan_core/src/diagnostic.rs#L399)<br/>テスト [pipeline:1811](../../crates/pqc_scan_core/src/pipeline.rs#L1811) · [pipeline:1948](../../crates/pqc_scan_core/src/pipeline.rs#L1948) |
| DR-ASSET-001<br/>DT02<br/>[SC02](to-be/scenarios.ja.md#sc02) | 対応 | 公開鍵はSPKI、証明書はDERのダイジェストで別々に識別し、証明書から鍵を参照する。 | 型付き証明書が対象。鍵IDから両証明書を逆引きできる。既存テストに両方の参照先が同じ鍵であることの直接検証を追加したい。 | [SPKI](../../crates/pqc_scan_core/src/inventory.rs#L305) · [subject_key](../../crates/pqc_scan_core/src/inventory.rs#L317)<br/>テスト [inventory:725](../../crates/pqc_scan_core/src/inventory.rs#L725) |
| DR-USE-001<br/>DT03<br/>[SC03](to-be/scenarios.ja.md#sc03) | 一部 | 入力内で識別可能な別の検出箇所に申告を個別適用できる。 | 別々の署名実装が通常送信と再送のどちらかを識別し、片方だけ改修した後も各1件を追う対応が必要。 | [Target](../../crates/pqc_scan_core/src/migration/mod.rs#L172) · [project](../../crates/pqc_scan_core/src/migration/native.rs#L101)<br/>テスト [migration073:129](../../crates/pqc_scan_core/tests/migration073.rs#L129) |
| DR-USE-004<br/>DT17<br/>[SC04](to-be/scenarios.ja.md#sc04) | 未確認 | 申告先は保存された対象。表示グループは既存の判断を分類する。 | 共通関数の検出1件から業務処理2件を表し、両方から同じ修正箇所を指す関係がない。 | [bind](../../crates/pqc_scan_core/src/migration/context.rs#L338) · [work_groups](../../crates/pqc_scan_report/src/migration_view.rs#L132)<br/>テスト [migration_source_binding:59](../../crates/pqc_scan_core/tests/migration_source_binding.rs#L59) |
| DR-USE-002<br/>DT04<br/>[SC04](to-be/scenarios.ja.md#sc04) | 一部 | 検出記録を保持し、人向け表示では一部の重複をまとめる。 | 同じ署名を構成するRSA・パディング・ハッシュの3記録を、位置の一致に依存せず1利用へ帰属させる根拠が必要。 | [normalize_findings](../../crates/pqc_scan_core/src/pipeline.rs#L904) · [View](../../crates/pqc_scan_report/src/deduplicated.rs#L6)<br/>テスト [inventory:678](../../crates/pqc_scan_core/src/inventory.rs#L678) · [source_api_capture:175](../../crates/pqc_scan_core/tests/source_api_capture.rs#L175) |
| DR-USE-003<br/>DT05<br/>[SC05](to-be/scenarios.ja.md#sc05) | 一部 | 利用中・計画中・テスト専用・未使用の申告と鮮度を扱う。静的な参照だけで配備を断定しない。 | 呼び出しや設定に基づく推定と、本番の運用記録・申告による確認を独立表示する。緊急度計算で計画中も対象にする分岐を本番確認に流用しない。 | [Usage](../../crates/pqc_scan_core/src/migration/context.rs#L101) · [decide](../../crates/pqc_scan_core/src/migration/decision.rs#L966)<br/>テスト [migration_source_binding:275](../../crates/pqc_scan_core/tests/migration_source_binding.rs#L275) · [migration068:168](../../crates/pqc_scan_core/tests/migration068.rs#L168) |

## 2 · 移行の必要性と時期

| ルール・判定・例 | 状況 | 現行で確認したこと | 差と次に確かめること | コードと関連テスト |
|---|---|---|---|---|
| DR-NEED-001<br/>DT06<br/>[SC06](to-be/scenarios.ja.md#sc06), [SC07](to-be/scenarios.ja.md#sc07) | 一部 | 評価日、評価ポリシー版、申告期限、希望月を保持し、緊急度と準備状況を分ける。 | 評価器のポリシー版と企業規程の版は別。組織の規程・対象範囲と標準の扱いを利用ごとに対応付ける。 | [MigrationAssessment](../../crates/pqc_scan_core/src/migration/decision.rs#L125) · [ClaimSet](../../crates/pqc_scan_core/src/migration/context.rs#L169)<br/>テスト [migration_configuration:122](../../crates/pqc_scan_core/tests/migration_configuration.rs#L122) · [migration069:67](../../crates/pqc_scan_core/tests/migration069.rs#L67) |
| DR-NEED-002<br/>DT06, DT07, DT08, DT18, DT20<br/>[SC06](to-be/scenarios.ja.md#sc06), [SC07](to-be/scenarios.ja.md#sc07), [SC11](to-be/scenarios.ja.md#sc11) | 一部 | 方式・パラメーター・用途の技術評価、適用申告、根拠参照がある。 | 標準と社内規程を独立に照合し、差異と期限の出所を示す判断が不足。署名作成と過去分の検証に同じ期限を自動適用しない。 | [assess_primitive](../../crates/pqc_scan_core/src/migration/technical.rs#L93) · [effective_purpose](../../crates/pqc_scan_core/src/migration/decision.rs#L813)<br/>テスト [migration067:82](../../crates/pqc_scan_core/tests/migration067.rs#L82) · [migration069:278](../../crates/pqc_scan_core/tests/migration069.rs#L278) |
| DR-TIME-001<br/>DT09, DT19, DT21<br/>[SC07](to-be/scenarios.ja.md#sc07), [SC11](to-be/scenarios.ja.md#sc11), [SC12](to-be/scenarios.ja.md#sc12) | 一部 | 申告秒数で期限と着手境界を判定し、HTMLは期限から秒数を引いて着手目安を示す。 | 製品による所要期間推定、企業値の優先、採用元と月末基準の余裕月数が不足。秒数と暦月の扱いを決める。 | [horizon](../../crates/pqc_scan_core/src/migration/decision.rs#L970) · [startDates](../../crates/pqc_scan_report/src/migration.js#L358)<br/>テスト [migration069:158](../../crates/pqc_scan_core/tests/migration069.rs#L158) · [navigation:435](../../crates/pqc_scan_report/tests/migration-navigation.test.cjs#L435) |
| DR-TIME-002<br/>DT10, DT22, DT23, DT24<br/>[SC08](to-be/scenarios.ja.md#sc08), [SC13](to-be/scenarios.ja.md#sc13) | 一部 | 機密保持期限や過去の暗号文を緊急度に反映し、署名検証期間を区別する。 | HNDLの定性区分と複数の想定時期による余裕比較がない。社内期限の余裕と混ぜず、鍵確立不明なら根拠を照会する。 | [decide](../../crates/pqc_scan_core/src/migration/decision.rs#L1042) · [ClaimSet](../../crates/pqc_scan_core/src/migration/context.rs#L169)<br/>テスト [migration069:134](../../crates/pqc_scan_core/tests/migration069.rs#L134) · [migration069:517](../../crates/pqc_scan_core/tests/migration069.rs#L517) |

## 3 · 変更能力、検証、再評価

| ルール・判定・例 | 状況 | 現行で確認したこと | 差と次に確かめること | コードと関連テスト |
|---|---|---|---|---|
| DR-CAP-001<br/>DT11<br/>[SC03](to-be/scenarios.ja.md#sc03), [SC09](to-be/scenarios.ja.md#sc09) | 一部 | 相手の対応可否を前提条件として扱い、否定と不明を分ける。 | 自社の対応力と相手の阻害要因が一つの準備状況に反映され得る。署名と検証を別々に評価し、相互の依存を示す。 | [Support](../../crates/pqc_scan_core/src/migration/context.rs#L125) · [readiness](../../crates/pqc_scan_core/src/migration/decision.rs#L1223)<br/>テスト [migration069:67](../../crates/pqc_scan_core/tests/migration069.rs#L67) · [migration069:203](../../crates/pqc_scan_core/tests/migration069.rs#L203) |
| DR-CAP-002<br/>DT12, DT16, DT25<br/>[SC09](to-be/scenarios.ja.md#sc09), [SC10](to-be/scenarios.ja.md#sc10) | 一部 | 候補、申告した構成、前提条件、推奨試験を扱う。 | 実施した負荷・切り戻し試験の結果、業務継続条件と次回の変更可能性を案ごとに残す。推奨試験は合格記録にならない。 | [Candidate](../../crates/pqc_scan_core/src/migration/decision.rs#L84) · [make_candidates](../../crates/pqc_scan_core/src/migration/decision.rs#L1371)<br/>テスト [migration_configuration:19](../../crates/pqc_scan_core/tests/migration_configuration.rs#L19) · [migration_configuration:49](../../crates/pqc_scan_core/tests/migration_configuration.rs#L49) |
| DR-VERIFY-001<br/>DT13, DT16<br/>[SC10](to-be/scenarios.ja.md#sc10) | 未確認 | 申告範囲と入力の一致を検査する。 | 担当者が特定の試験条件だけを別環境に適用できると確認した記録がない。試験実施先と適用先を分ける必要がある。 | [ClaimSet](../../crates/pqc_scan_core/src/migration/context.rs#L169) · [bind](../../crates/pqc_scan_core/src/migration/context.rs#L338)<br/>テスト [migration068:111](../../crates/pqc_scan_core/tests/migration068.rs#L111) · [migration_configuration:19](../../crates/pqc_scan_core/tests/migration_configuration.rs#L19) |
| DR-VERIFY-002<br/>DT14, DT26<br/>[SC10](to-be/scenarios.ja.md#sc10) | 一部 | 棚卸し差分では消失を未解決とし、申告だけで配備成功を保証しない。 | 移行条件ごとの本番利用、相互運用結果、旧方式停止、過去署名の継続理由、残存リスクを統合して示せない。 | [compare](../../crates/pqc_scan_core/src/diff.rs#L142) · [Decision](../../crates/pqc_scan_core/src/migration/decision.rs#L64)<br/>テスト [inventory_diff:63](../../crates/pqc_scan_core/tests/inventory_diff.rs#L63) · [migration069:43](../../crates/pqc_scan_core/tests/migration069.rs#L43) |
| DR-DIFF-001<br/>DT15, DT27, DT28, DT29<br/>[SC07](to-be/scenarios.ja.md#sc07), [SC14](to-be/scenarios.ja.md#sc14) | 一部 | 範囲付き棚卸し比較と保存入力の再評価がある。対応しない版は拒否する。 | 当時の条件を復元して結論を照合する履歴と、変更要因の切り分けが不足。旧版欠落時の再現不能と現行版での再評価可否を分ける。 | [compare](../../crates/pqc_scan_core/src/diff.rs#L142) · [evaluate_with_versions](../../crates/pqc_scan_core/src/migration/decision.rs#L460)<br/>テスト [inventory_diff:127](../../crates/pqc_scan_core/tests/inventory_diff.rs#L127) · [migration069:315](../../crates/pqc_scan_core/tests/migration069.rs#L315) · [migration069:378](../../crates/pqc_scan_core/tests/migration069.rs#L378) |

## 実装の意味を取り違えやすい箇所

- **識別と表示**　[Target](../../crates/pqc_scan_core/src/migration/mod.rs#L172) の選択は保存入力内に限られます。[表示上のまとめ方](../../crates/pqc_scan_report/src/migration_view.rs#L159)は、システム・用途・緊急度・対処案などに依存します。方針が変わると表示グループが変わり得るので、履歴の照合に使うと業務処理を取り違えます。
- **申告と確認**　[構成申告](../../crates/pqc_scan_core/src/migration/context.rs#L135)は選択内容を示します。[ready の判定](../../crates/pqc_scan_core/src/migration/decision.rs#L1238)には相互運用試験の実施記録が必須ではありません。検証環境での合格を本番の合格として表示すると、実施していない試験を報告することになります。
- **再評価と再現**　[版の検査](../../crates/pqc_scan_core/src/migration/decision.rs#L460)は非対応の組み合わせを拒否します。版名の保存だけでは当時の方針・知識・評価処理を再利用できません。入手できない場合は再現できない理由を示し、新条件で再評価できるかを別に判断します。

## Phase 5 への提案

下表は設計順の提案です。既存の識別子、申告の入力照合、出力形式を維持します。新しい保存形式や追加レイヤーの採用は未決です。

| 順序 | 先に決めることと理由 | 完了を確認する例 |
|---|---|---|
| 1 · 利用と根拠 | 利用・業務処理・検出・修正箇所の対応を定義する。同じ行や方式名だけの自動統合を避け、候補、確認、矛盾を分ける。実行をまたいだ照合条件もここで決める | SC03–05。通常送信と再送を別に追い、同じ根拠を参照しても重複計上しない |
| 2 · 判断の前提 | 1の利用ごとに方針、評価日、対象構成、根拠の版を残す範囲を決める。後から収集できない情報があるため履歴の要件を先に定める | SC06–07、SC14。規程だけの改訂を配備変更と区別し、旧版欠落も説明できる |
| 3A · 時間と優先度 | 2を基に所要期間の推定根拠、企業値優先、月末の境界、HNDLの前提を定める。定量評価に必要な情報がない場合の表示も決める | SC08、SC11–13。期限超過、着手の遅れ、将来の解読リスクを分ける |
| 3B · 変更と検証 | 1と2を基に相手別の能力、試験条件、同等性の確認者・範囲・失効条件を決める。3Aとは独立に検討できる | SC09–10。条件限定の適用と本番実施を区別し、旧方式停止の裏付けを求める |
| 4 · 履歴の照合 | 3A・3Bの判断に効いた入力だけを追跡し、再現可能な範囲と比較不能の理由を確かめる。秘密鍵や認証情報は保存しない | SC14を新しい判断にも適用。複数の前提が変われば原因を断定しない |

最初の設計例には [SC04](to-be/scenarios.ja.md#sc04) を推奨します。呼び出し元が分からないときに利用数を推定で確定しないことも確認します。全段階で SC01・SC02 の範囲表示と資産の参照を維持し、既存の機械可読出力の互換性を回帰テストで確認する方針です。
