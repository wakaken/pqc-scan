# U · User goals

Roles describe why someone uses the product. One person can fill several roles. The sources establish the capabilities, while the grouping below is inferred from the [interfaces](system-context.md). Arrows denote participation, with no required execution order.

```mermaid
flowchart LR
  D[Developer] --> U1
  D --> U2
  CI[CI gate] --> U3
  R[Migration reviewer] --> U4
  R --> U5
  R --> U6
  M[Maintainer] --> U7
  P[Authorized operator] --> U8
  subgraph Product[pqc-scan]
    U1([U1 Locate cryptographic signals])
    U2([U2 Judge inspection coverage])
    U3([U3 Enforce acceptance criteria])
    U4([U4 Review assets and local advice])
    U5([U5 Compare reported evidence])
    U6([U6 Decide next steps for a system])
    U7([U7 Check the basis of a report])
    U8([U8 Establish endpoint evidence])
  end
  classDef goal fill:#e1f0fa,stroke:#346483,color:#102c43
  class U1,U2,U3,U4,U5,U6,U7,U8 goal
```

| Goal | Observable result and boundary | [Model](domain-model.md) · [rules](domain-rules.md) · [examples](object-models.md) |
|---|---|---|
| U1 | Locate evidence and guidance in source, configuration, dependencies or public certificates. `scan` and `serve` support review. Report consumers can use JSON, SARIF and BOM exports. | D1, D2 · R01–R05, R08, R18, R20 · O1, O3 |
| U2 | Explain what was selected, skipped or left uncertain using diagnostics, even when there are no findings. | D1 · R02, R06 · O1 |
| U3 | Allow CI to distinguish incomplete inspection, threshold violations and operational errors while retaining available reports. | D1 · R07 · O2 |
| U4 | Identify distinct assets and shared keys. Request a separate scan-time policy assessment when needed. | D2 · R08–R10, R18 · O3, O9 |
| U5 | Judge what changed between two compatible inventories in one repository scope. A missing record cannot close a risk by itself. | D2 · R11 · O4 |
| U6 | Locate targets, declare purpose and support, and reassess saved evidence at a chosen time. Identify blockers, missing facts and candidates without recollection. | D3 · R12–R15, R18–R20 · O5, O6 |
| U7 | Inspect rule definitions, validate or compare KB editions and identify which knowledge informed a report. | D1, D3 · R03, R16 · O7 |
| U8 | Distinguish an offered capability from a negotiated result and recognize a denied or unsuccessful attempt. | D3 · R17 · O8 |

The [command surface](../../crates/pqc_scan_cli/src/main.rs) includes `rules list/show`, `kb`, `scan`, `serve`, `diff`, `context-template`, `assess` and optional `probe`. Browser review and headless review share domain concepts. Feature availability differs. See [saved input workflows](../user/SAVED-EVIDENCE.md) and [probe features](../user/PROBING.md).
