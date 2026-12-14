# Phase 6 · Implementation roadmap by cryptographic use

[日本語](phase-6-roadmap.ja.md) · Approved implementation sequence.<br/>
2026-12-13 · `codex/domain-model-baseline` · `8ba0789`

Start with 01 to establish what to count when send and retry share a function. The existing Target selects within a saved input. Neither input digest nor line number establishes business identity.

## Sequence and decisions

Follow the [vision](../product-vision.md) and [model](domain-model.md). Protect the two supported rules in 02 and address eleven partial and two unconfirmed rules from the [gap analysis](../gap-analysis.md). There are no crate changes since its baseline `d5006fbf`. These classifications do not establish test results.

**01 → 02 → 03 → 04 → [05 → 06 and 07 → 08 → 09] → 10 → 11**. Unit 02 can start independently. Either sequence after 04 can go first. Units are proposed review boundaries. Units 01–10 verify internal behavior, covering their part of shared scenarios. Unit 11 establishes product acceptance.

Follow the [approved design direction](architecture.md). C1–C6 describe responsibilities. Links identify change and regression starting points under src in the corresponding pqc_scan_* crate. M denotes core/migration. No new crate, shared framework, automatic caller analysis or universal language support is assumed.

| Decision point | Open questions and interim scope |
|---|---|
| G1 · Before real inputs in 03 and history design in 04 | Resolve attribution ownership, inference levels, conflicting claims, cross-environment totals, cross-run matching, durable identity and evidence to retain. Use explicit single-evaluation examples and defer ambiguous matches. |
| G2 · Before applying 05 and 06 to real data | Resolve automatic estimation, seconds to calendar months, non-month-end dates and qualitative HNDL thresholds. Keep 24 months and ten years fixture-specific. Defer unsupported calculations and avoid fixed priority scores. |
| G3 · Before applying 08 across environments | Review required equivalence records, reviewer, configuration differences, expiry and recheck conditions. Use only explicit fixture conditions. |
| G4 · Before persistence or external integration | Identify records in 04. Review retention, limits, versioning, need for additional interfaces and compatibility before persistence in 10 or integration in 11. Until approval, use in-memory fixtures and keep product acceptance open. |

Obtain human review before high-risk architecture changes, underspecified cryptographic changes, potentially incompatible rule changes or storage format changes. Keep criteria depending on unresolved decisions open.

## Implementation units

### 01 · Shared signers and components

M1 · C3 · Requires —<br/>
DR-USE-002 DR-USE-004 · DT04 DT17 · SC04

[`M/mod.rs`](../../../crates/pqc_scan_core/src/migration/mod.rs), [`M/context.rs`](../../../crates/pqc_scan_core/src/migration/context.rs), [`M/native.rs`](../../../crates/pqc_scan_core/src/migration/native.rs)

- **Purpose and reuse**　Keep SavedEvidence and bind checks. Link explicit operations, callers, change sites and evidence many-to-many within one evaluation. Keep attribution private if extracted.
- **Tests**　Use synthetic cases with three findings for one operation, two for a shared signer and three in the combined case. Reverse and duplicate links, omit callers and inject foreign, absent or wrong-kind IDs.
- **Exit criteria**　One use alone, two uses sharing one site otherwise. Each resolves all components in stable order without mutating originals. Keep ambiguous evidence uncounted and reject invalid references safely.

### 02 · Protect coverage and asset identity

M1 · C2/C3 · Requires —<br/>
DR-DISC-001 DR-ASSET-001 · DT01 DT02 · SC01 SC02

[`core/pipeline.rs`](../../../crates/pqc_scan_core/src/pipeline.rs), [`core/diagnostic.rs`](../../../crates/pqc_scan_core/src/diagnostic.rs), [`core/inventory.rs`](../../../crates/pqc_scan_core/src/inventory.rs)

- **Purpose and reuse**　Extend tests around CoverageSummary, DER certificate and SPKI key identities and subject_key links.
- **Tests**　Rescan after a failed read with zero findings both times. Contrast excluded, unsupported and partial cases. Compare shared keys with matching names only and update K1 alone.
- **Exit criteria**　Explain gaps and completion without a safety verdict. Both certificates resolve to one key and back only with proven sharing. K2 remains unchanged.

### 03 · Distinct uses and operational confirmation

M1 · C3 · Requires 01 + 02<br/>
DR-USE-001 DR-USE-003 · DT03 DT05 · SC03 SC05

[`M/context.rs`](../../../crates/pqc_scan_core/src/migration/context.rs), [`M/decision.rs`](../../../crates/pqc_scan_core/src/migration/decision.rs), [`M/mod.rs`](../../../crates/pqc_scan_core/src/migration/mod.rs)

- **Purpose and reuse**　Reuse scope and freshness. Separate inference from confirmation by operation, role, environment and configuration. Retain declarations without a known site.
- **Tests**　Change send alone. Add operation, retirement and missing configuration evidence to three detections, then remove retirement evidence. Exercise planned, expired and conflicting claims.
- **Exit criteria**　Keep two uses and leave retry untouched. Retain three findings with one confirmed use. Removing retirement evidence restores unknown. Inference alone cannot confirm use. Check the partner in 07.

