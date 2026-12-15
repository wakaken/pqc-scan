# Phase 5 · Trace decisions from requests to tests

[日本語](development-guide.ja.md) · [Proposed design](architecture.md) · [Current evidence](../domain-rules.md) · [Gaps](../gap-analysis.md)

**Start with the rows affected by the requested behavior.** A request to group detections of the same signer requires separate checks for evidence duplication and operation counts. Both DR-USE-002 and DR-USE-004 apply.

## Reading and updating the model

1. **Requirements.** Use the request, [goals](use-cases.md) and [terms](glossary.md) to identify who counts what and why. Consult the [current mapping](../implementation-mapping.md) and relevant source, specifications and tests for current behavior.
2. **Specification.** Follow [agreed rules](domain-rules.md) to [decision tables](decision-tables.md) and [examples](scenarios.md). Differences between released behavior and goals are candidate changes. Keep implementation within scope. Keep undecided thresholds and methods open.
3. **Design and implementation.** Use [contexts](context-map.md) and the [model](domain-model.md) to assign responsibility. Proposed type names and file layouts can change. When agreements change, synchronize affected rules, decisions, examples, relevant diagrams and both language versions. Preserve ID meanings and historical analyses and test records.
4. **Verification.** Cover positive, negative, boundary and compatibility cases starting with the table. Check discrepancies against requirements before adjusting test expectations to match output. Apply [independent assessment](../../../AGENTS.md) and [change-specific verification](../../agent/VERIFICATION.md) for executable changes. Consult [report requirements](../../agent/REPORTS.md) for display changes.
5. **Evidence.** Record IDs, rationale, code and test locations, results and remaining gaps in the existing conversation, PR or owning task. No separate tracking file is needed. If SC04 lacks caller evidence, identify the missing input and exclude unresolved cases from passing results.

## Test considerations

The table links representative regression tests exercising product code. Product estimation for DT21 and SC12 remains deferred. Product tests cover enterprise estimates and unknown durations. Assumed product estimates appear only in [internal examples](../../../crates/pqc_scan_core/src/migration/scenarios/timing.rs).

