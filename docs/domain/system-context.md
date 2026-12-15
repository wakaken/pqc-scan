# S · System context

**Current baseline** for [pqc-scan](../../README.md) at `d5006fbf`, 2026-12-12. This set describes observable contracts and the code behind them. Actor names and domain boundaries are analytical groupings. They do not define permissions or prescribe a future design.

Start with the [goals](use-cases.md), follow their IDs into the [model](domain-model.md) and [rules](domain-rules.md), then check the [examples](object-models.md). Use the [glossary](glossary.md) for terminology and the [implementation map](implementation-mapping.md) for evidence, open questions and change guidance.

pqc-scan helps people locate cryptographic signals, judge the limits of the evidence and plan migration to post-quantum cryptography. A report can support a decision. It cannot establish complete deployment coverage or perform a migration.

```mermaid
flowchart LR
  Dev[Developer] -->|scope| Local
  Gate[CI gate] <-->|criteria and status| Local
  Repo[Local project] -->|files and manifests| Local
  Curator[Maintainer] -->|rules and KB| Local
  Curator -->|KB| Review
  Reviewer[Migration reviewer] -->|saved evidence and claims| Review
  Reviewer -->|policy| Local
  Operator[Authorized operator] -->|explicit target| Probe
  subgraph Tool[pqc-scan]
    Local[Static inspection<br/>and input review]
    Review[Offline comparison<br/>and assessment]
    Probe[Optional active<br/>observation]
  end
  Local -->|findings and inventories| Files[(Local reports<br/>and evidence)]
  Review -->|changes and decisions| Files
  Probe -->|attempt record| Files
  Probe <-->|DNS and handshake| Net[Resolver and<br/>TLS or SSH endpoint]
  Files -->|selected outputs| Consumer[Report consumers]
  classDef internal fill:#e1f0fa,stroke:#346483,color:#102c43
  classDef external fill:#fff3da,stroke:#977039,color:#3a280c
  class Local,Review,Probe internal
  class Repo,Files,Net external
```

**Boundary.** The CLI, linked libraries and loopback UI belong to the product. The browser is a local client. Users choose what to retain and feed back from local files. The saved input to offline review can come from a previous run. CI and downstream tools consume files or status codes. Publishing SARIF or importing a BOM into another service stays outside the scanner.

| Interface | What crosses the boundary | Limit on interpretation |
|---|---|---|
| [Static scan and local UI](../user/SCANNING.md) | Selected folder, ignore policy, optional test exclusions, detector inputs | No execution of inspected code or dependency resolution. The local UI can use server-side file access. |
| [Rules](../rules-reference.md) and [KB](../user/KNOWLEDGE.md) | Matching instructions and a bundled or selected local knowledge package | Scanning does not retrieve updates from the network. Package validity and factual admission are distinct. |
| [Reports](../user/REPORTS.md) and [saved evidence](../user/SAVED-EVIDENCE.md) | Findings, diagnostics, inventory, comparisons, claims and decisions | Imported files are untrusted. A byte digest binds content, without authenticating its author. |
| [Probes](../user/PROBING.md) | Explicitly authorized protocol attempt and bounded observations | Feature-dependent. A single endpoint attempt cannot describe the repository or all deployments. |

[Project constraints](../../AGENTS.md) apply across these boundaries, including bounded reads, path restrictions, protection of sensitive material and compatibility of existing report identities.
