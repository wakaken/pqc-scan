# Understanding reports
[日本語](REPORTS.ja.md) · [README](https://github.com/wakaken/pqc-scan/blob/develop/README.md)

This guide explains how to review scan results and choose a report.

After a scan, use the human report to investigate findings, then choose machine-readable files for tracking or automation. A finding records evidence and suggested checks; it is not an instruction to replace an algorithm without investigating its use.

Reports show findings, locations and suggested next steps. The inspection overview separately identifies incomplete checks and files needing follow-up.

## Contents

- [Review findings](#review)
- [Interpret risk and PQC findings](#pqc-findings)
- [Choose a report, including CBOM and SBOM](#choose-report)
- [Capture richer inventory](#inventory)
- [Export CycloneDX 1.7](#cyclonedx)
- [Compare inventories](#diff)
- [Reassess saved evidence](#saved-assessment)
- [Read SARIF locations](#sarif-locations)

<a id="review"></a>

## Review findings

Open `report.html` in a browser and follow these four steps. The screenshots use v0.6.1 and the same Keycloak, Kubernetes and OpenSSL source locations as the README, with one complete source file per project. They cover selected files, not entire projects. Counts, paths and code do not establish deployed use. The OpenSSL report retains incomplete inspection.

### 1. Check what was inspected

Start with **Inspection scope and completion**: selected files, analyzed files and
files needing follow-up. If inspection is unfinished, open the reasons and file
examples to decide what to inspect next. **Scope and exclusions** records the
size limit, test exclusion and other conditions used for this scan.

![Check inspection scope, completion and severity distribution](../images/v0.6/v061-oss-guide-report-01-overview-en.jpg)

The Keycloak example has one selected and analyzed file. Completed inspection or zero findings
does not establish project-wide safety or completed PQC migration. The top totals
and severity chart continue to show the whole report after filtering.

### 2. Narrow down the findings

Use **Search conditions** to combine an algorithm/description/filename search with
severity, risk, rule and file filters. The Kubernetes example searches `RSA` and selects
`TS_GO_RSA_USAGE` and `cmd/kubeadm/app/util/pkiutil/pki_helpers.go`, leaving two matching findings.
You can also choose a file from the **Files** tree.

![Filter by search text, rule and file](../images/v0.6/v061-oss-guide-report-02-filters-en.jpg)

Use **Show all results** to clear the conditions. PQC references are included in
**Inventory**, so check that view when investigating algorithms already referenced
in the project. Filters change visible results and tree badges, while saved data and the top summary stay unchanged. A file with informational findings can have a zero badge in the candidate view; switch to **All** or **Inventory** before concluding there are no references.

### 3. Open a location and read the evidence and actions

Expand the finding heading, then its filename and position. Read the
source context and **Check** guidance. Establish whether the reference belongs
to application code, configuration, dependencies, an example or a test.
**Matched rules** retains the rules that matched this location.

The source and rule-dialog examples below show OpenSSL `crypto/rsa/rsa_gen.c`, line 42.

![Read the location, source context and checks](../images/v0.6/v061-oss-guide-report-header-en.jpg)

A dependency declaration identifies a library and version, not the cryptographic
operations actually used or enabled. Read the location’s **Guidance** and
**Technical details**, then verify the runtime, library and peer conditions
before considering a change.

Reference selection uses recognized APIs, key provenance and operation purpose,
not project names, paths or application variable names. A supported runtime alone
does not establish a source binding: unresolved aliases, dynamic settings and
unsupported syntax can receive checks without replacement code. Apply the shown
conditions to your own key lifecycle, protocol and caller before adapting a reference.

Recognized nginx, OpenSSH client/server, Apache TLS virtual-host, HAProxy
frontend/backend and Envoy downstream/upstream settings can include reference
configurations for the environment after required updates. Reference before and Reference after are
classical and hybrid communication controls, not patches for your source.
Check the actual product/backend/build and peer support before using them. Keep
CA, DNS-name and SSH host-key/user authentication, and verify each proxy TLS leg
separately. Hybrid key exchange does not imply PQC certificate or host-key
authentication. Includes, templates and ambiguous or unsupported configuration
contexts may receive checks without a concrete example.

Source-bound Envoy examples currently require unambiguous block YAML. JSON, flow
YAML and other unsupported contexts can still produce findings, but do not select
a concrete example. The displayed JSON reference configurations themselves were
executed in the dedicated environment.

Each location has **Overview**, **Guidance** and **Technical details** tabs.
Overview opens first, showing severity, protected source and the next useful
check. It uses the detected line and up to two captured context lines on each
side. For TLS 1.0/1.1 name references, first confirm whether the effective
configuration enables that protocol before considering its removal.
Missing positions and unavailable context remain explicit; the report does
not reopen files. Technical details retains all captured context, each matched rule’s risk and rule evidence. Dependency names, versions and ordinary settings remain readable in source excerpts. Recognized credentials and private values are masked. Encoded or malformed regions that cannot be separated safely remain protected.

Guidance compares the selected **Reference before** and **Reference after** with
a unified diff. Old/new line numbers and −/+ signs distinguish removed and added
lines. Every changed block is included with two context lines; omitted unchanged
lines are labeled. Conditions needed before applying an example appear above
its diff; validation follows below. Advice without code shows the next checks as
steps. Reviewed bundled advice uses concise copy; changed or custom advice keeps
its supplied wording. Each action in Guidance has one **Conditions and sources** link to
Technical details. When a reference is available, general environment and optional
library investigations remain in Technical details. Without a concrete action,
Guidance starts with the check for the detected location. Optional library advice
does not establish that the library is in use.

Technical details owns detection evidence, applicability confirmation states,
sources and tested environments. It links to original steps or validation already
shown in Guidance instead of repeating them. When Guidance uses a reviewed
summary, the original steps and conditions remain in Technical details. The
applicability table retains each scope, typed condition, confirmation state and
numbered source association. Each source is listed once per action. Original step
order and repeated operations are retained. An example for a future environment
does not confirm that an upgrade is complete.

Open **Full reference before and after / Copy** to read complete code. **Copy after
example only** copies the complete after text, including its final newline and
excluding source, before code, labels and line numbers. A separate before-only
button copies the complete before reference. The result is announced next to the
button. If copying is unavailable or denied, a read-only field receives focus
with the full selected reference ready for Ctrl+C or Command+C. Long code scrolls
inside its block. Full references retain their original line endings. The browser may normalize line endings to LF in the manual-copy field; check the full reference when exact CRLF text matters. Identical/partial pairs and unavailable examples are explained;
when comparison limits are exceeded, use the full references instead.

Use Tab to reach the tabs, links, disclosures, code blocks and copy buttons.
Within a tab list, Left/Right switches sections; Home/End selects the first/last
section. Each location keeps its own selection. Deep links reveal the containing
section even when filters or pagination hid it. Enter or Space activates native
buttons and disclosures. Without JavaScript all three sections remain readable.
Language and theme controls work locally; source and reference code are never
translated. Custom text or missing translations retain their original wording.
Markdown retains the same guidance content and occurrence links, with its existing
text layout. Reference comparisons are advisory and are not source patches or
proof of deployment support. No code is applied automatically.

### 4. Check the meaning of a rule

**About this rule**, to the left of severity in the finding header, opens its meaning, category, severity/risk for this scan and
occurrence count. The sidebar's **Rule explanations** link also opens explanations. The rule selector includes short explanations.
In the dialog, click outside, press Escape or choose **Close** to return to the original link while retaining your filters. Without JavaScript, the link opens a separate explanation page; use **Back to report**.

![Open the rule explanation and review its classification and counts](../images/v0.6/v061-oss-guide-report-rule-dialog-en.jpg)

<a id="pqc-findings"></a>

## Interpret risk and PQC findings

The scanner reports both migration concerns and informational references. Severity helps prioritize investigation; confidence describes a heuristic match, not a calibrated probability that the application is vulnerable.
Risk labels describe the matched signal:

| Label | How to read it |
|---|---|
| `quantum-vulnerable` | A quantum-related migration concern for the referenced algorithm or usage |
| `non-quantum-risk` | A conventional weakness, such as a weak algorithm or certificate-related issue; it is a separate concern from PQC migration |
| `quantum-uncertain` | The available evidence is insufficient to determine quantum readiness |
| `quantum-safe` | The referenced primitive is classified as quantum-resistant; this is not a verdict on the application |

TLS guidance prefers TLS 1.3, retaining securely configured TLS 1.2 only for an identified interoperability need. PQC override settings receive setting-specific checks rather than an assertion of RSA usage.

### Why PQC-related references appear

PQC guidance identifies where a reference is used and which operation to test in the deployment environment. An algorithm name alone does not establish execution or completed migration.

HTML group headers show **PQC detected** when every underlying record is classified as PQC, `info` and `quantum-safe`. This identifies a reference in code, a certificate or another input; it does not assert verified runtime support or completed migration. Severity and machine-readable classifications remain unchanged.

The results include references to ML-KEM (key establishment), ML-DSA and SLH-DSA (signatures), as well as old draft names such as Kyber and Dilithium. These help locate code and dependencies that may already be involved in migration work.
For example:

| Observed reference | What still needs checking |
|---|---|
| An ML-KEM name in code | Whether the intended runtime/provider supports it and whether that path is actually used |
| A PQC-capable library in a dependency file | The resolved version, enabled features and actual API calls; dependency presence alone proves none of these |
| A Kyber/Dilithium draft name | Which implementation and specification version it refers to; old and final names are not interchangeable evidence |
| A TLS setting that disables PQC/hybrid groups | The effective configuration and peer support; this is a configuration signal, not an observed negotiated connection |

Informational findings can also appear in CBOM and SARIF. Read `quantum-safe`
as an algorithm classification, not "migration complete." Dependency findings
remain `quantum-uncertain`.

Before applying migration guidance, check runtime and library support, key and
certificate settings, and peer compatibility. A signature change also requires
compatible keys and a way to distribute public keys. Validate operation and
interoperability in a test environment before production deployment.

<a id="choose-report"></a>

## Choose a report

| File | Selection | Use |
|---|---|---|
| `report.html` | `--format html` or `all` | Investigate findings interactively |
| `report.rules.html` | With HTML | Explain the rules found in this report and link back to their evidence |
| `report.md` | `--format md` or `all` | Share text findings and source/action links |
| `report.json` | `--format json` or `all` | Process findings, evidence, recommendations and summary |
| `report.sarif` | `--format sarif` or `all` | Send findings to Code Scanning tools |
| `cbom.json` | Every report format | Track the cryptographic findings by algorithm, location, risk and guidance |
| `dependency-sbom.json` | Every report format | Track dependencies extracted from manifests, locks and supplied SBOMs |
| `scan.inventory.v1.json` | `--inventory-json` | Keep typed observations, assets and links to legacy findings |
| `scan.assessment.v2.json` | Inventory plus `--policy-profile migration-review-v2` | Review a separate local advisory assessment |
| `scan.knowledge.v2.json` | Every scan | Retain the selected KB, sources and exact output hashes |
| `diagnostics.json` | `--diagnostics` | Check inspection scope, coverage and safe failure reasons |
| `cbom.cdx-1.7.json`, `dependency-sbom.cdx-1.7.json` | `--cyclonedx-17` | Exchange separate CycloneDX 1.7 cryptographic and software inventories |

Use `--format all` to save eight files together, including rule explanations and a record of the cryptographic knowledge base used.
Even when you select a single report format, `cbom.json` and `dependency-sbom.json` are still saved.
To add detailed inventory, diagnostics or CycloneDX files, specify the corresponding options in the table.

Choose the HTML and Markdown language with `--lang en|ja`.

CLI JSON actions may include optional `remediation` metadata for the exact selected
recipe: static applicability, prerequisites, cautions, validation, unresolved
conditions, capability descriptions, document citations and a proposed upgrade path when present.
Guidance metadata stays in English with either `--lang` value; source and code
are retained as supplied. Missing metadata means
applicability is unconfirmed. Existing action fields remain available to older
readers; the optional object has a [focused schema](../../schemas/remediation-v2.schema.json).
`matched` describes satisfied static premises; `conditional` requires checking
unconfirmed target conditions. Reference examples are advisory and are not patches.

Remediation format 2 describes checks in words, such as confirming the cryptographic
backend version or peer support. Private knowledge-record keys and development
task numbers are not included. Source citations give document names, editions and
public URLs; local execution evidence is identified as such without repository paths.
Older format-1 reports remain readable using their retained schema.
Files from previous runs are not automatically removed, so use a new output directory for each scan when comparing results.

The following command saves the eight standard files plus native inventory, diagnostics and both
CycloneDX exports, for a total of twelve files:

```bash
pqc-scan scan /path/to/your-product --format all --inventory-json --diagnostics --cyclonedx-17 --lang en --out-dir /path/to/reports/product-scan --rules-dir /path/to/pqc-scan/rules
```

### Why counts differ

HTML and Markdown may group repeated findings for the same location, algorithm
and issue. JSON, SARIF and inventories retain individual records, so counts may
differ. File counts and finding counts are not vulnerability counts.

<a id="inventory"></a>
## Capture richer inventory

`--inventory-json` adds `scan.inventory.v1.json`, recording cryptographic assets
and finding locations in pqc-scan's own JSON format. `--format all` alone does
not save it. To compare inventories later, use the same
`--repository-scope team/project` for both scans. Do not include secrets or
absolute paths in this name. Inventory does not establish actual use or
completed PQC migration.

```bash
pqc-scan scan . --inventory-json --repository-scope team/project --rules-dir ./rules
```

The inventory keeps dependency declarations and resolved-version records distinct.
A declaration alone does not establish the installed version or actual use.
The scanner does not install packages or resolve dependencies.

<a id="cyclonedx"></a>
## Export CycloneDX 1.7

To use cryptographic asset and dependency information in tools that support CycloneDX 1.7, add `--cyclonedx-17`:

```bash
pqc-scan scan . --cyclonedx-17 --rules-dir /path/to/pqc-scan/rules --out-dir /path/to/new-output
```

`cbom.cdx-1.7.json` carries observed algorithm/public-key/certificate assets;
`dependency-sbom.cdx-1.7.json` carries software dependency assertions. To also save
`scan.inventory.v1.json`, add `--inventory-json`. Neither `--format all` nor input SBOM detection enables
this export automatically. The two legacy arrays retain their names and shape.

Read the `pqc-scan` properties and conversion-loss notes as well as the standard
fields. A declared constraint or a version reported in an input SBOM is not proof
of installation. Static references are not runtime protocol observations; missing
facts, trust validation, security strength and certification are not invented.

<a id="diff"></a>
## Compare inventories

Capture both scans with `--inventory-json --repository-scope team/project`, then:

```bash
pqc-scan diff /path/to/before/scan.inventory.v1.json /path/to/after/scan.inventory.v1.json --repository-scope team/project --out-dir /path/to/new-diff
```

Both inputs must use the same repository scope and compatible output formats.
The command writes `scan.diff.v1.json` and `scan.diff.v1.md`. Check changes to
rules, assessment policy and inspection scope as well.

A finding that disappears is not proof of remediation. Ambiguous matches and
differences without evidence of inspection remain unresolved. If a possible file
move is suggested, check the original records and the change.

<a id="saved-assessment"></a>

## Review an organization's migration response from saved evidence

`assess` combines detected cryptographic references with declared organization and
system context to explain where attention is needed, what blocks migration and
what to check next. The scan HTML investigates source findings; the assess HTML
supports migration decisions using saved evidence and business assumptions.

Replace the input and context filenames and choose an evaluation time at or after collection.
Replace `YYYY-MM-DDTHH:MM:SS+09:00` with the actual time, including seconds and timezone offset.
See the [saved-input guide](SAVED-EVIDENCE.md) to prepare the context JSON.

```console
pqc-scan assess saved.inventory.v1.json --input-format inventory-v1 \
  --as-of 'YYYY-MM-DDTHH:MM:SS+09:00' --context migration-context.json \
  --out-dir ./migration-report --lang ja
```

Open `migration.assessment.html` in the output directory using a browser. This
is generated directly by assess; no Markdown conversion, QA server or `serve`
command is required. The browser does not open automatically. The command also
writes `migration.assessment.md` and `migration.assessment.v2.json`. See the
[saved-input guide](SAVED-EVIDENCE.md) for formats and context preparation.

For browser input through saving, follow the [eight illustrated steps](SCANNING.md#web-migration-walkthrough). The sections below explain the generated migration review.

Migration Markdown links each record to shared check lists and candidate details.
Each target retains its own decision and candidate references. Expand its details to read evidence, declarations and reference IDs.

### Read the migration decisions

Check the evaluation time and schedule, then review **Urgent** items. Read each
card's **What to do** and **When to proceed**. Depending on purpose and usage,
cards show migration steps, further investigation or continued review.

Open **Other checks**, when present, to review the remaining items. Undetermined
urgency needs more information and does not mean low risk. A test-only declaration
alone does not resolve known concerns. Work items are paged 20 at a time.

The example below uses four Kubernetes source records with a demonstration declaration of Certificates / PKI and Unknown usage. Urgency remains undetermined. Check the effective algorithm and settings at the listed locations, then reassess.

![Kubernetes migration decisions and next checks](../images/v0.6/v061-oss-guide-web-06-review-en.jpg)

### Check dates and declarations

The top of the report shows evaluation time. An active deadline and lead time on
the same record produce separate **Start by**, **Lead time** and **Migration
deadline** fields in Japan time. Passing the start-by date and passing the
migration deadline have separate labels. The top shows up to three date pairs;
remaining pairs are available in the cards. A goal month is planning information
shown under **Assessment details → Applied declarations and planning**; it does
not set a deadline or change urgency. Declared blockers also appear in details
and, for migration plans, in the compatibility step.

**Applied declarations** summarizes values and record counts. Open a card's
**Assessment details** for its reasons, evidence and planning assumptions.
Counts distinguish assessment records from distinct recorded locations; neither
is a count of deployed uses or confirmed vulnerabilities.

### Inspect locations and save the result

Open **View detection locations** and search by algorithm or filename. Locations
are paged 20 at a time. Use each row's **Details** to read the evidence. When the
original scan report remains in the same local job, details also link to the
original finding.

Use **Save assessment data** at the bottom to save the complete assessment JSON.
CLI `assess` writes HTML, Markdown and JSON. See the
[saved-results guide](SAVED-EVIDENCE.md) to reassess saved inputs.

Switch language and light/dark display on the page. `--lang ja` selects Japanese
for the HTML initial language and Markdown. Assessment uses saved inputs without
rescanning or contacting endpoints.

Distinguish declared purpose and usage from facts checked by the scanner.
"Ready" is also based on declarations and requires deployment and compatibility
validation. For exclusions and continued review, check each card's reassessment
conditions. Zero assessment targets do not establish absence of cryptography,
safety or that no action is needed.

<a id="sarif-locations"></a>

## Read SARIF locations

SARIF 2.1.0 lets compatible development tools display finding locations.
File, line and column are included when known; an unknown column leaves the line
available. Selecting SARIF does not change finding IDs or locations in other outputs.
See the [actual JSON examples](#export-examples) below for reading fields.

Each result's `properties.guidance` retains every occurrence action, including
steps, references, reference code and optional remediation metadata. Existing
messages and `properties.recommended_actions` title summaries remain unchanged.
Rule `help.text` contains advisory reading guidance and only action payloads shared
by every occurrence of that rule; different conditions stay with their own results.
No reference example is emitted as `fixes` or `artifactChanges`.

<a id="export-examples"></a>

### Inspect actual SARIF and CBOM JSON

The images below use Kubernetes `cmd/kubeadm/app/util/pkiutil/pki_helpers.go`. To generate the same formats for your own Kubernetes checkout, specify its path and the bundled rules. The pictured scan includes only this file; counts depend on your selected scope and revision:

```sh
pqc-scan scan /path/to/kubernetes --rules-dir /path/to/pqc-scan/rules \
  --format all --out-dir /path/to/reports/kubernetes
```

Open `report.sarif` and `cbom.json` in a JSON-capable editor or viewer. The images
below are JSON excerpts of actual v0.6.1 output, displayed in a generic local
viewer. They are not pqc-scan HTML screens or GitHub Code Scanning screenshots.
Both languages use the same machine-readable field names and values.

![Actual first SARIF result with rule ID and source location](../images/v0.6/v061-oss-guide-sarif-json.jpg)

In `runs[0].results`, read `ruleId`, `level`, `message` and `locations` together.
The shown result is `GO_TLS_RSA_IMPORT` at `cmd/kubeadm/app/util/pkiutil/pki_helpers.go`, line 25, column 3.
`level: "error"` is a SARIF finding level, not a CLI execution failure.
The message includes the evidence limits and migration guidance. A location
is a static reference, not verified runtime use. See the original file before acting.

![Actual first entry of the flat CBOM with algorithm, usage and location](../images/v0.6/v061-oss-guide-cbom-json.jpg)

`cbom.json` is an array. Each entry records `component`, `algorithm`,
`usage_type`, `location`, `quantum_risk` and `migration_hint`. The example records
`crypto/rsa` at the same location. `component` here is a grouping label, not proof of
an installed software package; `usage_type` is the finding category, not a
verified deployment purpose. `quantum_risk` classifies the reference.

For SARIF alone, select `--format sarif`; the flat `cbom.json` and
`dependency-sbom.json` are still written, together with the KB receipt.
For a CycloneDX CBOM, add `--cyclonedx-17` and open **`cbom.cdx-1.7.json`**.
It uses `bomFormat: "CycloneDX"`, `specVersion: "1.7"`, typed components and
`cryptoProperties`; it is a different document from the flat `cbom.json` shown
above. Read its `pqc-scan` properties and conversion-loss notes too.

<a id="versions-and-identity"></a>

## Product versions and record identity

Identical findings produced with the same binary, rules, input and settings can
be compared by ID. Version upgrades or changes to inputs and settings can change
IDs and counts. Compare binary/rule versions, selected scope and settings together.
See the [v0.6.0 compatibility notes](../releases/v0.6.0.md#compatibility).

## Interpreting source-only records

Algorithm and implementation references help locate possible cryptographic use.
Read the code or configuration at the finding location and confirm its purpose
and use in the deployed system before acting. Informational findings are also
available, but a reference alone does not establish a vulnerability or completed PQC migration.

Several findings at one location do not necessarily represent independent uses
of cryptography. A test path or dependency-file classification alone does not
establish that no action is needed.

<a id="source-excerpts"></a>

## Protected source excerpts

From v0.6, known private-key paths and keystores are excluded before reading and
private-key header findings are retired. Excluded paths belong to the scope and
diagnostics, not to completed inspection or findings proving secret exposure.
Masking remains necessary for unidentified files, mixed bundles and secrets embedded
in source/configuration. See [secret file exclusions and limits](SCANNING.md#secret-files).

Source excerpts show the detected line and up to two lines before and after it.
Ordinary code remains visible while recognized credentials and private or shared
key values are masked. Regions that cannot be inspected sufficiently may be
withheld more broadly. A mask alone does not establish that a valid private key was found.

For a directly imported jsonwebtoken signing call whose three arguments are fully
inspectable literal data, the module/API and recognized RSA JOSE `algorithm` /
header `alg` remain readable. The key, nonempty payload and other option values
stay masked. Variables, expressions, ambiguous bindings/options and inspection
limits retain conservative protection; this is not a general secret detector.
