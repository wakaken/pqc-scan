# v0.6.1 remediation guidance: develop baseline

## 2026-12-08 task102 integrated acceptance

Task102 completes technical verification of all RG01-RG30 and fifteen families/twenty-one language-role subcases on the unchanged final101product source. Actual same-binary KB-only updates, integrated safety/compatibility and the frozen091resource comparisons passed independent correctness/test-adequacy assessment. Earlier final-source workspace/optional-feature and real EN/JA browser evidence remains applicable only within the verified source/input/binary boundaries; new hostile-display browser observations supplement it. [Results](../../../../tasks/102/RESULTS.md) and [independent assessment](../../../../tasks/102/REVIEW.md) retain measurements, individually explained differences and final correspondence. [Task102](../../../../tasks/102/task.yaml) owns completion status. Earlier dated registration/status notes below remain historical. These results neither publish a release nor establish user-environment support, production deployment or unmeasured general OSS quality; held work remains held.

## Baseline and evidence limits

Investigation baseline: develop `6f993143747397ae0b39c649c007e07e2b7b0fb6`.
The source and counts below were checked on 2026-12-06 before creating these documents; the worktree was clean.
This registration changes documentation and task definitions only. No v0.6.1 feature, example execution, product build, corpus scan or browser acceptance has been performed by this registration.
The user requested this directory name, `docs/user/roadmap/v6.1/`; the product milestone is **v0.6.1**. These are implementation-planning documents, not a statement of released support.

## Existing flow and extension points

Paths in this table are relative to the repository root.

| Component | Existing behavior | Missing capability |
| --- | --- | --- |
| `crates/pqc_scan_core/src/recommendation.rs` | Collects language/runtime hints and repository-wide dependency signals; bounded manifest reads | Scoped project declarations, library versions and conflicts instead of the first repository-wide version |
| `crates/pqc_scan_core/src/recommendation/knowledge.rs` | Builds finite premises, queries the selected snapshot, applies only Applicable recommendations, orders by order/record ID, deduplicates external action IDs | Occurrence-bound API/purpose/configuration premises; conditional guidance distinct from missing source identity |
| `crates/pqc_scan_core/src/model.rs` | Public RecommendedAction contains rationale, steps, references and a vector of CodeExample; CodeExample has language/before/after; SourceSnippet retains numbered highlighted source | Applicability and dedicated prerequisite/caution/validation presentation without breaking public struct construction |
| `crates/pqc_scan_core/src/knowledge/presentation.rs` | Projects Message into actions and resolves exact EN/JA variants from the selected snapshot | Guidance supplement bound to the selected recipe and exact action payload |
| `crates/pqc_scan_core/src/pipeline.rs` | Normalizes findings and IDs before advice; attaches snippets; binds public source labels and privacy context | Recommendation context must arrive before advice without changing identity inputs or borrowing unrelated observations |
| `crates/pqc_scan_knowledge/src/` | Immutable snapshots, finite conditions, verified/date-scoped queries, Capability/Migration/Source/Message records, manifests and reference tracing | Reserved remediation fields, direct capability dependencies and admission/fixture policy |
| `crates/pqc_scan_report/src/compact.rs` | Shared EN/JA HTML/Markdown rendering of source, actions and before/after examples | Clear applicability, accessible comparison/copy and direct occurrence-to-example navigation |
| `crates/pqc_scan_report/src/grouping.rs` | Shares the intersection of complete serialized action payloads | Include guidance supplement and locale identity when deciding equivalence |
| `crates/pqc_scan_report/src/json_report.rs` | Serializes the legacy scan result, actions, examples and snippets | Optional remediation projection from ScanDocument |
| `crates/pqc_scan_report/src/sarif_report.rs` | Emits finding messages and up to four action titles in properties | Complete occurrence guidance without SARIF fixes |

`recommendation/languages.rs` is no longer present. Historical language advice now resides in KB records; do not restore a parallel Rust knowledge table.
Source facts and library/configuration references already exist, but they are not uniformly available as recommendation premises. A displayed public label is not proof of a callable API, deployed provider or effective configuration.

