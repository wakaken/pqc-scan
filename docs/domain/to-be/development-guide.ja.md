# Phase 5 · 要求からテストまで合意を追う

[English](development-guide.md) · [設計案](architecture.ja.md) · [現行の根拠](../domain-rules.ja.md) · [実装との差](../gap-analysis.ja.md)

**変更する振る舞いに関係する行から読みます。** 例えば「同じ署名関数の検出をまとめたい」という依頼では、根拠の重複と業務処理の件数を別々に確認します。DR-USE-002 と DR-USE-004 が同時に適用されます。

## 参照順と変更の扱い

1. **要求分析**　今回の依頼と[利用者の目的](use-cases.ja.md)、[用語](glossary.ja.md)で、誰が何を数え、何を決めたいかを確認します。現在の製品については[実装対応表](../implementation-mapping.ja.md)と該当するコード・仕様・テストを確認します。
2. **仕様策定**　[合意済みルール](domain-rules.ja.md)から[判定表](decision-tables.ja.md)と[具体例](scenarios.ja.md)に進みます。公開済みの動作と将来像の差は変更候補です。実装範囲は依頼に合わせます。未決の閾値や方式を合意済みとして扱いません。
3. **設計・実装**　[領域](context-map.ja.md)と[モデル](domain-model.ja.md)で責務を選びます。設計案の型名やファイル構成は変更可能です。合意が変わったら該当するルール、判定、具体例、必要な図、日英の説明を同期します。既存IDは同じ意味に保ち、過去の調査や試験記録は保持します。
4. **検証**　下表を起点に正常、否定、境界、互換性を確認します。テストの期待値を実装結果に合わせて変える前に、要求との差を確認します。実行可能な変更には[独立評価と検証](../../../AGENTS.md)および[変更種別ごとの確認](../../agent/VERIFICATION.md)を適用します。表示を変える場合は[レポート要件](../../agent/REPORTS.md)も参照します。
5. **差の記録**　既存の会話、PR、該当タスクのいずれかに対象ID、変更理由、コード・テストの場所、実施結果と残る差を書けます。新しい管理ファイルは不要です。たとえば「SC04の入力だけでは呼び出し元不明」と分かったら、確認に必要な情報を明示し、未解決のケースを合格に含めません。

## テストの観点

以下は製品コードを通る代表的な回帰テストです。DT21・SC12の製品による自動推定は保留中です。企業見積もりの採用と見積もり不明時の保留は製品で検証し、架空の製品推定は[内部例](../../../crates/pqc_scan_core/src/migration/scenarios/timing.rs)に限定します。

