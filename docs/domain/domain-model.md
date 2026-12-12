# D · Current domain model

[System](system-context.md) · [Goals](use-cases.md) · [Terms](glossary.md) · [Rule evidence](domain-rules.md) · [Instances](object-models.md) · [Code map](implementation-mapping.md)

These are conceptual views of the same product. Multiplicity counts links inside one completed result or comparison unless specified. Boxes with a blue background are the main records in each view. Names such as SelectedFile describe concepts even where code keeps only counters. The [map](implementation-mapping.md) identifies those distinctions.

| Boundary | Owns | Depends on | Cannot infer |
|---|---|---|---|
| Inspection | File selection, detector outcomes, coverage | Local policy and available readers | Safety from silence |
| Finding review | Rule matches, severity and guidance | Rule definitions and retained evidence | A deployed use from a textual reference |
| Inventory and comparison | Asset identity, observation links and correspondence | Optional capture and explicit scope for comparison | Remediation from absence |
| Endpoint observation | Bounded attempt, offered or negotiated facts | Explicit authorization and protocol-specific trust | Repository ownership |
| Migration review | Target, active claims, candidates and decision | Saved facts, knowledge and evaluation time | Successful deployment from a support claim |

Rules and knowledge supply inputs across boundaries. The CLI owns exit policy. Reports project records into different formats. Their presentation groups do not redefine identities.

## How the views connect

```mermaid
classDiagram
  direction TB
  Inspection "1" --> "0..1" Inventory : captures
  Inventory "1" --> "0..1" ScanPolicyAssessment : informs
  Inventory "0..1" --> "0..*" SavedEvidence : supplies
  ProbeAttempt "0..1" --> "0..*" SavedEvidence : supplies
  SavedEvidence "1" --> "0..*" MigrationAssessment : informs
  KnowledgeSnapshot "1" <-- "0..*" MigrationAssessment : consults
  KnowledgeSnapshot "1" <-- "0..*" ScanPolicyAssessment : consults
  style Inventory fill:#e1f0fa,stroke:#346483,color:#102c43
  style SavedEvidence fill:#e1f0fa,stroke:#346483,color:#102c43
```

For current CLI output, the scan can request one advisory assessment during collection. An offline review can reuse the resulting inventory many times. Each saved evidence view reads **exactly one** of the two input kinds, inventory or probe. The knowledge edition used for reassessment can differ from the one used at collection. The diagram shows the edition used to evaluate each report. A KB also informs detection and interpretation during collection (R16). Only explicit probes contact endpoints (R17).

## D1 · Inspection and findings

```mermaid
classDiagram
  direction TB
  class Inspection {
    scope
    selectionPolicy
  }
  class SelectedFile {
    relativePath
    finalDisposition
  }
  class Detection {
    ruleId
    location
  }
  class Coverage {
    selectedCount
    failureCounts
    status
  }
  class DetectorOutcome {
    method
    status
  }
  class Rule {
    ruleId
    risk
    confidence
    baseSeverity
  }
  class Finding {
    findingId
    location
    evidence
    severity
  }
  Inspection "1" *-- "1" Coverage : summarizes
  Inspection "1" *-- "0..*" SelectedFile : selects
  SelectedFile "1" --> "0..*" DetectorOutcome : yields
  SelectedFile "1" --> "0..*" Finding : locates
  DetectorOutcome "1" --> "0..*" Detection : reports
  Rule "1" <-- "0..*" Finding : cites
  style Coverage fill:#e1f0fa,stroke:#346483,color:#102c43
  style Finding fill:#e1f0fa,stroke:#346483,color:#102c43
```

A selected file can fail before any detector returns. A detector can return zero or more detections, or fail without returning an outcome. Normalization uses rule identity, location and match evidence. Multiple hits can collapse into one finding. Detector results also contribute to D2 when capture is enabled. Coverage and finding severity feed separate exit conditions (R01–R07). A fatal operation can prevent this result from existing.

## D2 · Inventory and correspondence

```mermaid
classDiagram
  direction TB
  class Inventory {
    runId
    repositoryScope
    identityScheme
  }
  class Observation {
    observationId
    method
    assurance
    usage
    occurrenceKey
  }
  class Asset {
    assetId
    kind
    identityBasis
  }
  class Association {
    findingIndex
    findingId
  }
  class Comparison {
    repositoryScope
    drift
  }
  class Change {
    status
    beforeIds
    afterIds
  }
  Inventory "2" <-- "0..*" Comparison : before and after
  Comparison "1" *-- "0..*" Change : records
  Inventory "1" *-- "0..*" Association : links findings
  Inventory "1" *-- "0..*" Observation : retains
  Inventory "1" *-- "0..*" Asset : describes
  Observation "0..*" <-- "0..*" Association : cites
  Asset "0..*" <-- "0..*" Observation : references
  Asset "0..*" --> "0..*" Asset : typed relation
  style Inventory fill:#e1f0fa,stroke:#346483,color:#102c43
  style Observation fill:#e1f0fa,stroke:#346483,color:#102c43
```

An inspection can produce zero or one inventory. Its builder creates one association per D1 finding position, including empty links. An observation may stand alone. An asset here is a record within one inventory. Its identity may correspond across inventories. A certificate can refer to a shared public key and a separate signature algorithm. An occurrence key is optional. Comparison takes two input roles, even if their bytes match (R08–R11, R18).

Scan-time advice evaluates an inventory with an explicit policy and optional policy context. It leaves findings and inventory intact. Saving the inventory also makes it eligible for D3.

## D3 · Reassessment of saved evidence

```mermaid
classDiagram
  direction TB
  class SavedEvidence {
    format
    digest
    collectionOutcome
  }
  class Target {
    targetId
    technicalFacts
    limitations
  }
  class MigrationAssessment {
    asOf
    knowledgeVersion
  }
  class Decision {
    urgency
    information
    readiness
    action
  }
  class Claim {
    field
    value
    scope
    freshness
  }
  class Candidate {
    purpose
    prerequisites
    validationSteps
  }
  SavedEvidence "1" --> "0..*" Target : identifies
  SavedEvidence "1" <-- "0..*" MigrationAssessment : uses
  MigrationAssessment "1" *-- "0..*" Decision : contains
  Decision "1" --> "1" Target : covers
  Decision "0..*" --> "0..*" Claim : applies
  Decision "1" --> "0..*" Candidate : proposes
  style Decision fill:#e1f0fa,stroke:#346483,color:#102c43
  style Target fill:#e1f0fa,stroke:#346483,color:#102c43
```

One saved input represents a D2 inventory or one TLS, SSH offer or SSH key exchange record. Reuse across assessments is possible. The **one decision per target** constraint applies separately inside each validated assessment. An input with no targets contributes no decisions. A target represents a reviewable fact in that input, without a global business identity. An optional context binds operator claims to systems and selected targets. A shared system claim can apply to multiple decisions. Missing, expired or contradictory evidence can affect the action without erasing technical facts (R12–R20).
