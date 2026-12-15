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
