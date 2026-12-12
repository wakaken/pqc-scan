# Phase 5 · Proposed architecture for cryptographic uses

[日本語](architecture.ja.md) · [Phase 4 analysis](../gap-analysis.md) · [Development guide](development-guide.md) · [Current architecture](../../architecture.md)

**Initial send and retry count as two uses even when one shared function needs editing.** Keep findings intact and link each business operation to its evidence and change locations.

13 December 2026, baseline `d5006fbf`. This proposal addresses the [15 agreed rules](domain-rules.md). New names illustrate possible internal types. Changes to public APIs, storage formats and the CLI remain unapproved.

## 1 · What counts as a use

Combine the two examples in [SC04](scenarios.md#sc04). An operator confirms two operations in the same production application, both calling one signer.

```mermaid
flowchart LR
  U1["Use U1<br/>Initial send"] --> C1["Caller<br/>send.rs:42"]
  U2["Use U2<br/>Retry"] --> C2["Caller<br/>retry.rs:18"]
  C1 --> L["Change location L1<br/>sign.rs:10"]
  C2 --> L
  L --> F1["Finding F1 · RSA"]
  L --> F2["Finding F2<br/>PKCS#1 v1.5"]
  L --> F3["Finding F3<br/>SHA-256"]
  classDef use fill:#dbeafe,stroke:#3872ab,color:#112f47
  class U1,U2 use
  style L fill:#dcfce7,stroke:#36735a,color:#143b2a
```

Show two rows, each referencing the same three findings. The total remains three findings. Locations are illustrative. Avoid persistent IDs based on line numbers or assuming a finding always identifies the edit site.

| Candidate type | Responsibility and constraints |
|---|---|
| `CryptoUse` | Describe system, environment, operation, role and peer. Distinguish send from retry and signing from verification. Keep tracking the operation across algorithm changes. |
| `EvidenceRef` | Refer to evidence by input format, digest, reference kind and input-local ID. Keep observation, target and finding identities distinct. Never fabricate missing fields. |
| `UseAttribution` | Connect one use and one evidence item with the supported assertion, provenance and scope. Several uses can share evidence. Retain unattributed evidence. |
| `ChangeLocation` | Distinguish callers from edit sites. Uses and edit sites are many-to-many. Keep declarations with unknown locations. |
| `UseAssessment` | Separate static estimates from confirmation. Count confirmed use, confirmed non-use and unconfirmed cases separately. Estimates or planned status alone cannot establish production use. |

**Proposed identity.** Start with explicit operation references within one assessment. Names, keys, line numbers or report groups alone cannot justify merging. For unknown callers show the observation and reason attribution is missing, leaving use counts unconfirmed. Reject invalid references but retain valid ambiguous observations for review. Match across runs only with evidence of consistent scope and identity. Cross-environment totals, who resolves conflicting claims and durable identity remain open.

## 2 · Rust responsibilities and dependencies

[Contexts C1–C6](context-map.md) bound decisions. Keep the crates and start with private logic in [core migration](../../../crates/pqc_scan_core/src/migration/mod.rs). Arrows show data flow. Blue nodes belong to core.

```mermaid
flowchart TB
  E["Existing inspection and saved evidence"] --> A
  I["Validated claims, policies and test records"] --> A
  A["Attribute evidence to uses"] --> B["Assess need and capability per use"]
  B --> C["Options, validation scope and residual risk"]
  C --> D["Compare past assessments"]
  H["Prior result and original conditions"] --> D
  D --> R["pqc_scan_report · presentation"]
  C --> R
  classDef core fill:#dbeafe,stroke:#3872ab,color:#112f47
  class A,B,C,D core
```

| Context | Existing entry point | Proposed changes |
|---|---|---|
| C2 Discovery | [pipeline](../../../crates/pqc_scan_core/src/pipeline.rs), [inventory](../../../crates/pqc_scan_core/src/inventory.rs) | Preserve coverage, limits and asset references. Detectors supply observations without counting business uses. Static scans never execute targets or resolve dependencies. |
| C3 Inventory | [SavedEvidence and Target](../../../crates/pqc_scan_core/src/migration/mod.rs), [binding](../../../crates/pqc_scan_core/src/migration/context.rs#L338) | Attribute validated inputs in private `migration::attribution`. Preserve existing binding and never expand claim scope implicitly. |
| C1 Policy | [knowledge](../../../crates/pqc_scan_core/src/migration/knowledge.rs), [ClaimSet](../../../crates/pqc_scan_core/src/migration/context.rs#L169) | Separate standards, internal policy and goal month. Track organizational revisions, scope and effective date independently of evaluator versions. |
| C4 Assessment | [decision](../../../crates/pqc_scan_core/src/migration/decision.rs#L952) | Preserve target decisions. For each use distinguish need, missing inputs, local capability, peer support, deadline slack and HNDL margin. Maximum severity alone cannot represent them. |
| C5 Options | [Candidate](../../../crates/pqc_scan_core/src/migration/decision.rs#L84) | Allow multiple options per use. Show blockers, unknowns, tests and next actions per option. Organizations authorize the route. |
| C6 Validation and comparison | [diff](../../../crates/pqc_scan_core/src/diff.rs#L142), [version checks](../../../crates/pqc_scan_core/src/migration/decision.rs#L460) | Use inventory changes as evidence. Distinguish test execution from applicability and original reproduction from reassessment under changed conditions. |

CLI and browser collect inputs and share core decisions. Reserve [display groups](../../../crates/pqc_scan_report/src/migration_view.rs#L132) for presentation. Core remains independent of CLI and reports. Fixing business attribution during detection would impede reassessment from saved evidence. Grouping only in presentation risks different counts across outputs.

## 3 · Reproducibility

- Fix the assessment date as input. Trace evidence references, scope, claim validity, applicable provisions, knowledge, detection rules, evaluator versions, duration sources and assumptions. Preserve the original result.
- For [SC14](scenarios.md#sc14), defer reproduction when original policy is missing. A new result is possible if new policy inputs exist. Explain any rescan needed rather than inferring new detector outcomes from old findings alone.
- For [SC10](scenarios.md#sc10), record reviewer, date, conditions and configuration differences for equivalence. Never manufacture production execution. Distinguish recommended tests, execution, success and conditional applicability.
- Preserve bounded reads, path constraints and redaction. Exclude private keys and credentials from history. Deduplicate references and return results in stable order regardless of input order. Storage, retention and input count limits require separate design.

## 4 · Implementation order and open decisions

See [Phase 4 priorities](../gap-analysis.md) and the [verification guide](development-guide.md).

1. **Use identity.** First exercise SC04 with synthetic core inputs. Specify callers and change locations explicitly. Distinguish unknown, duplicate and invalid references. Defer automatic caller analysis and new input formats. This internal step leaves the user-facing feature incomplete.
2. **Assessment conditions.** Decide who supplies attribution, how environments and runs correspond, and which policy versions and evidence to retain. Preserve existing v1 identifiers and public structures. Consider additional versioned input and output only when external integration requires it.
3. **Timing and capability.** After inputs are defined, timing and validation can proceed independently. Duration estimation, seconds versus calendar months, HNDL thresholds and equivalence expiry remain open. Defer calculations with insufficient evidence.
4. **History and presentation.** Verify reproducibility and explanations. Compare counts and reasons on identical CLI and browser inputs. Regression-test existing CLI behavior, schemas, references, ordering and exit codes.

Follow [project constraints](../../../AGENTS.md) for human review before high-risk architectural changes, underspecified cryptographic changes, potentially incompatible rules or storage-format changes.