| Rule | Context | Decision | Scenario | Assertion | Regression tests |
|---|---|---|---|---|---|
| DR-DISC-001 | C2 | DT01 | [SC01](scenarios.md#sc01) | Distinguish unreadable inputs from complete coverage with zero findings | [`sc01_zero_findings_preserve_read_failure_until_rescan`](../../../crates/pqc_scan_core/src/pipeline.rs) |
| DR-ASSET-001 | C3 | DT02 | [SC02](scenarios.md#sc02) | Both certificates reference the same single key | [`typed_public_certificates_remain_distinct_while_sharing_a_key`](../../../crates/pqc_scan_core/src/inventory.rs), [`regression_ambiguous_key_does_not_imply_shared_key`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-USE-001 | C3 | DT03 | [SC03](scenarios.md#sc03) | Updating initial send leaves retry unchanged | [`independent_peer_conditions_and_kind_scoped_ids`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-USE-004 | C3 | DT17 | [SC04](scenarios.md#sc04) | Two uses reference the same single edit site | [`shared_site_and_coverage_are_independent_of_confirmation`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-USE-002 | C3 | DT04 | [SC04](scenarios.md#sc04) | One use retains three signature components | [`sc04_and_sc14_share_real_finding_ids_and_compare_only_reviewed_pairs`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-USE-003 | C3 | DT05 | [SC05](scenarios.md#sc05) | No detected caller alone cannot establish retirement | [`sc05_confirmed_retired_and_unknown_do_not_share_evidence`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-NEED-001 | C1/C4 | DT06 | [SC06](scenarios.md#sc06), [SC07](scenarios.md#sc07) | Changing a goal month leaves the binding deadline and readiness intact | [`separate_timing_records_only_withhold_disputed_fields`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-NEED-002 | C1/C4 | DT06, DT07, DT08, DT18, DT20 | [SC06](scenarios.md#sc06), [SC07](scenarios.md#sc07), [SC11](scenarios.md#sc11) | Explain an earlier internal cutoff without applying it to archived verification | [`calendar_day_uses_submitted_offset_but_record_freshness_uses_instant`](../../../crates/pqc_scan_core/tests/migration_uses.rs)<br>[`sc06_role_boundaries_and_sc08_certificate_alone_cannot_prove_exchange`](../../../crates/pqc_scan_core/tests/migration_uses.rs), [`regression_consistent_policies_preserve_overdue_and_partial_agreement`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-TIME-001 | C4 | DT09, DT19, DT21 | [SC07](scenarios.md#sc07), [SC11](scenarios.md#sc11), [SC12](scenarios.md#sc12) | Check organizational precedence, absent estimates, zero margin and missed deadlines | [`overdue_without_estimate_and_earlier_start_with_enterprise_months`](../../../crates/pqc_scan_core/tests/migration_uses.rs)<br>[`integer_representation_does_not_turn_a_duration_into_missing_input`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-TIME-002 | C4 | DT10, DT22, DT23, DT24 | [SC08](scenarios.md#sc08), [SC13](scenarios.md#sc13) | Vary only the threat horizon and preserve policy slack | [`sc13_explicit_horizons_and_qualitative_only_cases`](../../../crates/pqc_scan_core/tests/migration_uses.rs)<br>[`exposure_requires_exchange_and_explicit_months`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-CAP-001 | C4 | DT11 | [SC03](scenarios.md#sc03), [SC09](scenarios.md#sc09) | Distinguish silence from non-support while preserving local capability | [`independent_peer_conditions_and_kind_scoped_ids`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-CAP-002 | C4/C5 | DT12, DT16, DT25 | [SC09](scenarios.md#sc09), [SC10](scenarios.md#sc10) | Successful interoperation leaves untested rollback and future capability open | [`sc09_alternatives_preserve_deadline_and_distinguish_untested_conditions`](../../../crates/pqc_scan_core/tests/migration_uses.rs), [`regression_future_capability_is_separate`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-VERIFY-001 | C6 | DT13, DT16 | [SC10](scenarios.md#sc10) | Apply only condition 1 without changing execution site or condition 2 | [`trials_require_explicit_equivalence_and_do_not_prove_retirement`](../../../crates/pqc_scan_core/tests/migration_uses.rs), [`regression_separate_failed_trial_from_production_success`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-VERIFY-002 | C6 | DT14, DT26 | [SC10](scenarios.md#sc10) | Separate retirement of old signing from archived verification | [`sc10_only_five_reviewed_archives_remain_permitted`](../../../crates/pqc_scan_core/tests/migration_uses.rs)<br>[`archive_permission_requires_both_reason_and_policy`](../../../crates/pqc_scan_core/tests/migration_uses.rs), [`regression_operational_conflicts_need_followup`](../../../crates/pqc_scan_core/tests/migration_uses.rs) |
| DR-DIFF-001 | C6 | DT15, DT27, DT28, DT29 | [SC07](scenarios.md#sc07), [SC14](scenarios.md#sc14) | Missing prior policy blocks reproduction independently of reassessment | [`year_boundaries_and_policy_only_reassessment`](../../../crates/pqc_scan_core/tests/migration_uses.rs)<br>[`missing_evaluator_allows_reassessment_but_not_invalid_references`](../../../crates/pqc_scan_core/tests/migration_uses.rs)<br>[`sc04_and_sc14_share_real_finding_ids_and_compare_only_reviewed_pairs`](../../../crates/pqc_scan_core/tests/migration_uses.rs)<br>[`display_paths_and_linked_reference_changes_are_scoped`](../../../crates/pqc_scan_core/tests/migration_uses.rs), [`regression_unresolved_assets_are_not_changes`](../../../crates/pqc_scan_core/tests/migration_uses.rs), [`regression_missing_previous_use_is_identified`](../../../crates/pqc_scan_core/tests/migration_uses.rs), [`dt29_two_real_scans_preserve_linked_usage_across_rule_addition`](../../../crates/pqc_scan_cli/tests/migration_assess.rs) |

## SC04 internal and product checks

Check explicit links in the internal examples and [use assessment](../../../crates/pqc_scan_core/src/migration/uses/mod.rs). Exercise entry, export and reload through the [CLI tests](../../../crates/pqc_scan_cli/tests/migration_assess.rs) and [browser checks](../../../.agents/skills/verify-pqc-scan/features/html-report.md). Callers are supplied explicitly.

| Input variation | Expected outcome |
|---|---|
| Initial send and retry share a signer with three findings | Two uses, one edit site, three findings. Each use references all three |
| Initial send only | One use, one edit site, three findings |
| Repeat an attribution or reverse input order | Stable counts and reference order. Original findings unchanged |
| Only the signer is known | Preserve evidence. Neither callers nor confirmed use count can be inferred |
| Wrong input identity or dangling reference | Reject without binding or exposing sensitive values |

The first two rows combine agreed behavior. The rest propose input handling. Preserve [binding tests](../../../crates/pqc_scan_core/tests/migration_source_binding.rs#L59) and [within-input target selection](../../../crates/pqc_scan_core/tests/migration073.rs#L129). Passing internal tests alone does not establish end-to-end SC04 support.