### 04 · Evaluation inputs and migration need

M2 · C1/C4/C6 · Requires 03<br/>
DR-NEED-001 DR-NEED-002 DR-DIFF-001 · DT06 DT07 DT08 DT18 DT20 DT27 · SC06 SC07 SC11 SC14

[`M/technical.rs`](../../../crates/pqc_scan_core/src/migration/technical.rs), [`M/knowledge.rs`](../../../crates/pqc_scan_core/src/migration/knowledge.rs), [`M/context.rs`](../../../crates/pqc_scan_core/src/migration/context.rs), [`M/decision.rs`](../../../crates/pqc_scan_core/src/migration/decision.rs)

- **Purpose and reuse**　Reuse technical facts, parameters, purpose and claims. Track date, scope, evidence, claim validity, standard and corporate policy versions and effective dates, knowledge, detector and evaluator versions.
- **Tests**　Test both sides of the 2030 and 2035 year ends for DT07, symmetric use, historical verification, an internal 2028 deadline, unknown scope, no requirement, a preference-only change and missing old policy.
- **Exit criteria**　Return pre-deprecation, deprecated, deprecated and disallowed for eligible rows. Explain earlier deadlines and gaps. Avoid transfer across purposes. Preferences leave deadlines and capability intact. Flag missing versions for replay in 10.

### 05 · Duration and deadline margin

M2 · C4 · Requires 04<br/>
DR-TIME-001 · DT09 DT19 DT21 · SC07 SC11 SC12

[`M/context.rs`](../../../crates/pqc_scan_core/src/migration/context.rs), [`M/decision.rs`](../../../crates/pqc_scan_core/src/migration/decision.rs)

- **Purpose and reuse**　Preserve existing seconds logic. Take the enterprise estimate first, otherwise the product estimate. Record provenance and subtract months from both remaining months and the deadline at month end.
- **Tests**　With six months left test nine, six, four and unknown duration, missing deadline, continued use the day after expiry without exception and all SC12 estimates.
- **Exit criteria**　Margins are −3, 0, +2 months or pending. SC12 yields −12 or +12 months and latest starts at December end 2026 or 2028. Withhold both for missing inputs while preserving known overdue status.

### 06 · Future decryption exposure (HNDL)

M2 · C4 · Requires 05<br/>
DR-TIME-002 · DT10 DT22 DT23 DT24 · SC08 SC13

[`M/technical.rs`](../../../crates/pqc_scan_core/src/migration/technical.rs), [`M/context.rs`](../../../crates/pqc_scan_core/src/migration/context.rs), [`M/decision.rs`](../../../crates/pqc_scan_core/src/migration/decision.rs)

- **Purpose and reuse**　Use key establishment evidence, confidentiality lifetime and duration from 05. Separate qualitative assessment from threat horizon minus lifetime and migration duration.
- **Tests**　Test certificate alone, missing lifetime, missing duration or horizon, and a fixture with ten years of protection, two to migrate and horizons of ten, twelve and fifteen years.
- **Exit criteria**　Request missing key establishment and withhold both assessments without lifetime. Allow qualitative-only results with sufficient evidence and criteria. Margins are −2, 0 and +3 years. Internal margin and qualitative result stay fixed.

### 07 · Capability by party and option

M3 · C4/C5 · Requires 04<br/>
DR-CAP-001 DR-CAP-002 · DT11 DT12 · SC03 SC09

[`M/context.rs`](../../../crates/pqc_scan_core/src/migration/context.rs), [`M/decision.rs`](../../../crates/pqc_scan_core/src/migration/decision.rs)

- **Purpose and reuse**　Reuse Support, Candidate and make_candidates prerequisites. Preserve Readiness and assess means, safety, continuity and dependencies per use, configuration and option.
- **Tests**　Change partner silence to explicit non-support. Compare blocked upgrade, uncertain replacement delivery and fully supported but untested options.
- **Exit criteria**　SC03 shows capable send, unsupported retry and initially unknown partner. Local capability and urgency stay fixed. Explain blockers, alternatives, contacts and tests without approving the route.

### 08 · Test scope and future adaptability

M3 · C4/C5/C6 · Requires 07<br/>
DR-CAP-002 DR-VERIFY-001 · DT13 DT16 DT25 · SC09 SC10

[`M/context.rs`](../../../crates/pqc_scan_core/src/migration/context.rs), [`M/decision.rs`](../../../crates/pqc_scan_core/src/migration/decision.rs)

- **Purpose and reuse**　Reuse configuration binding and candidate recommendations. Keep execution environment and outcome separate from reviewed equivalent conditions and destination.
- **Tests**　Test matching version alone, reviewed condition one only, failure, no run and connectivity success with untested load, rollback and unknown next candidate.
- **Exit criteria**　Apply only the reviewed condition, leave condition two pending and production untested. Separate failure from unknown and identify further tests and supplier questions.

