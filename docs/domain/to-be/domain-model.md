# D · A model centered on cryptographic use

[日本語](domain-model.ja.md) · [Phase 2 review draft](README.md) · [Glossary](glossary.md) · [Examples](object-models.md)

**Signing a payment instruction** is a cryptographic use. The role can persist across changes of scheme. Read the views as what is used, why change it and how it could change. An assessment of need can precede a concrete scenario.

Numbers at both ends describe multiplicity. Zero allows for gaps during investigation. Repeated concepts are shared across views. Blue highlights the focus of each view.

## M1 · Establish use and attribution (C2, C3)

```mermaid
classDiagram
  direction TB
  class System["Business system"] {
    owner
    environment
  }
  class Use["Use or possible use"] {
    purpose
    role
    peer
    confirmation
  }
  class Asset["Asset"] {
    kind
    identityBasis
  }
  class Link["Attribution"] {
    assertion
    supportsOrContradicts
    reviewState
  }
  class Evidence["Evidence"] {
    source
    kind
    scope
    observedAt
  }
  class Inspection["Investigation"] {
    scope
    gaps
  }
  Inspection "0..1" --> "0..*" Evidence : collects observations
  System "1" --> "0..*" Use : performs
  Asset "0..*" <-- "0..*" Use : involves
  Use "1" --> "0..*" Link : considers
  Evidence "1" <-- "0..*" Link : cites
  style Use fill:#dceeff,stroke:#316793,color:#112f47
```

An observation belongs to the investigation that collected it. External declarations and tests may arrive independently. Signing with a private key and verifying with the corresponding public key are separate uses. Unattributed observations can stand alone. A reported use may have no identified algorithm or key. Each attribution identifies the assertion at issue so one source can support one claim and contradict another.

