# v0.7 Cryptographic Dependency Graph roadmap

[日本語](ROADMAP.ja.md) · [Implementation plan](IMPLEMENTATION-PLAN.md) · [Domain model](../../domain/to-be/domain-model.md#v07)

**15 December 2026 · R1–R3 agreed**
In addition to [Q1–Q3](../../domain/to-be/domain-rules.md#v07), the implementation directions below are agreed. Stage 2 storage and limits have also been reviewed.

[Scan and explore](../../user/REPORTS.md#crypto-graph) · [Add declarations](../../user/SAVED-EVIDENCE.md#crypto-graph) · [Implementation boundaries](../../architecture.md#optional-cryptographic-dependency-graph)

## Decisions for users

When changing payment signatures, developers can inspect the setting and signer as edit candidates and check initial send and retry separately for regressions. Starting from initial send, they can follow the signer to the cryptographic API and library, and to the setting and scheme. Business owners can check production retry separately from partner acceptance.

Use the same [five payment files](../../domain/to-be/object-models.md#v07) throughout. Searching by scheme, tracing a setting backwards and attributing business uses answer different questions.

| Agreement | Acceptance criterion | Stages |
|---|---|---|
| Q1 · DT30 | RS256 appears at two specification sites, `config.ts:1` and `verify.ts:3`. Reverse traversal from ALG at the former reaches `signToken`, `send` and `retry`, excluding the latter. | 1–3, 5 |
| Q2 · DT31 | Resolve two direct JS/TS calls. With dynamic or ambiguous retry, resolve only initial send and show where and why retry stopped. | 1–3, 5 |
| Q3 · DT32 | Both callers and paths to the setting appear without declarations. Business use count and production status are unknown. | 1–5 |
| SC04 and SC05 · Preserve existing decisions | Adding declarations gives two registered uses, one confirmed in production, one shared signer and one signing setting. Partner support remains unknown without a reply. | 4–5 |

[Decision table](../../domain/to-be/decision-tables.md#v07) · [Scenario variations](../../domain/to-be/scenarios.md#v07) · [Existing use assessment](../../domain/to-be/phase-6-11.md)

## Delivery sequence

| Stage | Reviewable result | Exit criterion |
|---|---|---|
| 0 · Baseline and boundaries | Map existing findings and observations to additional evidence needed for paths | Expectations for the five files, comparison baseline and analysis scope are clear. |
| 1 · Demonstrate paths | In-memory forward and reverse traversal without declarations | Distinguish name matches, dynamic calls and missing evidence. Review feasibility here. |
| 2 · Export static graph JSON | An opted-in scan produces a graph with evidence and coverage | Check targets and evidence without changing existing output. |
| 3 · Explore in HTML | Search by scheme, trace a setting backwards and open evidence for a relationship | An offline browser produces the same answers as JSON without declarations. |
| 4 · Reconcile business declarations | Add uses, confirmations and peers to the same scan and trace forward from operations | Adding and removing declarations preserves static paths. Confirmations vary independently by use. |
| 5 · Product acceptance | English and Japanese guidance, compatibility, safety and performance evidence, independent assessment | The final source passes all criteria with no unexplained differences or outstanding required checks. |
| 6 · Practical OSS coverage | Inspect unmatched observations, scheme settings and callers | Compare traced and incorrect calls on the same seven projects and verify rendered reports and regressions. |

Stages 0 and 1 establish feasibility. Use the reviewed I/O contract in stage 2. Stages 3 and 4 consume the same stage 2 result. Start with stage 3 to evaluate the experience without declarations. Stage 5 verifies both workflows together. Schedule and effort remain unestimated.

## Scope

- Begin with relative ESM imports, direct calls, shared signers, constant references and explicit scheme specifications in selected JS/TS files. Include the independent verification setting in search.
- Reference existing findings, observations and declarations. Distinguish static relationships, declarations, production confirmation and general KB knowledge. People decide what to edit and contact partners.
- Exclude execution of scanned files, external queries, package resolution, complete call analysis across languages, automatic impact conclusions, ease-of-change scores, automatic fixes, graph databases and LLMs.
- This plan defers graph diffs across runs, persistent identity decisions and a redesign of declaration entry. Preserve inventory and use comparisons.

## Agreed implementation directions

- **R1 · Initial coverage.** Start with the JS/TS `jsonwebtoken` payment example, covering signing and verification specifications, both traversal directions and evidence.
- **R2 · Output and reuse.** Produce independent graph JSON and offline HTML paired with the inventory only on explicit request. Use matching files from one scan to add declarations later.
- **R3 · Inferences.** Traverse only supported relationships by default. Show inferences and unresolved references with stop reasons, including coverage limitations in reverse results.


## Phase 6 · Reduce gaps in real projects

The 15 December 2026 sample covers 35 files from seven projects. The baseline traced 6 of 19 signing and verification API calls and 2 of 15 cross-file calls. All 12 emitted relationships were correct. No path reached a scheme specification. Eight of 13 missed API calls had no stop on the same line.

The [implementation plan](IMPLEMENTATION-PLAN.md#phase-6) starts with unmatched detections (P0), then extends analysis of settings, callers and verification (P1) and filters unresolved sites (P2). Keep ambiguous references unresolved. Static links alone cannot establish business usage or production activity.

**Reassessment.** API coverage rose from 6/19 to 19/19 and cross-file coverage from 2/15 to 13/15. Scheme specifications increased from zero to nine. We found zero incorrect links in either run. Two freeCodeCamp calls remain unresolved because the imported extension differs from the sampled definition. These results apply only to the frozen sample.

## Additional source languages (16 December 2026)

Phase 0–6 measurements retain their original JS/TS scope. The [language-specific coverage](../../user/REPORTS.md#crypto-graph) now includes Java, Go, Python, Rust, Ruby, PHP, C#, C and C++. Use the [multi-file cases](../../../crates/pqc_scan_detectors/tests/fixtures/graph-languages.json) to check generic detections, direct and reverse paths and reassessment separately. Preserve DT30–DT32 for independent specifications, unresolved dispatch and undeclared use counts.
