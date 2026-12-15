# Which uses of cryptography should an enterprise migrate first?

[日本語](problem-domain.ja.md) · [Comparison with the current model](problem-comparison.md)

**Do three RSA records mean three migration projects?** A payment company finds a production service signing transfer instructions, a partner verifying them and an obsolete test configuration. The first two may need a coordinated transition. The third calls for evidence of retirement. A record count alone cannot determine the unit of migration.

Assume people investigate and record decisions manually. The central concept is a **cryptographic use**. Ask who uses which technology, in which environment, in what role and to protect what. Treat a possible use as a hypothesis until supported.

> **Status** · A proposed model of enterprise work. The roles, examples and principles P01–P07 are illustrative. They carry no claim of adoption by a specific company or approval as product requirements.

## S · Scope of the investigation and decision

```mermaid
flowchart TB
  Owner[Business owner] -->|Protection needs| Scope
  Tech[Engineering and operations] -->|Configuration and operation| Check
  Partner[Partner or supplier] -->|Dependencies and plans| Check
  subgraph Org[Enterprise migration review]
    Scope[Define scope] --> Check[Establish use]
    Check --> Assess[Assess impact and feasibility]
  end
  Assess -->|Evidence and options| Board[Decision owner]
  Board -->|Approval or deferral| Delivery[Change team]
  Delivery -->|Validation results| Check
  style Check fill:#dbedff,stroke:#326497,color:#102e49
```

Scope can include applications, devices and external services. Record a dependency and a contact even when its internal configuration is inaccessible. A separate team may deliver changes and return validation evidence for review.

## U · What each participant needs to decide

```mermaid
flowchart LR
  A[Business owner] --> U1([Identify protected information and business impact])
  B[Engineering and operations] --> U2([Identify live uses and gaps])
  C[Security reviewer] --> U3([Prioritize uses for review])
  D[Procurement and integration] --> U4([Identify partners and conditions for change])
  E[Decision owner] --> U5([Justify starting, deferring or closing work])
  classDef goal fill:#e2f4eb,stroke:#36735a,color:#143b2a
  class U1,U2,U3,U4,U5 goal
```

## D · Assets, uses and units of change

```mermaid
classDiagram
  direction TB
  class Service["Business system"]
  class Need["Protection need"]
  class Use["Cryptographic use or hypothesis"]
  class Asset["Cryptographic asset"]
  class Evidence["Evidence"]
  class Review["Dated assessment"]
  class Plan["Coordinated change"]
  Service "1" --> "0..*" Use : performs
  Need "0..*" --> "0..*" Use : motivates
  Asset "0..*" <-- "0..*" Use : may involve
  Evidence "0..*" <-- "0..*" Use : supported or challenged by
  Use "1" --> "0..*" Review : assessed over time
  Use "1..*" <-- "0..*" Plan : coordinates
  style Use fill:#dbedff,stroke:#326497,color:#102e49
```

| Concept | What to record | Why the distinction matters |
|---|---|---|
| Business system | Service, owner, operator, environment | One source tree can serve production and test. Identify partner systems separately. |
| Protection need | Data or action, harm, confidentiality or signature verification lifetime, source of deadline | Historic ciphertext and long-lived signatures call for different checks. |
| Cryptographic asset | Kind and identifying basis of an algorithm, public key or certificate | Certificates may share one public key. Keep secret values out of the record. |
| Cryptographic use | System, environment, purpose, role, peer, confirmation status | Distinguish signing from verification even for one scheme. Keep unidentified schemes in scope. |
| Evidence | Source, date, environment, supported assertion and limits | A name in source, an operational record and a supplier statement support different assertions. |
| Dated assessment | Date, policy, evidence, impact, urgency, readiness, gaps | A new deadline or supplier response may change the assessment of the same use. |
| Coordinated change | Uses, owner, dependencies, options, authorization conditions, review date, closure evidence | Distinct signing and verification roles may need a joint rollout. |

Multiplicities include incomplete investigations. A hypothesis with no evidence can prompt an interview but cannot count as confirmed. Keep unattributed records as evidence pending attribution. One use can participate in several changes, such as a pilot and a production rollout.

## O · A payment instruction example

```mermaid
flowchart TB
  A["Production signing record and operator confirmation"] --> B["Payment provider’s sending service<br/>Signs instructions · confirmed"]
  C["Partner interface specification"] --> D["Recipient’s intake service<br/>Verifies signatures · live use unconfirmed"]
  B --> E["Change X · payment route transition"]
  D --> E
  E --> F["Start coordination<br/>Defer production rollout"]
  G["Old test configuration and retirement record"] --> H["Test signing<br/>Retired · outside change X"]
  style F fill:#fff1cd,stroke:#986416,color:#4b3107
```

**Decision in this example.** The payment provider considers forged instructions and service interruption serious. A specification alone cannot establish the partner’s active configuration or acceptance of a new scheme. The provider’s integration lead requests the current configuration and supported versions from the recipient, schedules joint testing and revisits the decision on the promised response date. Production rollout stays on hold. Keep the retired test configuration separate.

| Change one condition | What changes | What remains true |
|---|---|---|
| The recipient reports support for the new scheme | Proceed to joint testing if version and configuration match | The statement alone establishes neither interoperability nor deployment |
| The test retirement record is unavailable | Reopen the question with the environment owner | Do not count it as a production use |
| New signing has transitioned but old instructions still need verification | Track historical verification separately and confirm its lifetime and treatment | Changing new signatures does not retire historical verification requirements |

## Decision principles and manual checks

| ID | Question to investigate | Decision and record |
|---|---|---|
| P01 | Has the owner reconciled services with suppliers and assigned environments and contacts? | Keep unresponsive suppliers and unexamined devices visible. Record gaps. |
| P02 | Do designs, configuration, operational records and interviews agree? | Separate confirmed, unconfirmed, conflicting and confirmed retired uses. Preserve conflicting evidence. |
| P03 | Who encrypts, signs or verifies what, using which assets and peers? | Separate uses by role. A shared scheme cannot transfer a declaration to another use. |
| P04 | What are the protection and verification lifetimes, historical ciphertext exposure, impact, applicable deadline and lead time? | Record technical concern and business impact. Six months left for nine months of work means a three-month shortfall to escalate. An unknown deadline cannot justify low priority. |
| P05 | Are product, version, configuration and support dates known for each participant? | Separate urgency from feasibility. If urgent but blocked, start work on the blocker. |
| P06 | Who authorized which change? | Distinguish testing, rollout and time-limited deferral. Record reasons, owner and review conditions. |
| P07 | Have the deployed configuration, both parties’ behavior and remaining legacy uses been checked? | Close only the scope meeting agreed criteria. Disappearance of a record is insufficient. |

**References.** The [joint CISA, NSA and NIST guidance](https://www.cisa.gov/sites/default/files/2023-08/Quantum-Readiness%20-%20Migration%20to%20Post-Quantum%20Cryptography_508c.pdf) informs scoping, discovery, supplier engagement and prioritization. The [NIST NCCoE project](https://www.nccoe.nist.gov/applied-cryptography/migration-to-pqc) distinguishes discovery from interoperability testing. Specific approval criteria, timelines and multiplicities are proposals here.
