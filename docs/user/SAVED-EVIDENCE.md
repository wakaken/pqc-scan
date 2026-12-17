# Review migration using saved results

[日本語](SAVED-EVIDENCE.ja.md)

Load an earlier scan result and your purpose/usage input to prepare migration
review items again. This uses detections from the saved scan; run a new scan to
inspect source changes.

In the browser, choose files and records on screen. For terminal use,
**`pqc-scan assess` is the command that evaluates saved detection results**.
Neither reassessment path rescans source or contacts endpoints.

New evaluations use the fixed bundled KB unless a local package is explicitly
selected. Output is `migration.assessment.v2.json`; v1 saved-input formats remain
readable. Keep the exact KB and `scan.knowledge.v2.json` for replay. See
[KB selection and replay](KNOWLEDGE.md).

| Workflow | Start here |
|---|---|
| Browser | Follow the [four illustrated steps](#browser-save) below. For an initial scan and purpose input, see [SCANNING](SCANNING.md#web-migration-walkthrough) |
| Terminal | [Enter purpose and usage](#context-template), then [reassess saved results](#reassess) |

## Review cryptographic uses by operation

Register sending and retrying separately even when they share a signing function. Both can reference the same change site and evidence. Confirming production use for sending leaves retries unconfirmed. Static findings do not establish deployment or retirement.

1. Run `pqc-scan serve --migration`, load the saved `scan.inventory.v1.json`, proceed to the migration overview and open **Review cryptographic uses**.
2. Enter IDs for the system, environment, configuration, party and operation. Select a role. Leave the peer blank if unknown. Select evidence and choose **Add operation**. Enter locations as `sign.rs:10`. Use pseudonymous IDs and keep secrets out of the input.
3. Choose **Record a usage check**. Supply the use and record IDs, source, actor, evidence reference, assertion time and expiry. The assessment instant must be at or after assertion and before expiry. Review conflicting or undated evidence.
4. Check counts by scope and next actions in **Preview**. **Evaluate and export** offers the use input and JSON, HTML and Markdown reports. Reload the saved use input against the same inventory. Select a previous result under **Context and comparison**. The standalone HTML works offline.

### Reproduce the review in the CLI

These examples assume saved inputs and fix the evaluation instant. Listing starts at page zero with 100 observations per page. Keep the original inventory bytes intact. Only `inventory-v1` is supported. The existing optional `--context` can be used alongside the new input.

```sh
pqc-scan context-template scan.inventory.v1.json --input-format inventory-v1 --list-use-evidence --use-page 0
pqc-scan assess scan.inventory.v1.json --input-format inventory-v1 \
  --as-of 2027-12-31T00:00:00Z --use-context migration.uses.v1.json \
  --out-dir review-001 --lang en
pqc-scan assess scan.inventory.v1.json --input-format inventory-v1 \
  --as-of 2027-12-31T00:00:00Z --use-context migration.uses.v2.json \
  --compare-use-result review-001/migration.use-assessment.v1.json \
  --out-dir review-002 --lang en
```

On macOS and Linux, supply a fresh output directory. The regular assessment and provenance are published together with [use assessment JSON](../../schemas/migration-use-assessment-v1.schema.json), `migration.use-assessment.html` and `migration.use-assessment.md`. Existing destinations are rejected. Omitting the use input preserves the ordinary workflow.

### Include policies, timing and options

See the [input example](../domain/to-be/phase-6-11.md) and [v1 schema](../../schemas/migration-uses-v1.schema.json). For additional fields use [v2](../../schemas/migration-uses-v2.schema.json). Set `version` to 2 in a saved input with signing use `u1` and add the following two top-level fields. At the end of December 2027 six months remain against a nine-month enterprise estimate, a shortfall of three months.

```json
{
  "policies": [{
    "id": "p1", "use": "u1", "edition": "v2", "clause": "c1",
    "source": "policy", "actor": "owner1", "reference": "rule7",
    "asserted_at": "2027-12-01T00:00:00Z", "valid_until": "2029-01-01T00:00:00Z",
    "effective": "2027-01-01", "role": "sign", "algorithm": "RSA",
    "parameters": "2048", "standard": "table2",
    "requirement": "required", "deadline": "2028-06-30"
  }],
  "timing": [{
    "id": "t1", "use": "u1", "enterprise_months": 9,
    "source": "owner", "actor": "owner1", "reference": "estimate7",
    "asserted_at": "2027-12-01T00:00:00Z", "valid_until": "2029-01-01T00:00:00Z"
  }]
}
```

- A use ID identifies a scope, operation, role and peer combination. IDs are unique within their kind and use 1–128 ASCII letters, digits or `_.-`. Use the listed observation and finding pairs. Omit `finding` for observation-only evidence and omit `use` on unattributed links.
- Review policy applicability and the standard table explicitly. A preference is separate from the deadline. No rounding outside month ends, product duration estimate or automatic expiry is provided. For key establishment with confirmed `exchange=vulnerable`, each threat horizon in `horizons` is reduced by the confidentiality and migration months.
- Record status and a contact for each condition in `options`. Point `peer_use` to a verifier. Record the actual test scope in `trials`. Applying success elsewhere requires explicit `equivalences` for the destination, condition and difference. Use separate `records` for key retirement, rollback prevention and permission for historical verification.
- For another inventory, add `matches` with the previous result SHA-256, old and new use IDs, reviewer and review time. Add `--previous-inventory` for detection differences. Retain original inputs, declarations, evaluation time, KB and evaluator. Matching results do not establish authenticity.
- Open **Inspection details and diagnostics** for exclusions, size limits and ten diagnostics per page. Distinguish observations of the same finding by observation ID. Reuse the same location ID for a shared change site.
- Identical policies preserve the deadline decision. Review disputed fields individually. A disagreement about the algorithm or parameters prevents confirmation of archive permission.
- Use the option condition name `future_candidate` for future capability. Review it separately from current support. A failure in another environment still requires investigation.
- `comparison.unmatched` lists unpaired use IDs from both runs once each. `asset_changes` excludes unresolved assets. Earlier results can be read, but reproducing a decision across evaluator changes requires the original executable.
- Use input is limited to 1 MiB, the previous result and each new artifact to 16 MiB. Limits are 1,024 uses, 8,192 evidence references across links before deduplication and 4,096 items per other input array. Successful processing exits 0. Invalid inputs, mismatched references and output errors exit 1.

Use policies and month-end calculations follow the calendar date at the supplied offset. Assertion freshness compares instants. Preferences and enterprise estimates can be submitted separately. Only disputed timing fields are withheld. Reuse a scope ID for the same system, environment, configuration and party. Relative paths support Japanese characters and spaces up to 128 characters. Absolute paths, parent traversal and control characters are rejected.

<a id="crypto-graph"></a>

## Add declarations to a PQC migration impact graph

Reassessment uses the selected knowledge base and the UTC date of `--as-of` for scheme guidance. It reuses saved paths and protected excerpts without reading source files. Source-only leads are available in the original scan HTML and its filtered CSV. They are absent from the v1 graph and the reassessed view. Java setter comparisons and extra excerpts for unmatched locations are also specific to the original scan HTML. Keep it or scan again to see them.

Prepare the declarations above for the inventory from a [scan with a graph](REPORTS.md#crypto-graph). Choose a new directory for the result.

```bash
pqc-scan assess ./graph-001/scan.inventory.v1.json --input-format inventory-v1 \
  --use-context migration.uses.v1.json --as-of 2027-12-31T00:00:00Z \
  --crypto-graph ./graph-001/crypto-graph.v1.json --out-dir ./graph-review-001 --lang en
```

Use the static graph exported with this inventory. Version, inventory SHA-256, scope or reference mismatches fail validation. A digest alone cannot authenticate the source. Reassessment reads no source files. You can still assess uses without a graph. Rescan if you need missing paths.

Select a business use in the new `crypto-graph.html` to check the status in its environment, counterparty and declared change site. You can also search by use ID. When records conflict, check both answers and their source types. See `assessment` in `crypto-graph.v1.json` for counts, evidence and record references. The graph includes only usage records in both `record_ids` and `records`. See `migration.use-assessment.v1.json` for deployment and other records.

A declared caller must identify a single function with no unresolved location on the declared line to connect it to the use. If that line has exactly one resolved call and no unresolved locations, the report highlights it in the protected source captured at scan time. The declared change site cannot create a call. Keep the original static graph for future reassessment.

For the added languages, reassessment uses the same saved paths and excerpts. Rescan to add newly supported paths to an older graph. Reassessment accepts older graphs. Missing excerpts show only locations, and previously masked module paths stay masked. To refresh the excerpts, rescan and prepare declarations for the new inventory. Older CLI versions may reject the optional `snippets` field. Use the version that generated the graph to reassess it.

<a id="browser-save"></a>

## Saving and reassessing in the browser

The screenshots use v0.6.1 with the Kubernetes source file shown in the README and scanning guide. They save and reload its four source records and the demonstration Certificates / PKI declaration with Unknown usage. This is a selected-file example, not verified deployed use or a whole-project assessment.

### 1. Keep detection results and your input together

After preparing migration review items, choose **Save input (JSON)**. Check the
**Download started** notice and `migration-context.json` in the browser's download
location. If retrieval fails, retry from this screen.

![Save input as JSON and check the download-started notice](../images/v0.6/v061-oss-guide-saved-01-save-en.jpg)

Keep these two files for reassessment:

| File | Content and location |
|---|---|
| `scan.inventory.v1.json` | Original detections. Web scans retain it in each job's subdirectory under the `pqc-scan-web-*` output directory printed at server startup. For CLI scans, request it with `--inventory-json` |
| `migration-context.json` | Your purpose and usage input, downloaded with **Save input (JSON)** |

**Save report (HTML)** saves a viewable report; **Save assessment data** saves the
assessment result. Neither replaces the reusable input in `migration-context.json`.
Keep original detection files unchanged: reformatting or editing changes their binding to the input.

### 2. Open saved detection results

In the local web interface started with migration review enabled, choose **Load
saved results**. Select `scan.inventory.v1.json` (up to 32 MiB) and choose **Use
these results**. On the loaded-results screen, choose **Review migration**, inspect
the overview and choose **Next**. See [local web scanning](SCANNING.md#local-web-scanning)
for startup instructions.

![Select the saved scan JSON and use these results](../images/v0.6/v061-oss-guide-saved-02-load-en.jpg)

This file supplies detections. Load purpose and usage input on the next screen.

### 3. Reuse saved purpose and usage input

Choose **Use saved input** and select the matching `migration-context.json`
(up to 1 MiB). Normally use **Current time when preparing items (default)** under
**When to evaluate**. Choose a specific time only to review a past situation,
at or after detection collection. Assertions later than that time will not apply.

![Load saved input and confirm the evaluation time](../images/v0.6/v061-oss-guide-saved-03-context-en.jpg)

Imported fields are retained and read-only on screen. To change them, edit the
original JSON and import it again. If you have no saved input, choose **New input**
and [enter purpose and usage](SCANNING.md#web-migration-walkthrough). Answer what
you know.

### 4. Prepare review items again and read the result

Choose **Next** to prepare items from the loaded results and input. Check the
conclusion, evaluation time, **What to do** and **When to proceed**.
Use **View detection locations** to inspect the saved records and decision evidence.

![Read the reassessment conclusion and next checks](../images/v0.6/v061-oss-guide-saved-04-review-en.jpg)

**Urgency undetermined** in this example means more information is needed, not
low risk. Claims without expiry retain unknown validity. See the [report guide](REPORTS.md#saved-assessment)
for interpretation and [validity details](#claim-validity) for time conditions.
Reassessment from saved results does not include the original scan report, so
there is no same-job link back to it.

<a id="context-template"></a>
<a id="generate-context-without-copying-target-ids"></a>

## Enter purpose and usage from the terminal

### 1. Select the detection records to describe

`context-template` creates purpose/usage input JSON for selected records in saved
detection results. Run the first command to list records, then use the number,
algorithm, role, file and line to choose where your answers apply. `--target 1`
in the second command selects number 1 from that list; replace it with the number
you checked. One location can have several records with different rules or technical roles.

Replace file paths too. `YYYY-MM-DDTHH:MM:SS+09:00` is a placeholder, not an
executable value. Evaluation must be at or after collection; assertion time is
when the information was confirmed. Include seconds and a timezone offset.

```console
pqc-scan context-template saved.inventory.v1.json --input-format inventory-v1 --list-targets
pqc-scan context-template saved.inventory.v1.json --input-format inventory-v1 \
  --target 1 --out migration-context.json --as-of 'YYYY-MM-DDTHH:MM:SS+09:00' \
  --set 'use_case="signature"' --set 'usage_state="active"' \
  --set 'business_critical=false' --unknown confidential \
  --actor owner --asserted-at 'YYYY-MM-DDTHH:MM:SS+09:00'
```

This example answers **Signature**, **In use** and other fields for the selected
record and saves `migration-context.json`. Selecting a list number lets the command
set record identifiers and input-file checks automatically; you do not need to find
or copy target IDs.

<details>
<summary>Selecting multiple records, answer options and input conditions</summary>

| Setting | Control or condition |
|---|---|
| Targets | Select displayed numbers with `--target`; repeat for a group. Numbers apply only to this exact saved input |
| Record bindings | Calculated by the command. Ambiguous targets, duplicates, invalid numbers and existing context bound to other bytes are rejected |
| No selected target | Writes a valid unbound template and refuses claims; never selects every target implicitly |
| Organization/system aliases | Defaults `organization` and `system-1` need no company/department. Customize with `--organization` and `--system` |

### Answer options

| Option | Input |
|---|---|
| `--set FIELD=JSON_VALUE` | Use defined fields, such as `support.peer` for prerequisites. Strings require JSON quotes; booleans and seconds use JSON types |
| `--unknown FIELD` | Explicit uncertainty; omission means no answer |
| `--actor` / `--asserted-at` | Answers require an actor and assertion time |
| `--valid-until` | Optional expiry, never generated automatically; see [validity conditions](#claim-validity) |

Enter reference-backed deadlines through the local form. Personal use does not
change criticality. See [claim binding](#claims) and its JSON schema for inheritance
and advanced settings, then use the generated context with `assess` below.

</details>

<a id="reassess"></a>

## Reassess saved results from the terminal

### 2. Prepare review items and open the HTML

`assess` reads saved detections and optional purpose/usage input to prepare migration
review items. Supply original `saved.inventory.v1.json` and its matching
`migration-context.json`. Replace evaluation time with the actual time to review,
at or after collection.

```console
pqc-scan assess saved.inventory.v1.json --input-format inventory-v1 \
  --as-of 'YYYY-MM-DDTHH:MM:SS+09:00' --context migration-context.json \
  --out-dir ./migration-report
```

Open `migration.assessment.html` in the output directory. This is direct product
output, so no Markdown conversion or preview server is needed. If detections are
regenerated, reformatted or replaced with another scan, check the list and create
matching context again.

| Input/output | Meaning |
|---|---|
| `--input-format` | Explicitly choose `inventory-v1`, `tls-v1`, `ssh-offers-v1` or `ssh-kex-v1` |
| `--context` | Optional. Without it, technical concerns remain, but business applicability, urgency and readiness may be unknown |
| HTML | `migration.assessment.html`, using scan-report styles and language/Light/Dark controls |
| Markdown/JSON | `migration.assessment.md` and `migration.assessment.v2.json`, separate from existing scan reports |
| `--lang` | `en` (default) or `ja` sets initial HTML and Markdown language. JSON, IDs, facts and decisions are unchanged |
| `--report-label` | Sets the HTML display name only; does not change saved assessment JSON |

The [report guide](REPORTS.md#saved-assessment) covers workflow conditions,
schedules, urgency and saving. Cards group compatible decisions while preserving
each target's uncertainty, limits and provenance. **Details** shows rules, methods,
reasons and declarations used by the decision; no separate declaration/source
ledger is appended.

To reassess with another KB, add `--kb-dir /path/to/reviewed-knowledge` to `assess`.
The CLI also writes `scan.knowledge.v2.json`; in the browser choose **Save KB
version and sources**. Retain it with inputs, context, assessment and the exact KB.
A changed KB or evaluation time can change decisions even when the saved input
is unchanged; distinguish this from replay of an earlier result.

## Viewing and input reference

### Viewing and saving limits

| Condition | Behavior |
|---|---|
| Offline | Standalone HTML; no external assets required |
| Without JavaScript | First 20 work items only. Use JavaScript, Markdown or JSON for all records |
| Print | Visible items only. Original assessment data for all records can also be saved from the page |
| **Unidentified** | The saved record does not identify the algorithm |

### Interpreting the assessment

| Dimension | Values and meaning |
|---|---|
| Urgency | `urgent`, `plan`, `monitor`, `undetermined`, `not_applicable` |
| Information | `sufficient`, `incomplete`, `conflicting` |
| Readiness | `ready`, `blocked`, `unknown`, `not_applicable`. Ready means required support claims are active and true, not that implementation was verified |
| Next action | Urgency can coexist with blocked prerequisites or investigation. Actions link candidates, required support, applied claims, missing input and validation steps |

Test-only usage alone does not lower urgent known classical concerns. A valid
explicit outside-scope declaration takes precedence while preserving facts and
reassessment conditions. `monitor` applies only to the bounded role and facts;
`not_applicable` is limited to the operator's declared scope.

Candidates need exact parameter/protocol choices and separate interoperability
and deployment validation. Reports retain collection/evaluation times, input/context
digests, claim provenance, reasons, sources and coverage limits. Only applied
claims are copied; operator references use the unverified `context:` namespace.
There is no aggregate safety verdict, numerical migration score or quantum-arrival prediction.

### Selected migration configuration

| Optional claim | Storage and assessment |
|---|---|
| `migration_target` | Saves purpose, algorithm, key-size/configuration and provenance through the local form or `context-template --set` |
| Support binding | Tied to configuration in the same claim scope. Inherited known answers from another scope cannot be rebound. Inactive configuration or use cannot establish configuration-specific support |
| Configuration checks | Family/purpose combinations are validated; custom cryptographic validity and deployment compatibility are not. Existing files without this field retain generic support semantics |
| `migration_goal_month` | Provenanced goal month (`YYYY-MM`, years 0001–9999) or explicit unknown. Does not become an instant, replace `deadline`, change decisions or alter the meaning of inputs lacking the field |
| Calendar durations in the form | Converted to exact `migration_lead_seconds` and not reinterpreted on import |

See [optional migration context and reassessment](SCANNING.md#optional-migration-context-and-reassessment) for form operations.

### When a record cannot be selected

Records that cannot receive use declarations are disabled with an explanation.
Ordinary answers cannot resolve an unidentified record; inspect its original
location and explanation. Reference-only records may accept a purpose while the
algorithm stays unknown. Entering a purpose does not identify the algorithm.

<details>
<summary>Manual JSON inspection: identifiers, claims and validity</summary>

<a id="what-the-targets-mean"></a>

## How records and input are matched (details)

Purpose and usage answers apply to individual records in the saved detection
results. You do not need to edit identifiers during normal use. Preserve the
original saved file without reformatting it. If its contents change, previous
answers may no longer apply.

Saved source references do not establish actual use or deployment. Read TLS
results as recorded connection evidence, and SSH offers as unauthenticated
advertisements. Review SSH key exchange results together with their host-key
verification conditions. A PQC component alone does not establish whole-system safety.

<a id="claims"></a>

## Bind organization and system claims

Context JSON follows the [`pqc-scan.migration-context` v1 schema](../../schemas/migration-context-v1.schema.json).
Normally generate it with `context-template`; check the following for manual authoring.

| Item | Condition |
|---|---|
| Binding | Read the target manifest and explicitly map input format, exact SHA-256 and target IDs to declared system aliases, using the same saved input and evaluation time |
| Rejected bindings | Another file, reformatted bytes, unknown/duplicate targets, indistinguishable source locations or unknown systems |
| Claim fields | Applicability, purpose/use, criticality, confidentiality, protection/signature-verification lifetimes, historical ciphertext, migration lead time, sourced deadline and integration support |
| Claim representation | Typed known value or explicit unknown, with actor, source kind, assertion time and optional expiry/reference per claim. No credentials, key material or free-text justification required |
| Defaults and overrides | Explicitly bound targets only, in organization → system → target order. Omission inherits, explicit unknown replaces, `false` stays false. Support prerequisites inherit independently |
| Conflicts and sharing | Conflicting purpose preserves technical facts and the claim instead of rewriting the primitive. Claims do not transfer through shared algorithm assets |

The mapping remains an operator declaration about a business system, not verified
use. Reference links are stored as claims and never fetched.

<a id="claim-validity"></a>

### Time and validity

Claims are active from assertion time inclusive until expiry exclusive. Evaluation
must be at or after assertion and before expiry. Future, expired and expiry-unknown
claims remain visible but cannot establish an active favorable claim. An external-review
label is still a claim, not scanner verification.

New assertion/evaluation times require seconds and an explicit time-zone offset. Evaluation before collection is rejected.

</details>

## Input limits and errors

| Item | Limit or behavior |
|---|---|
| Inventory input | 32 MiB |
| Each TLS/SSH input format | 1 MiB |
| Context JSON | 1 MiB for reading and generation; use defined fields and valid times |
| Each assessment report | 64 MiB; overflow rejects without truncation |
| Destination | Use files separate from the input and context. Existing output files are replaced |
| Exit 0 | Successful assessment, including urgent or incomplete results |
| Exit 1 | Input/context/time/output error, using fixed errors without echoing rejected values |

Invalid/unsupported formats or versions, invalid references, contradictory facts
and oversized input are rejected. Source paths, public fingerprints and identifiers
can remain sensitive operational metadata. Review the contents before sharing. Even probe-enabled builds never
execute input, fetch references, rescan source or contact endpoints. See the
[probe guide](PROBING.md) for TLS/SSH collection and distributions.
