# S · Inputs and decision ownership

[日本語](system-context.ja.md) · [Phase 2 review draft](README.md) · [Use cases](use-cases.md)

Finding signing code in a payment service cannot tell a developer whether a partner accepts a replacement scheme. The product separates local evidence from questions for the partner.

```mermaid
flowchart TB
  Repo[Local inputs] -->|Source, configuration, public facts| Scan
  Operator[Authorized operator] -->|Explicit target| Probe
  Peer[Endpoint] <-->|Authorized observation only| Probe
  Org[Organization] -->|Policy, claims, test evidence| Review
  subgraph Tool[pqc-scan]
    Scan[Offline inspection] --> Review[Assessment and reassessment]
    Probe[Optional probe] --> Review
  end
  Review -->|Uses, concerns, gaps| People[Engineering, operations and security]
  Review -->|Options, blockers, scope| Change[Change management]
  style Review fill:#dceeff,stroke:#316793,color:#112f47
```

| Boundary | Product responsibility | Outside responsibility |
|---|---|---|
| Discovery | Distinguish inspection, exclusions, failures and gaps. No execution, dependency resolution or collection of secrets. | Authorize scope, maintain registers and establish deployment attribution. |
| External evidence | Retain provenance, time, scope and limits. Use only what tests or partner statements establish. | Contact partners, run tests and authenticate responses and records. |
| Decision | Explain applied policy, options and remaining constraints. | Adopt policy, decide on the route, authorize, manage keys, deploy, accept risk and close work. |

Arrows indicate information exchange. They assume no automated integration, input format or monitoring service. Reassessment of saved inputs performs no new scan or network collection. The [product vision](../product-vision.md) defines responsibility.