| ルール | 領域 | 判定 | シナリオ | 確認すること | 代表テスト |
|---|---|---|---|---|---|
| DR-DISC-001 | C2 | DT01 | [SC01](scenarios.ja.md#sc01) | 検出ゼロでも読取失敗と範囲内完了を区別する | [`sc01_zero_findings_preserve_read_failure_until_rescan`](../../../crates/pqc_scan_core/src/pipeline.rs) |
| DR-ASSET-001 | C3 | DT02 | [SC02](scenarios.ja.md#sc02) | 証明書2件の両方から同じ鍵1件を参照できる | [`typed_public_certificates_remain_distinct_while_sharing_a_key`](../../../crates/pqc_scan_core/src/inventory.rs), [`regression_ambiguous_key_does_not_imply_shared_key`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-USE-001 | C3 | DT03 | [SC03](scenarios.ja.md#sc03) | 通常送信だけを更新しても再送の状態は変わらない | [`independent_peer_conditions_and_kind_scoped_ids`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-USE-004 | C3 | DT17 | [SC04](scenarios.ja.md#sc04) | 利用2件、修正箇所1か所。両方から同じ箇所にたどれる | [`shared_site_and_coverage_are_independent_of_confirmation`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-USE-002 | C3 | DT04 | [SC04](scenarios.ja.md#sc04) | 署名の構成要素3件を1利用からたどれる | [`sc04_and_sc14_share_real_finding_ids_and_compare_only_reviewed_pairs`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-USE-003 | C3 | DT05 | [SC05](scenarios.ja.md#sc05) | 呼び出し元の未検出だけで廃止と扱わない | [`sc05_confirmed_retired_and_unknown_do_not_share_evidence`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-NEED-001 | C1/C4 | DT06 | [SC06](scenarios.ja.md#sc06), [SC07](scenarios.ja.md#sc07) | 希望月を変更しても適用期限と準備状況は変わらない | [`separate_timing_records_only_withhold_disputed_fields`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-NEED-002 | C1/C4 | DT06, DT07, DT08, DT18, DT20 | [SC06](scenarios.ja.md#sc06), [SC07](scenarios.ja.md#sc07), [SC11](scenarios.ja.md#sc11) | 規程の前倒しを説明し、過去の署名検証へ転用しない | [`calendar_day_uses_submitted_offset_but_record_freshness_uses_instant`](../../../crates/pqc_scan_core/tests/migration_uses.rs)<br>[`sc06_role_boundaries_and_sc08_certificate_alone_cannot_prove_exchange`](../../../crates/pqc_scan_core/tests/migration_uses.rs), [`regression_consistent_policies_preserve_overdue_and_partial_agreement`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-TIME-001 | C4 | DT09, DT19, DT21 | [SC07](scenarios.ja.md#sc07), [SC11](scenarios.ja.md#sc11), [SC12](scenarios.ja.md#sc12) | 企業値優先、推定不能、余裕ゼロ、期限超過を区別する | [`overdue_without_estimate_and_earlier_start_with_enterprise_months`](../../../crates/pqc_scan_core/tests/migration_uses.rs)<br>[`integer_representation_does_not_turn_a_duration_into_missing_input`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-TIME-002 | C4 | DT10, DT22, DT23, DT24 | [SC08](scenarios.ja.md#sc08), [SC13](scenarios.ja.md#sc13) | 脅威の想定だけを変え、社内期限の余裕は維持する | [`sc13_explicit_horizons_and_qualitative_only_cases`](../../../crates/pqc_scan_core/tests/migration_uses.rs)<br>[`exposure_requires_exchange_and_explicit_months`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-CAP-001 | C4 | DT11 | [SC03](scenarios.ja.md#sc03), [SC09](scenarios.ja.md#sc09) | 相手の未回答と未対応を区別し、自社の評価を保持する | [`independent_peer_conditions_and_kind_scoped_ids`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-CAP-002 | C4/C5 | DT12, DT16, DT25 | [SC09](scenarios.ja.md#sc09), [SC10](scenarios.ja.md#sc10) | 接続成功でも未試験の切り戻しと将来の変更能力は未確認 | [`sc09_alternatives_preserve_deadline_and_distinguish_untested_conditions`](../../../crates/pqc_scan_core/tests/migration_uses.rs), [`regression_future_capability_is_separate`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-VERIFY-001 | C6 | DT13, DT16 | [SC10](scenarios.ja.md#sc10) | 条件1だけ本番に適用し、実施先と条件2の状態は変えない | [`trials_require_explicit_equivalence_and_do_not_prove_retirement`](../../../crates/pqc_scan_core/tests/migration_uses.rs), [`regression_separate_failed_trial_from_production_success`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-VERIFY-002 | C6 | DT14, DT26 | [SC10](scenarios.ja.md#sc10) | 旧署名の生成停止と保存済み署名の検証継続を別に評価する | [`sc10_only_five_reviewed_archives_remain_permitted`](../../../crates/pqc_scan_core/tests/migration_uses.rs)<br>[`archive_permission_requires_both_reason_and_policy`](../../../crates/pqc_scan_core/tests/migration_uses.rs), [`regression_operational_conflicts_need_followup`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-DIFF-001 | C6 | DT15, DT27, DT28, DT29 | [SC07](scenarios.ja.md#sc07), [SC14](scenarios.ja.md#sc14) | 旧版欠落時に過去の再現を保留し、新条件での再評価可否を独立に示す | [`year_boundaries_and_policy_only_reassessment`](../../../crates/pqc_scan_core/tests/migration_uses.rs)<br>[`missing_evaluator_allows_reassessment_but_not_invalid_references`](../../../crates/pqc_scan_core/tests/migration_uses.rs)<br>[`sc04_and_sc14_share_real_finding_ids_and_compare_only_reviewed_pairs`](../../../crates/pqc_scan_core/tests/migration_uses.rs)<br>[`display_paths_and_linked_reference_changes_are_scoped`](../../../crates/pqc_scan_core/tests/migration_uses.rs), [`regression_unresolved_assets_are_not_changes`](../../../crates/pqc_scan_core/tests/migration_uses.rs), [`regression_missing_previous_use_is_identified`](../../../crates/pqc_scan_core/tests/migration_uses.rs), [`dt29_two_real_scans_preserve_linked_usage_across_rule_addition`](../../../crates/pqc_scan_cli/tests/migration_assess.rs) |

## SC04の内部検証と製品経路

内部例と[利用別評価](../../../crates/pqc_scan_core/src/migration/uses/mod.rs)で明示した対応を照合します。[CLIテスト](../../../crates/pqc_scan_cli/tests/migration_assess.rs)と[ブラウザー検証](../../../.agents/skills/verify-pqc-scan/features/html-report.md)で登録・保存・再読込も確認します。呼び出し元を自動収集しません。

| 入力を変える点 | 期待結果 |
|---|---|
| 通常送信と再送が同じ署名関数を使う。署名には3件の検出がある | 利用2件、修正箇所1か所、検出3件。どちらの利用からも3件を参照できる |
| 通常送信しかない | 利用1件、修正箇所1か所、検出3件 |
| 同じ対応を重複させる、入力順を逆にする | 集計値と参照順が安定する。元の検出記録は書き換えない |
| 署名関数しか分からない | 根拠は残し、通常送信・再送の有無や利用件数を断定しない |
| 別入力のIDや存在しない参照を渡す | 誤って関連付けず、機密値を含めずに拒否する |

最初の2行は合意の組み合わせです。残りは入力の扱いに関する設計案です。[既存の照合テスト](../../../crates/pqc_scan_core/tests/migration_source_binding.rs#L59)と[入力内の対象選択](../../../crates/pqc_scan_core/tests/migration073.rs#L129)も維持します。内部処理の合格だけでは製品としてのSC04の完了を主張できません。