### 09 · Residual risk after change

M3 · C6 · Requires 08 + 04<br/>
DR-VERIFY-002 · DT14 DT26 · SC10

[`core/diff.rs`](../../../crates/pqc_scan_core/src/diff.rs), [`M/context.rs`](../../../crates/pqc_scan_core/src/migration/context.rs), [`M/decision.rs`](../../../crates/pqc_scan_core/src/migration/decision.rs)

- **Purpose and reuse**　Combine compare inventory deltas with deployment, use, interoperability and cessation evidence and purpose-specific policy from 04.
- **Tests**　Change old signing from ten to zero and new signing from zero to ten with five old verifications. Vary operational evidence and satisfied, failed or unknown permissions.
- **Exit criteria**　Deltas alone leave use and cessation unknown. Explain allowed retention, action needed or uncertainty. Surface key retirement and unintended rollback questions. The organization decides completion.

### 10 · Replay, reassessment and attribution of change

C6 · Requires 06 + 09<br/>
DR-DIFF-001 · DT15 DT27 DT28 DT29 · SC07 SC14

[`core/diff.rs`](../../../crates/pqc_scan_core/src/diff.rs), [`M/mod.rs`](../../../crates/pqc_scan_core/src/migration/mod.rs), [`M/knowledge.rs`](../../../crates/pqc_scan_core/src/migration/knowledge.rs), [`M/decision.rs`](../../../crates/pqc_scan_core/src/migration/decision.rs)

- **Purpose and reuse**　Reuse saved evaluation and version checks. Add duration sources, assumptions, options, test and equivalence evidence to 04 inputs. Compare detections, assets, uses and migration state.
- **Tests**　Exercise E7 replay, policy change alone, missing old version, missing key establishment, mismatched scope, multiple changes and rescan after adding a rule with code and scope fixed.
- **Exit criteria**　Keep the original deadline unset. Missing old policy blocks replay independently of a new three-month shortfall computed without rescanning when evidence suffices. Explain incomparable scope, unknown causes and needed investigation. More detections do not imply new use.

### 11 · Product acceptance

[Approved use-level I/O](phase-6-11.md) · [User guide](../../user/SAVED-EVIDENCE.md)

C1–C6 · Requires 10 + G4<br/>
All 15 rules in 01–10 · DT01–DT29 · SC01–SC14

[`cli/context_command.rs`](../../../crates/pqc_scan_cli/src/context_command.rs), [`cli/assess_command.rs`](../../../crates/pqc_scan_cli/src/assess_command.rs), [`cli/serve_migration.rs`](../../../crates/pqc_scan_cli/src/serve_migration.rs), [`report/migration_view.rs`](../../../crates/pqc_scan_report/src/migration_view.rs), [`report/migration_report.rs`](../../../crates/pqc_scan_report/src/migration_report.rs), [`report/migration_html.rs`](../../../crates/pqc_scan_report/src/migration_html.rs), [`report/migration_markdown.rs`](../../../crates/pqc_scan_report/src/migration_markdown.rs), [`report/migration.js`](../../../crates/pqc_scan_report/src/migration.js), [`core/migration/uses`](../../../crates/pqc_scan_core/src/migration/uses/mod.rs), [`report/use_report.rs`](../../../crates/pqc_scan_report/src/use_report.rs), [`cli/serve-uses.js`](../../../crates/pqc_scan_cli/src/serve-uses.js)

- **Purpose and reuse**　Connect approved inputs and views through existing paths. Share core decisions. Keep counting and deadline decisions out of display grouping and JavaScript.
- **Tests**　Compare CLI and browser with identical evidence, declarations, versions and date. Follow both SC04 rows to the same site and components. Regress old and malformed inputs, existing outputs and reload.
- **Exit criteria**　Counts, reasons, unknowns and references agree across applicable paths for every decision. Preserve contracts, verify rendered interactions in a browser and synchronize both user guides.

## Exit criteria for every unit

- Check [rules](domain-rules.md), [decisions](decision-tables.md), [scenarios](scenarios.md) and the [development guide](development-guide.md). Retain core migration_source_binding and migration073 in 01 and applicable migration068, migration069 and migration_configuration tests from 03 onward. Preserve SC01, SC02, finding IDs, ordering and reference integrity throughout.
- Compare [saved v1 input](../../user/SAVED-EVIDENCE.md) reads, existing assessment v1 and v2 contracts, CLI arguments, defaults, exit codes, public APIs, machine formats and errors against baseline. Static scanning never executes targets or resolves dependencies. Reassessment never recollects or connects. Maintain bounded reads, path and symlink boundaries and redaction. Keep secrets out of history and diagnostics.
- Follow [verification requirements](../../agent/VERIFICATION.md) on integrated source for targeted tests, fmt, workspace tests, Clippy, applicable builds, optional features and changed user paths. Apply [rendered browser checks](../../agent/REPORTS.md) to presentation changes. Record changes, configuration, commands, exits and gaps. Obtain independent assessment of correctness and test adequacy. Missing required checks keep the unit open.