**Q1 agreement.** Count initial send and retry as two uses even when they share a signer. In that case, [show the same change location on both](scenarios.md#sc04). Multiple pieces of evidence can support one use. Matching algorithms or line numbers alone cannot transfer old declarations.

## M2 · Establish need and timing (C1, C4)

```mermaid
classDiagram
  direction TB
  class Use["Use or possible use"]
  class Need["Protection need"] {
    protectedInterest
    lifetime
    impact
  }
  class Policy["Policy"] {
    edition
    scope
    effectivePeriod
  }
  class Assessment["Migration need assessment"] {
    asOf
    urgency
    reasons
    unknowns
  }
  class Evidence["Evidence"]
  Use "1" --> "0..*" Assessment : assessed over time
  Need "0..*" <-- "0..*" Assessment : considers
  Policy "0..*" <-- "0..*" Assessment : checks applicability
  Assessment "0..*" --> "0..*" Evidence : cites
  style Assessment fill:#dceeff,stroke:#316793,color:#112f47
```

An assessment concerns one use at one time. It can explain gaps when no policy is confirmed. Keep standards status, an applicable organizational deadline and an aspirational month separate. A goal month alone cannot establish a missed obligation.

**Migration duration.** Distinguish organizational and product estimates. Prefer the former when both exist. See [SC12](scenarios.md#sc12) for calculations. Inputs and methods for product estimates remain open.

**HNDL time margin.** Assume the traffic continues until migration completes. Use one time unit throughout.

> Margin = assumed time from assessment until decryption becomes feasible − confidentiality lifetime − migration duration

Select duration under DR-TIME-001. The organization supplies alternative horizons for comparison. A positive margin cannot guarantee safety. This is a product calculation, not a NIST deadline or threshold. See [SC13](scenarios.md#sc13). Qualitative categories and thresholds remain open.

## M3 · Change and validation (C4–C6)

```mermaid
classDiagram
  direction TB
  class Use["Use or possible use"]
  class Scenario["Change scenario"] {
    currentConfiguration
    proposedConfiguration
    constraints
  }
  class Condition["Prerequisite"] {
    affectedParty
    requiredBehavior
  }
  class Capability["Change capability assessment"] {
    asOf
    environment
    blockers
    unknowns
  }
  Use "1" <-- "0..*" Scenario : affects
  Scenario "1" --> "0..*" Condition : requires
  Scenario "1" --> "0..*" Capability : assessed over time
  style Scenario fill:#dceeff,stroke:#316793,color:#112f47
```

**Q2 agreement.** A scenario evaluates one cryptographic use. Signer and verifier receive separate assessments. Peer support can be a prerequisite, while grouping work into projects and deciding route readiness belong to the organization. A library update and a hardware replacement can be separate alternatives for one use.

### Where a test ran and where it applies

```mermaid
classDiagram
  direction TB
  class Capability["Change capability assessment"]
  class Condition["Prerequisite"]
  class Check["Validation result"] {
    configuration
    environment
    checkedAt
    outcome
  }
  class Equivalence["Configuration equivalence review"] {
    reviewer
    targetEnvironment
    coveredCondition
    reviewedAt
  }
  Check "1" --> "0..*" Equivalence : reviewed for reuse
  Capability "0..*" --> "0..*" Equivalence : justifies applicability

  Capability "0..*" --> "0..*" Check : examines scope
  Condition "0..*" <-- "0..*" Check : tests
  style Equivalence fill:#dceeff,stroke:#316793,color:#112f47
```

**Review Q3** · A validation result is a kind of M1 evidence. Citing a result and establishing applicability to the evaluated environment are distinct. An assessment can proceed without tests, provided it distinguishes untested conditions from passed ones and identifies reliance on declarations or settings.

**Q3 agreement.** When a responsible person confirms configuration equivalence between staging and production, the result can support a production decision within that scope. Test location and applicability are separate facts. Reviewer, target environment, covered condition and review time are proposed fields.

**Consistency check.** High M2 urgency can coexist with an M3 blocker. One successful M3 test cannot clear M2 concerns about other uses or constraints on the next change. See [EX2, EX5 and EX6](object-models.md).

<a id="v07"></a>

## v0.7 · Follow M1 evidence along a path

In the [payment example](object-models.md#v07), a use linked to an edit site cannot tell us which setting the shared signer reads. Represent the origin, destination and evidence of each intermediate relationship. This conceptual view leaves Rust types and storage open.

```mermaid
classDiagram
  direction TB
  class Point["Point on a path"]
  class Use["Cryptographic use (operation, role, peer)"]
  class Site["Implementation site (function, setting)"]
  class Other["Cryptographic API, scheme or library"]
  class Relation["Relationship (kind, status, stop reason)"]
  class Evidence["Evidence (source, scope, time)"]
  Point <|-- Use
  Point <|-- Site
  Point <|-- Other
  Point "1" --> "0..*" Relation : origin
  Relation "0..*" --> "0..1" Point : identified destination
  Relation "0..*" --> "1..*" Evidence : supports or contradicts
  style Relation fill:#dceeff,stroke:#316793,color:#112f47
```

Hollow triangles identify kinds of points. Select an existing `operation` and distinguish uses by `scope`, `role` and `peer`. Use IDs are local to the input. Registration requires a declaration. A site can be both a destination and the next origin. Join paths at the same point. A shared scheme name or line number alone cannot connect separate locations.

Under [v0.7 Q1–Q3](domain-rules.md#v07), scheme search lists specifications and reverse traversal follows references to the selected definition. Initial call analysis covers only statically identifiable direct JS/TS calls. Without business declarations, show implementation paths and leave the business use count unknown.

### Which arrows to follow

| Forward direction | Conditions and evidence | Reverse meaning |
|---|---|---|
| Use → caller or edit site | Input-bound `links` with `use` and `caller` or `site`, declaration and supporting evidence. A declared location alone cannot establish a call. | Uses declaring that location. Annotate direct site declarations on call paths to preserve intermediate calls. |
| Caller → function | Match the call, relative import and unique definition with unchanged binding. | Statically identified callers. Execution count remains unknown. |
| Function → cryptographic API → library | Check the API call and import source separately. Dependency files supplement declaration evidence only. | Sites referencing the API. Deployed version and execution remain unknown. |
| Function → setting | Bind the scheme argument to a definition in the same input, e.g. `signToken → ALG`. | Readers of this setting only. Other settings with equal values stay separate. |
| Setting or explicit specification → scheme | Identifiable public scheme value and specification site. | Specifications matching the scheme name. These cannot determine use counts. |

In [current declarations](phase-6-11.md), `peer` identifies whom to consult. Refer to a peer use from its option only with an explicit `peer_use`. Keep it outside the call path. Partner acceptance and production use require separate evidence.

### Where traversal stops

- Apply M1 evidence attribution per relationship. Preserve source, support and contradiction. Reference existing observation IDs and associated finding IDs when available. Never invent missing IDs. Show reasons for inferences separately and stop default traversal there pending review.
- An observed call alone supports an unresolved reference with a location and no destination. Explain dynamic choice, ambiguity or exclusion. With no evidence, omit the relationship and show the gap at the origin. Continue to reject invalid declaration references.
- Mark a cycle and stop that branch on revisiting a point on the same path. Keep converging paths from different callers. Preserve established steps when reaching a limit and show the cutoff and reason. Reverse traversal also reports unresolved and uninspected scope. Other callers may exist.
- Keep both sources of conflicting declarations and withhold disputed mappings. Exclude conflicting usage records from confirmed counts while retaining independent static references. See [variations](scenarios.md#v07).
