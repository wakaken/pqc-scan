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

<a id="v07"></a>

## v0.7 · Scope of payment signing analysis

```mermaid
flowchart TB
  Dev["Developer"] -->|Select scope| Scan
  Repo["Local code, settings and dependency declarations"] -->|Selected files only| Scan
  subgraph Tool["pqc-scan"]
    Scan["Static inspection"] -->|Observations, findings and coverage| Graph["Cryptographic Dependency Graph"]
    Graph --> Report["HTML / JSON<br/>Paths, evidence and gaps"]
  end
  KB["KB (bundled by default)"] -.->|General knowledge and version| Graph
  Owner["Business owner"] -->|Uses, locations, peers and confirmations| Graph
  Report --> Dev
  Report --> Owner
  Owner -.->|Consult outside the product| Peer["Partner verifier"]
```

Under [v0.7 Q3](domain-rules.md#v07), business declarations are optional. Without them, show code relationships and leave the business use count unknown. KB guidance alone cannot establish use in the project. Endpoint observation in the broader view above is outside this scope. No target execution, package resolution or external requests. Follow local references only within selected files and retain path, symlink, read and redaction limits.

### Evidence at the baseline revision

Static review at `develop` revision `d63129d5` compared the [architecture](../../architecture.md) and [user guide](../../user/SAVED-EVIDENCE.md) with the implementation and tests.

| Current basis | What it establishes and where it stops |
|---|---|
| [Inventory](../../../crates/pqc_scan_core/src/inventory.rs), [observations](../../../crates/pqc_scan_core/src/observation.rs), [tests](../../../crates/pqc_scan_detectors/tests/native_inventory.rs) | `NativeScan` retains coverage, asset relations and observation `asset_ids`. Observations and findings have separate IDs linked through `legacy_associations`. Observations can lack findings. |
| [Declarations](../../../crates/pqc_scan_core/src/migration/uses/mod.rs), [use assessment](../../../crates/pqc_scan_core/src/migration/uses/projection.rs), [tests](../../../crates/pqc_scan_core/tests/migration_uses.rs) | `assess --use-context` validates the inventory digest and references. Explicit `links` associate callers, sites and evidence. Registration, confirmation, unknown status, retirement and conflict stay distinct. A shared site cannot transfer confirmation. |
| [Inventory diff](../../../crates/pqc_scan_core/src/diff.rs), [tests](../../../crates/pqc_scan_core/tests/inventory_diff.rs), [use comparison](../../../crates/pqc_scan_core/src/migration/uses/history.rs), [CLI tests](../../../crates/pqc_scan_cli/tests/migration_assess.rs) | Asset and occurrence changes, possible moves and unresolved matches differ. Comparing uses across inventories requires reviewed matches. Extra findings after adding rules cannot establish new use. |
| [KB](../../../crates/pqc_scan_knowledge/src/model.rs), [tests](../../../crates/pqc_scan_knowledge/src/tests.rs) | The selected knowledge version describes scheme and library conditions. Neither a dependency declaration nor KB guidance establishes deployed versions or execution. |
| [JS/TS contract](../../architecture/STATIC-ANALYSIS.md), [implementation](../../../crates/pqc_scan_detectors/src/source_facts/cross_file.rs), [tests](../../../crates/pqc_scan_detectors/tests/cross_file_signing.rs) | Named relative ESM imports can supply string constants and restricted wrappers forwarding two unchanged arguments to `jsonwebtoken.sign`. Call-site `TS_NODE_JOSE_USAGE` findings and `referenced` observations cannot prove execution. |

Declarations and individual findings alone do not provide reverse traversal from a particular constant through a signer to its callers and operations with evidence at each step. The [v0.7 workflow](use-cases.md#v07) covers that path. An existing inventory alone may lack the necessary references.
