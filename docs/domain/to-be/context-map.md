# Six contexts and the information they share

[日本語](context-map.ja.md) · [Phase 2 review draft](README.md) · [Glossary](glossary.md) · [Domain model](domain-model.md)

Six responsibilities support the five capabilities. Knowledge and policy inform several capabilities. Arrows show the direction of information exchange. They prescribe no execution order, Rust package layout or service boundaries.

```mermaid
flowchart TB
  C2[C2 Discovery] -->|Observations and scope| C3[C3 Inventory]
  C1[C1 Knowledge and policy] -->|Conditions and versions| C4[C4 Assessment]
  C3 -->|Uses and dependencies| C4
  C4 -->|Urgency and blockers| C5[C5 Planning support]
  C5 -->|Change scenario| C4
  C5 -->|Conditions to check| C6[C6 Verification and review]
  C3 -->|Before and after| C6
  C6 -->|Evidence and limits| C4
  style C4 fill:#dceeff,stroke:#316793,color:#112f47
```

| Context | Question it owns | Constraint on reuse |
|---|---|---|
| C1 | Which edition is relevant to the purpose, time and organization? | Separate standards status from adoption. Explain uncertain applicability. |
| C2 | What did each method observe and within which scope? | Distinguish static references, endpoint offers and negotiation. |
| C3 | Which assets relate to which uses, with what support? | Distinguish asset identity from use identity and retain provenance. |
| C4 | Why migrate and how feasible is a particular change? | Retain policy and evaluation time. Assess need even before choosing a candidate. |
| C5 | Which change merits consideration and who should confirm what? | Propose changes per use. The organization decides on the route and approves changes. |
| C6 | What changed and which conditions were checked? | Supply comparison scope, test environment and gaps. Closure belongs to the organization. |

**Why C4 and C5 exchange information.** Long confidentiality needs can explain urgency in C4 before an option exists. When C5 proposes a library update, C4 can assess its constraints. Results from C6 then inform a new review while preserving the distinction from earlier conclusions and evidence.
