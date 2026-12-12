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

The final column gives example assertions. [Phase 4](../gap-analysis.md) maps current tests. When editing this table, check both languages against the DR to DT relationships and all scenarios referencing each DT.

| Rule | Context | Decision | Scenario | Assertion |
|---|---|---|---|---|
| DR-DISC-001 | C2 | DT01 | [SC01](scenarios.md#sc01) | Distinguish unreadable inputs from complete coverage with zero findings |
| DR-ASSET-001 | C3 | DT02 | [SC02](scenarios.md#sc02) | Both certificates reference the same single key |
| DR-USE-001 | C3 | DT03 | [SC03](scenarios.md#sc03) | Updating initial send leaves retry unchanged |
| DR-USE-004 | C3 | DT17 | [SC04](scenarios.md#sc04) | Two uses reference the same single edit site |
| DR-USE-002 | C3 | DT04 | [SC04](scenarios.md#sc04) | One use retains three signature components |
| DR-USE-003 | C3 | DT05 | [SC05](scenarios.md#sc05) | No detected caller alone cannot establish retirement |
| DR-NEED-001 | C1/C4 | DT06 | [SC06](scenarios.md#sc06), [SC07](scenarios.md#sc07) | Changing a goal month leaves the binding deadline and readiness intact |
| DR-NEED-002 | C1/C4 | DT06, DT07, DT08, DT18, DT20 | [SC06](scenarios.md#sc06), [SC07](scenarios.md#sc07), [SC11](scenarios.md#sc11) | Explain an earlier internal cutoff without applying it to archived verification |
| DR-TIME-001 | C4 | DT09, DT19, DT21 | [SC07](scenarios.md#sc07), [SC11](scenarios.md#sc11), [SC12](scenarios.md#sc12) | Check organizational precedence, absent estimates, zero margin and missed deadlines |
| DR-TIME-002 | C4 | DT10, DT22, DT23, DT24 | [SC08](scenarios.md#sc08), [SC13](scenarios.md#sc13) | Vary only the threat horizon and preserve policy slack |
| DR-CAP-001 | C4 | DT11 | [SC03](scenarios.md#sc03), [SC09](scenarios.md#sc09) | Distinguish silence from non-support while preserving local capability |
| DR-CAP-002 | C4/C5 | DT12, DT16, DT25 | [SC09](scenarios.md#sc09), [SC10](scenarios.md#sc10) | Successful interoperation leaves untested rollback and future capability open |
| DR-VERIFY-001 | C6 | DT13, DT16 | [SC10](scenarios.md#sc10) | Apply only condition 1 without changing execution site or condition 2 |
| DR-VERIFY-002 | C6 | DT14, DT26 | [SC10](scenarios.md#sc10) | Separate retirement of old signing from archived verification |
| DR-DIFF-001 | C6 | DT15, DT27, DT28, DT29 | [SC07](scenarios.md#sc07), [SC14](scenarios.md#sc14) | Missing prior policy blocks reproduction independently of reassessment |

## First implementation candidate · SC04

**Scope.** Exercise internal attribution of explicit business operations to existing evidence in [core migration](../../../crates/pqc_scan_core/src/migration/mod.rs). Consider unit tests near the private logic. Collecting real callers, CLI integration, persistence and coverage across languages remain separate work.

| Input variation | Expected outcome |
|---|---|
| Initial send and retry share a signer with three findings | Two uses, one edit site, three findings. Each use references all three |
| Initial send only | One use, one edit site, three findings |
| Repeat an attribution or reverse input order | Stable counts and reference order. Original findings unchanged |
| Only the signer is known | Preserve evidence. Neither callers nor confirmed use count can be inferred |
| Wrong input identity or dangling reference | Reject without binding or exposing sensitive values |

The first two rows combine agreed behavior. The rest propose input handling. Preserve [binding tests](../../../crates/pqc_scan_core/tests/migration_source_binding.rs#L59) and [within-input target selection](../../../crates/pqc_scan_core/tests/migration073.rs#L129). Passing internal tests alone does not establish end-to-end SC04 support.
