# O · Concrete checks on the model

Each snapshot illustrates the [domain model](domain-model.md). Short IDs and paths are illustrative labels, never serialized identifiers. Attributes are selected projections. The [rule register](domain-rules.md) identifies which results have direct assertions.

## O1 · Same finding count, different coverage

U1, U2 · D1 · R02, R06. Each independent inspection selects one file, reads it successfully and retains zero findings. The rightmost detector returns an error. No detector outcome exists for that error.

```mermaid
flowchart TB
  A["a.js · Complete"] --> A1["A · analyzed 1<br/>complete_within_scope"]
  B["b.js · Unsupported"] --> B1["B · unsupported 1<br/>partial"]
  C["c.js · NotReported"] --> C1["C · unknown 1<br/>unknown"]
  D["d.js · detector error"] --> D1["D · analysis failed 1<br/>failed"]
  classDef ok fill:#dbf5e7,stroke:#317755,color:#163926
  classDef limited fill:#fff2d6,stroke:#996b21,color:#492d08
  classDef fail fill:#ffe4e4,stroke:#994141,color:#501b1b
  class A1 ok
  class B1,C1 limited
  class D1 fail
```

Changing A to `NotApplicable` alone still permits completion. A contradictory hit with that status becomes partial and keeps the hit. A count-only model would lose this distinction.

## O2 · Empty scope and competing gates

U3 · D1 · R06, R07. These scans request completeness and a high severity threshold. The first two select no files. The third combines a high finding with incomplete dependency inspection.

```mermaid
flowchart LR
  A["A · valid empty root"] --> B["complete_within_scope<br/>findings 0"] --> C["exit 0"]
  D["B · broken ignore entry"] --> E["failed<br/>enumeration failures 1"] --> F["exit 3"]
  G["C · high hit<br/>dynamic dependency"] --> H["incomplete<br/>report retained"] --> I["exit 3"]
  classDef limited fill:#fff2d6,stroke:#996b21,color:#492d08
  class E,H,F,I limited
```

Removing only the completeness gate from C yields exit 2. An output failure instead reaches the operational error path. Neither a threshold nor an incomplete inspection rolls back written reports.

## O3 · Distinct certificates with one public key

U4 · D2 · R08, R09. The two parsed certificate observations use different certificate digests and equal public-key digests. Only selected links are shown.

```mermaid
flowchart LR
  O1["obs1 · a.der"] --> A["cert A · digest A"]
  O2["obs2 · b.der"] --> B["cert B · digest B"]
  A -->|subject key| K["key K · SPKI K"]
  B -->|subject key| K
  A -->|signature| S["algorithm S<br/>RSA with SHA-256"]
  B -->|signature| S
  K -->|algorithm| E["algorithm E<br/>EC public key"]
  style K fill:#e1f0fa,stroke:#346483,color:#102c43
```

Expected counts in the fixture are two certificates, one public key and two algorithm records. The signature algorithm alone cannot identify the subject key. The fixture checks counts and reference resolution. Those checks alone would also accept some wrong but resolvable links.

## O4 · Disappearing occurrence

U5 · D2 · R11. Both inventories have the same explicit scope and compatible identities.

```mermaid
flowchart LR
  B["before · team/app<br/>occurrence k1"] --> D["change k1<br/>unresolved"]
  A["after · team/app<br/>no matching record"] --> D
  D --> M["review evidence gap"]
  style D fill:#fff2d6,stroke:#996b21,color:#492d08
```

Even complete legacy coverage cannot establish exhaustive inspection of this occurrence. A different repository scope would reject comparison before any change record.

## O5 · Urgency stays fixed when support changes

U6 · D3 · R13–R15, R19. Three assessments of the same RSA target with a critical signing declaration. Each box on the right belongs to a separate assessment. Only the middle case declares all required support true.

```mermaid
flowchart LR
  T["T1 · RSA<br/>critical signing"] --> A["A · no support answers"]
  T --> B["B · support true"]
  T --> C["C · peer false<br/>other support true"]
  A --> D["urgent · incomplete<br/>unknown · investigate"]
  B --> E["urgent · sufficient<br/>ready · migrate"]
  C --> F["urgent · sufficient<br/>blocked · unblock"]
  style E fill:#dbf5e7,stroke:#317755,color:#163926
  style F fill:#fff2d6,stroke:#996b21,color:#492d08
```

Reading order is urgency, information, readiness and action. C has enough information to identify a blocker. It would be incorrect to reduce urgency or label the peer answer missing. As a further boundary case, adding an expired configuration to B leaves configuration-specific readiness unknown (R19).

## O6–O8 · Rejected inputs and limited authority

These are independent boundary examples. The responsible operation determines what can be retained.

```mermaid
flowchart LR
  A["O6 · binding for digest A<br/>selected input digest B"] --> B["binding rejected<br/>no new decision"]
  C["O7 · valid KB package<br/>contains draft records"] --> D["structural check passes<br/>publication check fails"]
  E["O8 · TLS attempt<br/>address denied"] --> F["failed · address_denied<br/>exit 3"]
  classDef limited fill:#fff2d6,stroke:#996b21,color:#492d08
  class B,D,F limited
```

- **O6** · U6, D3, R12–R13. Reformatting saved JSON changes the bytes. A binding from the old file cannot be assumed valid.
- **O7** · U7, D1/D3, R16. A draft cannot supply a verified fact. This distinction affects both collection and evaluation.
- **O8** · U8, D3, R17. The feature-enabled denial fixture retains a failed attempt without a connection. Exit 3 here describes the probe outcome independently of scan gates.

## O9 · A failing advisory assessment with a successful scan

U4 · D2 · R10. The [policy fixture](../../crates/pqc_scan_cli/tests/policy_report.rs#L45) requests the v2 review profile without a severity or completeness gate. Both documents refer to the same run.

```mermaid
flowchart LR
  S["scan S · scope test"] --> I["inventory I · run S<br/>assessment_status = not_evaluated"]
  I -->|basis for| A["scan policy assessment A<br/>run S · decision = fail"]
  S --> X["process exit 0"]
  style A fill:#fff2d6,stroke:#996b21,color:#492d08
  style X fill:#dbf5e7,stroke:#317755,color:#163926
```

The inventory still has an empty assessments array. The assessment file carries the policy decision. A consumer reading only the exit code would miss the advisory result.
