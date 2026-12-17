# Phase 3 · Counting uses and assessing change

[日本語](domain-rules.ja.md) · [Decisions](README.md) · [Decision table](decision-tables.md) · [Scenarios](scenarios.md)

**Initial send and retry count as two uses. A shared signer has one change location.** Track operations separately from code edits. See [SC04](scenarios.md#sc04).

13 December 2026. The [product vision](../product-vision.md), Phase 2 Q1–Q3 and Phase 3 items 1–9 establish 15 agreed rules for the future product. Details marked open or proposed remain outside this agreement.

UC identifies [goals](use-cases.md), [M identifies models](domain-model.md), [EX identifies examples](object-models.md). R points to [current specifications, code and tests](../domain-rules.md). It does not demonstrate implementation or passing tests for these rules.

## Discovery and inventory

| Rule | Status | Decision and invariant | References | Cases |
| --- | --- | --- | --- | --- |
| DR-DISC-001 | Agreed | Report coverage separately from detections. Distinguish excluded, unsupported, failed, partial and complete inspection. Explain gaps. Zero detections cannot establish safety. | UC1 EX1 R01/R02/R06 | DT01 |
| DR-ASSET-001 | Agreed | Count certificates and public keys separately. Two distinct certificates sharing one public key count as two certificates and one key. Link the key to both certificates. | UC2 EX3 R09 | DT02 |
| DR-USE-001 | Agreed | Count independent implementations of signing on send and retry separately even for the same application, recipient, purpose and algorithm. Do not transfer a fix between them. | UC2 EX2 Q1 | DT03 |
| DR-USE-004 | Agreed | Even when initial send and retry call the same signing function, report one entry per operation. Both reference the same location to change. | UC2 Q1 | DT17 |
| DR-USE-002 | Agreed | When several rules identify cryptographic components of the same signing operation within one business process, count one use and retain each finding as supporting detail. Line numbers alone cannot establish identity. | UC2 EX2 R04/R13 | DT04 |
| DR-USE-003 | Agreed | Estimate likelihood of use through static analysis and show the basis. Confirm use or non-use through an operator declaration or operational evidence for the environment and configuration. An estimate alone establishes neither. Retain findings. | UC2 EX2 M1 | DT05 |

## Need and urgency

| Rule | Status | Decision and invariant | References | Cases |
| --- | --- | --- | --- | --- |
| DR-NEED-001 | Agreed | Separate standards status, applicable deadline and desired date. Record policy version, scope and assessment date. Report urgency independently of change capability. | UC3 EX7 R14 | DT06 |
| DR-NEED-002 | Agreed | Assess algorithm, parameters, operation and scope against both NIST guidance and internal policy. Show each conclusion, any differences and why migration is needed. Identify missing evidence when applicability is uncertain. Grant no blanket exception for archived signatures. | UC3 EX4 IR | DT06, DT07, DT08, DT18, DT20 |
| DR-TIME-001 | Agreed | Prefer the organization’s duration estimate. Use the pqc-scan estimate when none is supplied. Show the selected duration and source. At month ends subtract duration from remaining months for slack and from the deadline for the latest start estimate. Defer both if either input is unknown. Report known missed deadlines separately. | UC3 EX7 R14 | DT09, DT19, DT21 |
| DR-TIME-002 | Agreed | Assess HNDL exposure qualitatively from confidentiality lifetime. When inputs permit, compare time margins across the organization’s quantum threat scenarios using migration duration. Explain which assessments are unavailable and why. | UC3 EX4 IR | DT10, DT22, DT23, DT24 |

## Change capability and verification

| Rule | Status | Decision and invariant | References | Cases |
| --- | --- | --- | --- | --- |
| DR-CAP-001 | Agreed | Assess signing and verification separately. No peer response means unknown. Show dependencies and leave the route decision to the organization. | UC4 EX2 Q2 | DT11 |
| DR-CAP-002 | Agreed | For each use, configuration and option, assess ease of change, external dependencies, security, service continuity and test status. Show evidence, blockers, unknowns and next actions. Assess future changes independently of this migration’s outcome. | UC4/UC5 EX5 CS | DT12, DT16, DT25 |
| DR-VERIFY-001 | Agreed | Apply staging evidence to production only for conditions a reviewer confirmed equivalent. Preserve the original execution environment and result. Never record this as a production test. | UC6 EX6 Q3 | DT13, DT16 |
| DR-VERIFY-002 | Agreed | Compare findings before and after migration alongside declarations, operational records and tests. Assess production deployment, actual use, interoperability, retirement and reasons for continued use against each migration condition and policy. Missing findings alone cannot prove completion. Report residual risks and gaps. The organization decides closure and risk acceptance. | UC6 EX6 M3 | DT14, DT26 |
| DR-DIFF-001 | Agreed | Compare findings, assets, uses and migration status. Explain changes with evidence. Use saved evidence to reproduce the original assessment or reassess under changed conditions. Distinguish both from the original. Explain limits on comparison, reproduction or reassessment and identify any investigation needed. | UC7 EX7 R11/R12 | DT15, DT27, DT28, DT29 |

## How the sources apply

- [IR · NIST IR 8547](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf) §§2.2, 4.1–4.2, Tables 2 and 4 inform DT07 for covered quantum-vulnerable signatures and key establishment. Check application guidance and agency deadlines separately.
- [CS · NIST CSWP 39-upd1](https://nvlpubs.nist.gov/nistpubs/CSWP/NIST.CSWP.39-upd1.pdf) Chapters 3–5 inform interoperability, implementation changes and organizational inventory. Counting, schedule calculations and equivalence reviews are product choices.

## Reading assessment history

As in [SC14](scenarios.md#sc14), align subjects and inspection scope. Identify changes in code, configuration, detection rules, cryptographic knowledge, internal policy, declarations, tests or assessment date. When several inputs change, distinguish observed differences from causes that cannot be isolated.

## Open decisions and recommendations

- **Reproduction records.** Retain evidence references, versions and dates of applicable inputs to support later verification. Storage format and retention remain open.

- **Across environments.** Show separate environments and defer totals until identity is confirmed. Identical code may have different configurations.
- **Competing priorities.** Show business impact, schedule shortfall and confidentiality concerns together. Leave ordering to the organization until weights have a basis.
- **Equivalence validity.** Record reviewer, date, operation, peer, versions and relevant configuration differences. Recheck relevant changes to avoid stale conclusions. Required fields and expiry remain open.

<a id="v07"></a>

## v0.7 · Agreed Cryptographic Dependency Graph requirements

Agreed on 15 December 2026. Q1–Q3 here are local to the v0.7 review. See the [decision table](decision-tables.md#v07) and [payment scenarios](scenarios.md#v07).

| Agreement | Decision and invariant | Decision row |
|---|---|---|
| v0.7 Q1 · Scheme search and reverse traversal | A scheme name search lists specification sites including signing and verification. Reverse traversal from a setting follows only paths referencing that definition. Equal scheme names alone never connect paths. | DT30 |
| v0.7 Q2 · Initial call analysis | Start with statically identifiable direct JS/TS calls. Prioritize relative imports, shared signing functions and constant references. Leave dynamic calls and ambiguous references unresolved. | DT31 |
| v0.7 Q3 · Missing business declarations | Show statically established relationships in the graph even without declarations. The actual number of business uses remains unknown. Caller counts cannot establish use counts or production activity. | DT32 |
