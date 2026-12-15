# O · Seven examples that distinguish decisions

[日本語](object-models.ja.md) · [Phase 2 review draft](README.md) · [Model](domain-model.md) · [Goals](use-cases.md)

Inputs and expected explanations are illustrative. IDs are local labels. These examples establish no test result, vendor compatibility or algorithm recommendation.

## EX2 · Urgent signing migration with a blocked peer (UC2–UC5, M1–M3)

Extend the [payment example](../problem-domain.md). The payment provider signs JWTs containing payment instructions with RS256 in production. The recipient verifies them. The business impact warrants urgency. The recipient reports no support for the proposed change.

```mermaid
flowchart TB
  E["send.rs line 42"] --> A["Sender · signing on initial send"]
  R["retry.rs line 18"] --> D["Sender · signing on retry"]
  F["Partner declaration"] --> B["Recipient · verification"]
  A --> N["Assessment 1 · supported<br/>Urgent"]
  D --> H["Assessment 2 · supported<br/>Urgent"]
  B --> G["Assessment 3 · unsupported<br/>Request release date"]
  style H fill:#e2f4eb,stroke:#36735a,color:#143b2a
  style N fill:#e2f4eb,stroke:#36735a,color:#143b2a
  style G fill:#fff1cd,stroke:#986416,color:#4b3107
```

The sender confirmed support at both locations and in the runtime. The product returns three assessments covering initial send, retry and verification. The organization coordinates both parties and decides on the route.

| Vary one condition | Changed conclusion | Distinction to retain |
|---|---|---|
| Only initial send supports the new scheme | Show initial send as supported and retry as unsupported | Separate implementations can differ in readiness (Q1) |
| The recipient never replied | Support is unknown | Silence differs from non-support. The basis for urgency stands |
| The recipient now declares support | Check versions and test conditions | Declaration versus test success (Q2) |

## EX6 · A test passes while production retirement remains open (UC6, M1, M3)

Assume the parties in EX2 subsequently ran a joint staging test.

```mermaid
flowchart LR
  X["Recipient verifier"] --> P1["Condition 1 · accept new signatures"]
  Y["Sender signing"] --> P2["Condition 2 · stop new legacy signing"]
  P1 --> T["Test T1 · staging v2<br/>passed"]
  P2 --> U["Production v1 · untested"]
  style U fill:#fff1cd,stroke:#986416,color:#4b3107
```

Keep the original test context even if production later adopts the same version. Continued verification of historical signatures is separate from creating new legacy signatures. A missing record alone cannot establish condition 2 (Q3).

### Q3 · Effect of confirmed equivalence

Only staging test T1 is available. The reviewer examines the parts of the verifier configuration relevant to accepting new signatures.

```mermaid
flowchart TB
  T["T1 · condition 1 passed in staging"] --> A["No equivalence review<br/>Production applicability pending"]
  T --> E["EQ1 · reviewer confirms equivalence<br/>for condition 1 in production v2"]
  E --> B["May inform production v2 condition 1<br/>No production test performed"]
  E --> C["Condition 2 outside scope<br/>Legacy retirement unconfirmed"]
  style B fill:#e2f4eb,stroke:#36735a,color:#143b2a
```

T1 retains its original location and outcome. Matching version labels alone cannot establish EQ1. Rechecking scope after a relevant production configuration change is a proposal.

## EX1, EX3 and EX4 · Evidence that is easy to misread

```mermaid
flowchart LR
  A["EX1 · zero findings<br/>one unreadable configuration"] --> B["Review the inspection gap"]
  C["EX3 · certificates K1 and K2<br/>same public key K"] --> D["One key<br/>check both deployments"]
  E["EX4 · TLS key establishment<br/>long confidentiality required"] --> F["Review future decryption risk<br/>for captured traffic"]
```

- **EX1 · UC1 / M1** — Repairing a read failure gives no assurance outside the inspected scope.
- **EX3 · UC2, UC6 / M1, M3** — The PKI owner’s confirmation that K1 was renewed cannot establish that K2 deployments changed.
- **EX4 · UC3 / M2** — Confidentiality must last, but the negotiated exchange is unknown. Seek evidence of negotiation. TLS version or certificate signature alone cannot identify key establishment.

## EX5 and EX7 · A change to the system or to policy?

```mermaid
flowchart TB
  A["EX5 · signing service using PQC"] --> B["Option L · library update"]
  A --> C["Option H · replace device"]
  B --> D["Current device lacks support"]
  C --> E["Check lead time and integration"]
  F["EX7 · saved evidence E7"] --> G["Internal policy v1 · no deadline"]
  F --> H["Internal policy v2 · deadline added"]
```

- **EX5 · UC4, UC5 / M3** — The supplier confirms a device limitation. Updating the library alone cannot resolve it. Replacement remains unverified. Prior PQC rollout and ability to change again are distinct.
- **EX7 · UC3, UC7 / M2** — Hold the date and evidence fixed and change only policy. Six months remaining for nine months of work leaves a three-month shortfall. The explanation is a policy revision. No new inspection or deployment occurred.