## Manifest-bound knowledge inventory

The package has data version `0.6.0`, schema version `1`, assessment catalog version `2.0.0`, reference date `2026-12-02` and 110 declared files.
Counting only manifest-selected curated files yields 3,256 records, all marked verified:

| Kind | Count |
| --- | ---: |
| Algorithm | 175 |
| Detection | 1,612 |
| Assessment | 385 |
| Capability | 254 |
| Migration | 60 |
| Recommendation | 131 |
| Message | 372 |
| Source | 267 |

These are curated-record counts, not all imported identities or a measure of execution-tested examples. A verified record's admission does not prove that its example ran in the proposed v0.6.1 environment.

The 254 capabilities cover OpenJDK, Bouncy Castle Java, Node crypto/WebCrypto, Go, rustls, OpenSSL, pyca cryptography, .NET, PHP sodium and Ruby OpenSSL under specific operation/version/provider/backend/build conditions.
The three version states currently distinguish numeric declarations, unresolved constraints and missing hints. A declaration does not establish installed support.

## Existing before/after examples

`knowledge/curated/messages/recommendations.yml` has 12 localized messages containing example fields: six EN/JA-paired variants with three external action IDs.

| English Message record | External action ID | Content disposition for v0.6.1 |
| --- | --- | --- |
| `action:legacy-advice-10-en` | `java.bouncycastle-pqc` | BC signature fragment; retain only after exact API/fixture validation and narrower selection |
| `action:legacy-advice-11-en` | `java.jca-ml-dsa-ml-kem` | JCA signature fragment; validate new-key lifecycle and signing/verification scope |
| `action:legacy-advice-18-en`, `action:legacy-advice-19-en` | `node.webcrypto.pqc` | JavaScript JWT pseudocode; do not adopt as a working API example |
| `action:legacy-advice-20-en`, `action:legacy-advice-21-en` | `node.webcrypto.pqc` | TypeScript JWT pseudocode; do not adopt as a working API example |

The four JWT variants explicitly describe a placeholder, not an interoperable JWT or Node/WebCrypto API. Their historical existence is not permission to retain pseudocode as a v0.6.1 concrete example. Preserve historical records/evidence while correcting active guidance through the existing reviewed update process.

Message currently expresses one example triplet through its string fields, even though RecommendedAction supports multiple examples. Split independently applicable recipes into separate Messages rather than introducing a second example engine.

## Compatibility and quality evidence

The current selection anchors include rule/category/risk/reference kind, language, scope, dependency ecosystem/name and bounded public labels. It does not uniformly match exact algorithm identity, operation, API, library and configuration format.
Unknown recommendation conditions are skipped; they do not stop later advice. Existing terminal policy suppresses display-text advice and has selected legacy rule stops. New conditional behavior must not weaken those safety properties.

[The v0.6 design](../../../roadmap/v0.6/KB-DESIGN.md), [authoring procedure](../../../../knowledge/README.md) and [task088 results](../../../../tasks/088/RESULTS.md) document the existing KB admission, provenance and compatibility contract.
[The OSS results](../../../quality/oss-corpus/README.md) cover a selected primary 27 and comparison 8 repositories, with several Partial inspections and version-specific observations. Task088 records later source-bound v0.6 comparisons and their limits.
Use applicable source labels, API gaps and configuration coverage to choose cases. Do not combine historical counts from different scanner sources, treat references as runtime use, infer precision/recall from volume, or reactivate held performance studies.

## Required changes

1. Bind advice to a trusted source occurrence and its project-scoped declarations.
2. Separate source/API matching from target deployment prerequisites; emit matched, conditional or strategy guidance honestly.
3. Admit and execute-test the twelve required example families; cover remaining candidates with useful migration strategies.
4. Carry guidance through existing report paths, preserving identity, machine contracts, masking, grouping and bilingual behavior.
5. Prove same-binary data updates and final-source compatibility with the evidence defined in the roadmap.
