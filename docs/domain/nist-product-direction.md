# Product vision rationale and examples

[日本語](nist-product-direction.ja.md) · [Product vision](product-vision.md) · [Problem domain](problem-domain.md) · [Current comparison](problem-comparison.md) · [Implementation map](implementation-mapping.md)

13 December 2026. Baseline `d5006fbf`. The [product vision](product-vision.md) records the purpose and responsibilities agreed in Phase 1. This document explains the NIST rationale. Suggested fields and acceptance examples remain proposals. This document does not certify NIST conformity.

## NIST basis

| Primary source | Substance | Proposed implication |
|---|---|---|
| [IR 8547 final](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf) (October 2026), sections 2.2, 3, 4.1–4.2, tables 2–8 | Transition conditions depend on use, technology layer, protection lifetime and applicability. NIST plans to deprecate the vulnerable public-key signatures and key establishment covered by tables 2 and 4 after 2030 and disallow them after 2035 under its standards and guidelines. | Distinguish application-specific acceleration, deadlines for particular US federal systems and organizational policy. Do not transfer those tables to symmetric cryptography or hashes. |
| [CSWP 39-upd1](https://nvlpubs.nist.gov/nistpubs/CSWP/NIST.CSWP.39-upd1.pdf) (updated June 29, 2026), executive summary, sections 3–5, figure 3 | Changing cryptography while maintaining security and operations involves protocol interoperability, implementation mechanisms, governance, suppliers and continuing review. | A completed PQC transition does not establish capacity for the next change. Track mechanisms, dependencies, tests and remaining constraints separately. |

## 1 · What should anchor the model?

**Anchor the model in a cryptographic use and evaluate each change scenario separately.** Describe a use through system, environment, protected interest, purpose, role and peer. Its business role can survive replacement of the algorithm. Matching names or source positions alone cannot establish continuity.

| Two questions about one use | PQC migration | Crypto agility |
|---|---|---|
| Question | What concerns apply, and what must change by when? | Can this particular change preserve security and operations? |
| Unit | Use × applicable policy × evaluation time | Use × change scenario × environment and time of validation |
| Output | Basis, urgency, options, planning window, unknowns | Affected components, peers, blockers, demonstrated scope and missing tests |

**Example.** The payment provider signs payment instructions and the recipient verifies them. Treat these as separate uses. Check acceptance of new signatures, cessation of new signing with the old scheme and verification of archived instructions separately. Establish any permission to process historical data from the applicable rule. The legacy-use definition in IR 8547 section 4.1 alone grants no exception.

## 2 · Which information should the product handle?

Start with available evidence and expose gaps. The following fields need not all be mandatory at first review.

| Information | Current foundation | Proposed extension or clarification |
|---|---|---|
| Use and evidence | [Observations and assets](domain-model.md), system claims | Reconcile environment, protected interest, role and peer. Keep observations, declarations, inference and practical validation distinct. Preserve conflicts. |
| Policy and time | [IR 8547 source entry](../../knowledge/curated/sources/primary.yml#L135), [deadline and lead time](../../crates/pqc_scan_core/tests/migration069.rs#L158) | Record edition, section, scheme, parameters, purpose, scope and evaluation date. Separate standards status, adopted deadline and desired month. |
| Protection and impact | [Claims](../../crates/pqc_scan_core/src/migration/context.rs#L169) include criticality, confidentiality lifetime, historical ciphertext and signature verification lifetime | Consider collection today and decryption later for long-lived secrets. For signatures, examine verification lifetime and verifier update constraints. |
| Change scenario | [Support claims](../../crates/pqc_scan_core/src/migration/context.rs#L125) cover runtime, provider, peer, PKI and more | Describe configuration, code, hardware or supplier changes from current to candidate configuration. Capture dependencies, versions, lead time and size or downtime limits. |
| Validation and remaining risk | [Inventory comparison](../../crates/pqc_scan_core/tests/inventory_diff.rs#L63) can retain unresolved absences | Link configurations, dates, interoperability, performance, continuity, downgrade resistance and residual uses to test records. Distinguish untested from failed. |

**Planning dates.** Subtract estimated lead time from an applicable deadline to suggest the latest start. For an illustrative internal deadline at the end of December 2030 and 18 calendar months of work, this is the end of June 2029 without contingency. Keep unresolved applicability visible and never substitute a [goal month](../../crates/pqc_scan_core/tests/migration_configuration.rs#L122) for a deadline.

## 3 · Where should product responsibility end?

**Cover discovery through evidence-based reassessment after a change.** The product can preserve evidence for subsequent reviews without approval authority or production access.

| Stage | Product support | Organization or external tooling |
|---|---|---|
| Discovery (P01–P03) | Surface assets, possible uses, coverage limits and unknown dependencies | Reconcile registers and confirm deployments, owners and partners |
| Planning (P04–P05) | Explain applicability, urgency, options, blockers and required checks | Decide policy, budget, order and supplier agreements |
| Change (P06) | Export affected uses and evidence needed to start or close work | Authorize changes, test, manage keys, deploy and accept exceptions |
| Review (P07) | Report differences, validated scope, residuals and unknowns. Enable review when policy changes or evidence expires | Confirm production behavior, accept residual risk and decide closure |

Keep scanning static, refer to external test results and keep explicit endpoint probes separate. Collect no private keys or credentials. Show scope and unknown counts in place of an enterprise maturity score. For example, among ten production signing paths, six passed interoperability tests, one failed and three remain untested.

## First acceptance examples

These proposed cases vary one input at a time from [R13–R15, R19](domain-rules.md) and [O5](object-models.md).

| Condition | Expected explanation |
|---|---|
| Long-term confidentiality is needed and the peer lacks support | Preserve priority and identify the peer blocker and follow-up. |
| Only the support declaration changes to positive | Reassess readiness. Interoperability remains unverified. |
| The new scheme passes testing but new use of the old scheme cannot be stopped | Record both the successful test scope and residual old use. |
| PQC is deployed but another change requires hardware replacement | Show achieved migration and the constraint on the next change together. |
| Policy changes while saved evidence remains identical | Attribute the reassessment difference to policy revision without implying new inspection or deployment. |

**Open before implementation.** Who establishes policy applicability, what evidence qualifies for the same tested configuration and who confirms continuity across runs? Initially assign these checks to the organization’s policy owner, test lead and system owner respectively, keeping unsupported conclusions open.
