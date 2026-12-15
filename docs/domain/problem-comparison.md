# Enterprise migration decisions and pqc-scan today

[日本語](problem-comparison.ja.md) · [Problem domain](problem-domain.md) · [Current model](domain-model.md) · [Rules and tests](domain-rules.md)

**The key difference is the unit of decision.** A company can authorize one change covering multiple cryptographic uses. The current migration assessment produces one decision for each target projected from a saved input. Connecting the two requires explaining which business activity, environment and role a target supports.

## Two views of the same payment route

```mermaid
flowchart TB
  subgraph Current[Current assessment]
    T1["Target A · evidence of signing"] --> J1["Decision A · investigate peer support"]
    T2["Target B · another signing record"] --> J2["Decision B · confirm purpose"]
  end
  subgraph Business[Business review]
    A["Payment provider signs instructions"] --> X["Change X · coordinate both sides"]
    B["Recipient verifies signatures"] --> X
  end
  J1 -.->|Owner confirms attribution| A
  J2 -.->|Same use remains a question| A
  V["Partner statement and test record"] --> B
  style X fill:#e2f4eb,stroke:#36735a,color:#143b2a
```

This is a hypothetical mapping. Dashed lines require human attribution. Two targets may describe the same production use, or one may belong to testing. Partner verification may never appear in the local input. The diagram makes no assumption that partner documents can be imported directly.

## What the product supports

The [implementation map](implementation-mapping.md) and [use cases](use-cases.md) at `d5006fbf` provide the baseline. P refers to proposed principles. U, D and R refer to the existing model. Enterprise responsibilities are matters the reviewed contracts cannot settle. They imply no defect or commitment to expand scope.

| Business question | Current support and evidence | Enterprise responsibility |
|---|---|---|
| P01 · What is missing? | U2 / D1 / R01–R02, R06 distinguish selection, exclusion, failure and unknowns. [Coverage](../../crates/pqc_scan_core/src/diagnostic.rs#L399) | Reconcile business services, devices and suppliers. Local completion cannot establish enterprise coverage. |
| P02 · Is it live? | U1, U8 / D1–D3 / R04–R05, R17–R18 distinguish references, dependency evidence and endpoint observations. [Static claims](../../crates/pqc_scan_cli/tests/static_claims.rs) | Check effective configuration and operations. An endpoint observation cannot establish which source was deployed. |
| P03 · Same asset, same purpose? | U4, U6 / D2–D3 / R08–R09, R13 allow separate claims and decisions for a shared asset. [Same RSA, different outcomes](../../crates/pqc_scan_core/tests/migration069.rs#L315) | Reconcile activity, environment, role and peer. Asset, occurrence and target identifiers carry no guarantee of persistent business identity. |
| P04 · What is urgent? | U6–U7 / D3 / R13–R16 take account of [historical ciphertext](../../crates/pqc_scan_core/tests/migration069.rs#L134), [deadlines and lead time](../../crates/pqc_scan_core/tests/migration069.rs#L158) and [signature verification lifetime](../../crates/pqc_scan_core/tests/migration069.rs#L517). | Establish deadline applicability, impact and portfolio order. Distinguish severity from migration urgency. |
| P05 · Can work begin? | U6 / D3 / R14, R19 separate urgency, information and readiness and consider [configuration-specific claims](../../crates/pqc_scan_core/tests/migration_configuration.rs#L49). | Check partner versions and actual interoperability. `ready` reflects applied claims. |
| P06 · Authorize rollout? | U3, U4, U6 / D1–D3 / R07, R10, R12, R15, R20 distinguish CLI outcome, advisory policy and [per-target decisions](../../crates/pqc_scan_core/src/migration/decision.rs#L355). | Group changes and assign approval, review date and ownership. `migrate` recommends an action without recording authorization. |
| P07 · Is migration complete? | U5 / D2 / R11 compare compatible inventories and [retain unresolved absences](../../crates/pqc_scan_core/tests/inventory_diff.rs#L63). | Check deployment, peer behavior and residual legacy use before closure. |

## Priorities for future requirements

**Proposal 1 · Separate established facts from open questions first.** [Current context](../user/SAVED-EVIDENCE.md) already provides system bindings, actors, assertion times and expiry. Check whether readers can distinguish observation, declaration, evaluation and outstanding questions using these fields before considering any new format.

**Proposal 2 · Keep continuity of business uses in the enterprise register for now.** Deployment can change even at the same occurrence. Automatic carryover could misapply old claims. Define who confirms environment and purpose before designing assistance with matching.

**Proposal 3 · Leave authorization and closure to existing change management.** Joint testing and residual risk acceptance depend on enterprise authority and records. [Phase 2 Q2](to-be/README.md) resolved this boundary. The product assesses signer and verifier separately. The organization decides on the route.

### Checks for specification drift

These are candidate acceptance examples for future work, separate from existing test results.

| Vary the input | Preserve | Inference to reject |
|---|---|---|
| Give production signing and testing distinct claims for the same RSA asset | Trace reasons to each target’s claims | Copy criticality across uses |
| Change only the partner response from missing to supported | Reassess readiness while keeping testing unverified | Infer successful testing or rollout approval |
| Remove a signing record from the later inventory | Check comparability and outstanding verification needs | Close the entire change |
