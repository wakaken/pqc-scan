# Phase 2 · Reviewing cryptographic uses and changes

[日本語](README.ja.md) · [Agreed vision](../product-vision.md) · [Current model](../domain-model.md)

**13 December 2026 · Three directions confirmed.** A payment example shows reporting, evaluation units and test applicability. The outputs illustrate intended behavior.

## How a payment instruction travels

1. **The payment provider (sender)** creates an instruction to transfer ¥10,000 to an account. It uses its private key to create a digital signature and sends both the instruction and the signature.
2. **The partner (recipient)** verifies the signature with the provider’s public key. If someone changes the amount to ¥100,000 in transit, verification of the original signature fails.

Even if the sender can sign with the new scheme, the recipient needs to be able to verify that signature to accept the instruction.

## Q1 · Count initial send and retry separately even when they share a signer

The payment provider signs instructions for the same recipient on initial send and on retry after a communication error. Updating the first implementation could leave the retry on the old scheme. The report lists two entries.

| Report entry | Illustrative location |
|---|---|
| Signing on initial send | `payments/send.rs:42` |
| Signing on retry | `payments/retry.rs:18` |

When both call a shared signer, still show two entries. Show the same change location on both. See the [shared signer example](scenarios.md#sc04).

## Q2 · When the two parties differ in PQC readiness, what should pqc-scan assess?

This example adds the recipient’s verification to the two signing entries in Q1. Each has its own assessment.

| Evaluated use | Individual conclusion | Evidence and follow-up |
|---|---|---|
| Sender · signing on initial send | Supports the new scheme | Initial send implementation and runtime checked |
| Sender · signing on retry | Supports the new scheme | Retry implementation and runtime checked |
| Recipient · verification | Unsupported | Partner declaration. Request a release date |

**The organization decides whether to switch the route.** pqc-scan reports evidence and dependencies per use without issuing a route verdict. A missing response means partner support is unknown.

## Q3 · Can a staging result inform a production decision?

**Agreed.** When a responsible person confirms equivalent configurations, a result may inform production decisions within the confirmed scope. Suppose B Corp accepted a new signature in staging and the relevant verification configuration is confirmed equivalent in production.

> Tested in staging. Acceptance of the new signature can inform the production decision based on confirmed configuration equivalence. No production test was run. Retirement of legacy signing was outside the test.

Exact equivalence criteria and validity periods remain open. [EX6](object-models.md) compares the outcomes before and after confirmation.

## Explore the model

| Document | Focus |
|---|---|
| [S · System context](system-context.md) | Product and organizational responsibilities |
| [U · Use cases](use-cases.md) | Five capabilities, seven goals and examples |
| [Context map](context-map.md) | Information exchanged across six contexts |
| [Glossary](glossary.md) | Review targets versus business uses |
| [D · Domain model](domain-model.md) | Attribution, migration need and change capability |
| [O · Object diagrams](object-models.md) | Seven examples and expected conclusions |

Outside Q1–Q3, multiplicities and attributes are proposals. Implementation choices remain open.

## Phase 3 · Review decision criteria

Review the [15 agreed rules](domain-rules.md) through [decision tables](decision-tables.md) and [acceptance scenarios](scenarios.md). [SC14](scenarios.md#sc14) compares reproduction with reassessment after a policy change.

## Phase 4 · Compare the current implementation

[Coverage of all 15 rules and design priorities](../gap-analysis.md)

## Phase 5 · Design and development

See the [architecture proposal](architecture.md) for responsibilities and sequencing and the [development guide](development-guide.md) for test coverage goals across all 15 rules.

## Phase 6 · Implementation plan

[Implementation roadmap](phase-6-roadmap.md) · [6-11 · Use-level I/O](phase-6-11.md)

<a id="v07"></a>

## v0.7 · Cryptographic Dependency Graph (three agreements)

**15 December 2026.** The [three agreements](domain-rules.md#v07) separate scheme search from reverse traversal starting at a setting (Q1), begin with statically identifiable direct JS/TS calls (Q2), and show the graph without business declarations while keeping the use count unknown (Q3).

[Phase 6-11](phase-6-11.md) agreements stand. [DT30–DT32](decision-tables.md#v07) give the expected outcomes. See [output and traversal](../../user/REPORTS.md#crypto-graph) and [adding declarations](../../user/SAVED-EVIDENCE.md#crypto-graph).

1. Review [S · Scope and current evidence](system-context.md#v07) and [U · Developer and owner decisions](use-cases.md#v07).
2. Trace a setting backwards in [O · Initial send and retry](object-models.md#v07), then check [D · Conditions for each relationship](domain-model.md#v07).
3. Revisit the example with [different declarations and calls](scenarios.md#v07).

[v0.7 roadmap](../../roadmap/v0.7/ROADMAP.md) · [Implementation plan](../../roadmap/v0.7/IMPLEMENTATION-PLAN.md)
