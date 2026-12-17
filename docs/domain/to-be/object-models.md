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

<a id="v07"></a>

## v0.7 · Trace a shared setting in EX2 backwards

Map initial send u1, retry u2 and shared site l1 from [Phase 6-11](phase-6-11.md) to USE1, USE2 and `signToken`. Keep the operations separate per [SC04](scenarios.md#sc04) and confirm only initial send in production per [SC05](scenarios.md#sc05). The earlier F1–F3 do not predict the number of findings here.

Register both uses in the same production configuration. The two `links` declare callers `send.ts:2` and `retry.ts:2` respectively and share site `sign.ts:4`. Only USE1 has a valid active usage record r1. Both name partner as peer. Assume no reply on the new scheme, independently of the answer in EX2.

### Additional static facts

Number each file from line 1 excluding its filename comment. This fictional input omits type annotations. Trace the setting reference, API import, calls and independent verification setting by hand.

```ts
// config.ts
export const ALG = 'RS256';

// sign.ts
import jwt from 'jsonwebtoken';
import { ALG } from './config';
export function signToken(p, k) {
  return jwt.sign(p, k, { algorithm: ALG });
}

// send.ts
import { signToken } from './sign';
export function send(p, k) { return signToken(p, k); }

// retry.ts
import { signToken } from './sign';
export function retry(p, k) { return signToken(p, k); }

// verify.ts
import jwt from 'jsonwebtoken';
export function check(t, k) {
  return jwt.verify(t, k, { algorithms: ['RS256'] });
}
```

```mermaid
flowchart TB
  USE1["USE1 Initial signing<br/>Production confirmed"] -->|Declared| Send["send.ts · send"]
  USE2["USE2 Retry signing<br/>Production unknown"] -->|Declared| Retry["retry.ts · retry"]
  Send -->|Direct call| Sign["sign.ts · signToken"]
  Retry -->|Direct call| Sign
  Sign -->|API call| API["jwt.sign"]
  API -->|Imported from| Lib["jsonwebtoken"]
  Sign -->|Reads setting| Config["config.ts · ALG"]
  Config -->|Constant value| Scheme["RS256"]
  Check["verify.ts · check"] -->|Explicit verification setting| Scheme
```

Arrows follow [dependency direction](domain-model.md#v07). The shared function represents the declared site. Local `verify.ts` serves another operation, unrelated to the partner implementation. Its API branch is omitted.

[DT30–DT32](decision-tables.md#v07) record the agreed decisions. Removing all business declarations removes USE1, USE2 and their declaration arrows from the diagram. Both direct calls remain visible. Business use count and production status are unknown.

### Proposed display · HTML with evidence open and corresponding JSON excerpt

Start at the setting on the left and follow incoming arrows. The thick line marks the selected relationship.

```mermaid
flowchart RL
  Sign["sign.ts · signToken"] -->|Reads setting · selected| Config["config.ts · ALG<br/>Reverse start"]
  Send["send.ts · send"] -->|Direct call| Sign
  Retry["retry.ts · retry"] -->|Direct call| Sign
  USE1["USE1 Initial send<br/>Production confirmed"] -->|Declared| Send
  USE2["USE2 Retry<br/>Production unknown"] -->|Declared| Retry
  style Config fill:#dceeff,stroke:#316793,color:#112f47
  linkStyle 0 stroke:#316793,stroke-width:3px
```

| Action | Display |
|---|---|
| Search for RS256 | Two specifications at `config.ts:1` and `verify.ts:3`. Count specifications independently of findings. |
| Select ALG at `config.ts:1` and traverse backwards | One signer, two callers, two registered uses, one confirmed in production. One selected setting. Exclude `verify.ts`. |
| Open `signToken → ALG` | The algorithm argument at `sign.ts:4`, named import on line 2 and definition at `config.ts:1` establish a static reference. Runtime selection is unknown. |
| Follow up | Check the setting and signing API together, exercise both operations and request retry records and partner verification conditions. |

This illustrative JSON retains forward edge direction during reverse traversal. `links[0]`, `links[1]` and r1 refer to the declarations above. Names and array positions are illustrative shorthand only. The [actual export](../../user/REPORTS.md#crypto-graph) uses document-local numeric IDs and includes the verification API and library relationship omitted here.

```json
{
  "start": "config.ts#ALG",
  "direction": "reverse",
  "edges": [
    {"from":"sign.ts#signToken","to":"config.ts#ALG","kind":"reads","evidence":["sign.ts:2","sign.ts:4","config.ts:1"]},
    {"from":"send.ts#send","to":"sign.ts#signToken","kind":"calls","evidence":["send.ts:1-2","sign.ts:3"]},
    {"from":"retry.ts#retry","to":"sign.ts#signToken","kind":"calls","evidence":["retry.ts:1-2","sign.ts:3"]},
    {"from":"USE1","to":"send.ts#send","kind":"declared","evidence":["links[0]"]},
    {"from":"USE2","to":"retry.ts#retry","kind":"declared","evidence":["links[1]"]}
  ],
  "uses": [
    {"id":"USE1","confirmation":"active","evidence":["r1"]},
    {"id":"USE2","confirmation":"unknown","evidence":[]}
  ]
}
```

[Check the same paths with different inputs](scenarios.md#v07).
