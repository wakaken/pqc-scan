# Task100 pre101 navigation-test follow-up (2026-12-08)

Status: **completed**, with [independent technical approval](evidence/20261208-pre101-navigation-01/independent-technical-assessment.json).
[Terminal correspondence](evidence/20261208-pre101-navigation-01/independent-terminal.json)
records final status, source and preserved history. This small follow-up is
explicitly requested by the user before101. Task101/102 remain unstarted.

The former navigation test expected `Distinguish key generation` although neither
its evidence nor the shipped renderer established that operation. Its last target
was ML-DSA but carried an RSA-module rule, and the two same-file algorithms were
split into separate groups, so the intended algorithm-comparison branch was never
exercised. `API_PY_RSA_MODULE` is an import/module regex, not proof of a key-generation
call or deployed signing operation. Adding that branch just to satisfy the string
assertion would be unsupported and would expand the product UI without a requirement.

Only the standalone Node test changes. The repaired fixture groups cross-file,
single-token and same-file/multiple-algorithm evidence correctly. English/Japanese
checks verify each card's own next step and reject the other two branches. A new
negative control supplies RSA-module rule provenance without operation evidence:
its primary next check matches the same record without that rule, and the canonical
archive is unmodified. Rule provenance may still be displayed in details.

[Final checks](evidence/20261208-pre101-navigation-01/checks.json): **61 navigation
cases passed,0failed,0skipped;3compact cases passed**; Node syntax and diff checks
passed. The old failing diagnostic is preserved in the same run. Product/runtime
Rust, Cargo, KB, rule, schema, CLI and renderer assets are byte-identical to the
previous public6 run. The only captured-input differences are the Node test and
own task metadata; all901previous indexed evidence files and the actual production
binary/cache hashes were checked unchanged. Existing Rust/default/all/optional,
real CLI and browser evidence is reused for those identical runtime inputs;
no new product behavior or browser-layout success is claimed.

Current product/test snapshot: `805bbe8c03bb80b557d93f607de0353d1383747e0510cec577eb474f1fc70c53`.
The former59-pass/1-fail navigation result below remains historical for its recorded
source. It is superseded for the current Node test source by the61-pass result,
not rewritten. This failure could obscure101's report regression baseline even
though it did not break the100 guidance implementation; resolving it before101
removes that ambiguity without implementing101 or reviving withdrawn095UI work.

---

# Task100 execution results

## 2026-12-08 user-facing naming follow-up

Status: **completed** under the approved selected-source verification boundary.
[Independent technical approval](evidence/20261208-public-guidance-01/final-build/independent-technical-completion-public6.json)
confirms implementation correctness, test adequacy and all original acceptance.
Final status/source/evidence correspondence is recorded in the
[terminal assessment](evidence/20261208-public-guidance-01/final-build/independent-terminal-public6.json).
The technical predecessor conditions for101 are satisfied;101 remains pending and unstarted.
This follow-up implements the user's request to stop showing private knowledge
keys and developer task names in report guidance. Original RG15/RG16 acceptance
and all prior records remain binding. No101 implementation is selected.

### Change and user effect

Optional remediation **format 2** replaces recipe/message/capability/source keys,
matcher paths and local receipt locations with readable checks, capability
explanations and document citations. SARIF occurrence guidance and common help
use the same projection; existing SARIF message/title and action/core fields stay
intact. Private full guidance/message/migration/role identity still prevents
common-help conflation when two unknown checks have the same public wording.
Unknown checks stay distinct and ordered. Missing metadata remains unconfirmed;
static applicability does not attest installed support or a completed upgrade.

The new `scan.knowledge.v2.json` receipt links consulted record-content hashes to
numbered public citations. The live saved-review URL and advertised save name
also use v2. Historical v1 schemas/files remain available; old output directories
are not silently cleaned. Canonical Finding/asset/evaluation correlation IDs and
user-supplied names remain intact. Saved-assessment Markdown now uses numbered
sources/editions and removes raw target/decision-ID details; its canonical JSON is
exactly unchanged against the old100 binary using the same input, KB and instant.

The audit covers all bundled message copy (458 messages; 151 private version
interpolation templates are resolved by the existing KB renderer), new guidance,
knowledge receipts, Markdown labels, download routes/names and reference code.
Seventy-three primary-document names were independently checked against retained
bytes, URI, edition and content hash. Only document titles/review metadata change;
cryptographic/API conditions and sources stay intact. Public example aliases/body
text replace developer names. Five products/eight roles were re-executed using the
new exact fixtures and independently re-admitted; the renderer does not rewrite
example bytes. Before/After examples remain advisory and never become SARIF fixes
or artifactChanges.

### Final source and execution

The final product source is dirty HEAD `1b97b179c39f4e4409e7799c5dc321e0da249717`,
snapshot `d7bf29b56807f984fcd0db1c33afedefa7f3c3212af655eb5974ea2742f02ebc`.
The exact selected-source copy is `target/task100-public-final-public6`.
Production CLI is `target/task100-binaries/public6-build-default`, SHA-256
`b312f4abe292c6971f7640e2dc38c02f7590ac9a94dbff7b26cc0e4c57c29f7d`.

[Final checks](evidence/20261208-public-guidance-01/final-build/final-checks-public6.json)
and [input integrity](evidence/20261208-public-guidance-01/final-build/terminal-input-integrity-public6.json)
bind 25 final Cargo receipts, the actual production binary/build/cache, KB/rule/input
hashes, configuration, commands, exits and retained files. Default: **1323 passed,
0 failed, 3 existing ignored**. All features: **1389 passed, 0 failed, 5 existing
ignored**. Both full workspaces, Clippy, builds and fmt passed. TLS/SSH/KEX/combined
optional configurations each passed compilation, startup/remediation tests and
production build; all five feature binaries' actual scan exports match default.

Production CLI replay covers middleware roles plus Java/Node, Go/rustls,
Python/.NET and C/OpenSSL/Ruby owned inputs, EN/JA, unknown/negative/privacy and
old-KB cases. Core JSON, SARIF message/title, CBOM/dependency data and normalized
native identity/reference semantics match old100. EN/JA machine metadata is equal.
Focused schemas validated **778 remediation-v2 objects** and **23 knowledge-v2
receipts**; **26 SARIF files** passed the official 2.1.0 schema. The verifier's
combined count801 includes receipt objects, not801 remediation objects. An actual
v1 baseline's18 guidance objects also pass the retained v1 schema. Package tests
11/11 and compact behavior tests3/3 passed.

The approved selected-source boundary includes direct task definitions and frozen
integration inputs. The known original-root historical `task_ids` failure remains
distinct; these results are not a blanket original-root PASS. The pre-existing
migration-navigation test34 `/Distinguish key generation/` remains **59 pass/1 fail**;
its renderer and test bytes are unchanged from prior100/099. It is not silently
fixed, ignored or counted as passing. Independent technical assessment confirms its
non-applicability to this naming follow-up.

### Rendered observations and evidence limits

[Production browser correspondence](evidence/20261208-public-guidance-01/final-build/browser-final-public6.json)
records actual Chrome158.0.0.0 as reported by HTTP User-Agent, desktop1484x1073 and
measured390x844, English/Japanese reference journeys, keyboard focus, UTF-8
Markdown wording/source labels and live v2 save links/content. External page
subresources/connections are denied by a test-server CSP while loopback remains
available; machine networking was not disabled. Browser OS-save completion could
not be observed through download events. Actual link name/attributes, click,
served HTTP v2 bytes and positive/negative Rust route tests establish this change;
no OS download completion is claimed. Markdown observation is exact generated
plain text, not a claim about third-party Markdown renderer styling.

The no-run test-compilation binary differs from the production Cargo build.
Its earlier CLI/browser evidence is not relabeled as production execution. The
production binary was separately frozen and all actual CLI cases re-driven.
[Complete export equivalence](evidence/20261208-public-guidance-01/final-build/compile-production-export-equivalence-public6.json)
and independent recomputation show ten EN/JA family pairs have identical complete
JSON/SARIF and identical HTML/CSS/JS/source/example text after only exact generated
time forms and native-validated occurrence IDs are normalized. Production browser
pages were then reloaded and observed again.

Intermediate failed/inapplicable/terminated runs, source-swap fixture correction,
Clippy needless-borrow findings, temporary test-server charset/viewport observations
and unavailable browser methods remain retained with explicit dispositions. They
are not final PASS evidence. Reports/logs remain within the announced100MiB budget;
compatible build caches were used sequentially and KB replay cache is separated.
No historical outputs, old task definitions or unrelated dirty edits were removed.

## Historical completion: 2026-12-07

Status: **completed** under the approved selected-source verification boundary.
All original RG15/RG16 acceptance and required execution passed independent
technical assessment. Final metadata/terminal correspondence is recorded below. Original task100 acceptance, RG15/RG16 and dependencies
remain binding; no101+ work, commit, push, merge or publication is selected.

## Scope and implementation

The baseline is HEAD `1b97b179c39f4e4409e7799c5dc321e0da249717`, dirty product
snapshot `6b4fb4d3d94a63506a3bfb4017b8114ca1a1ad08b7fa96db1638f38df9b102c9`.
[Baseline](evidence/20261207-projection-01/baseline.json) preserves original dirty
paths and authority hashes. All092–099 edits and historical evidence are retained.

Reuse the task094/095 private recipe/action-bound supplement, adding only the
selected message identity. `ScanDocument::remediation_message` is an additive,
occurrence/payload-bound locale accessor using the captured snapshot. It masks
localized copy and preserves suppressed examples. Legacy public structures and
construction remain unchanged, and no scanned-source lookup is repeated.

Document-aware JSON adds optional action.remediation; legacy-only writers remain
unchanged. Canonical English metadata includes applicability, prerequisites,
cautions, validation, unknown conditions, capability/source references and the
existing primary/alternative prospective migration plan. Its focused v1 schema
leaves inventory, assessment and CBOM schemas untouched. Missing metadata leaves
applicability unconfirmed. Existing numeric JSON values are preserved.

Document-aware SARIF retains existing messages/title summaries and adds every
occurrence action under properties.guidance. Rule help contains an advisory
explanation and only full-payload guidance shared by every occurrence of that
rule; different prerequisites/migration declarations cannot be merged. Grouped
results reuse computed projections. Reference examples never become fixes or
artifactChanges. Detection, classification, risk, assurance, identity, source
boundaries, action order and native/CBOM semantics are not changed.

## Independent completion and terminal records

[Independent technical completion](evidence/20261207-projection-01/independent-technical-completion-final1.json)
is PASS with no remaining blocker, separately assessing implementation correctness
and test adequacy. [Metadata closeout](evidence/20261207-projection-01/metadata-closeout-final1.json)
checks original task/authority preservation, paired documents and the prose/status-only
post-execution delta. [Evidence index](evidence/20261207-projection-01/evidence-index-final1.json)
binds retained raw artifacts; [independent terminal confirmation](evidence/20261207-projection-01/independent-terminal-final1.json)
closes source, status, results and evidence correspondence. Review records remain
in [REVIEW.md](REVIEW.md). No commit, push, merge, publication or101+ work occurred.

## Acceptance and required execution

| Original owned acceptance | Final evidence |
| --- | --- |
| Minimal private recipe/action supplement, additive exact locale accessor and unchanged legacy public construction | Core matched transport, conflicting English/locale identity, payload mutations, missing snapshot/supplement and suppressed-example controls; all workspace constructors compile |
| Optional canonical JSON metadata, focused schema, original fields/readers and language independence | Schema rejection/boundary/round-trip tests; actual old/new binary comparisons; genuine pre-remediation HEAD KB omission; EN/JA equality |
| Existing SARIF messages/title properties, every occurrence action and safe common help, no patches or CBOM/inventory mutation | Exact legacy-property comparison, complete JSON/SARIF action equality, same-ID/different-declaration intersection test, official SARIF schema and no-fixes assertions |

[Final checks](evidence/20261207-projection-01/final-checks-final2.json) bind33
required/independent receipts to product snapshot
`403259214dd649908d56236b3ee5e86afb19f717d2b18fb273453122645e1bd2`.
The approved selected-source boundary includes direct task definitions and frozen
integration inputs, excluding historical task records/evidence. The known original
root task_ids failure from missing task089/090 direct YAML remains distinct and
unrepaired; no original-root full-suite PASS is claimed.

| Configuration/check | Actual result |
| --- | --- |
| Default workspace |1317passed /0failed /3existing ignored worker entrypoints|
| All-features workspace |1383passed /0failed /5existing ignored entries|
| Default/all Clippy and builds |exit0, fixed Rust/Cargo1.93.1, source/content unchanged|
| Applied cargo fmt, final format/diff checks |PASS|
| probe-tls, probe-ssh, probe-ssh-kex, combined |Each compile/startup/remediation/build exit0 in its isolated compatible cache|
| Real default/all/four optional CLI builds |All machine guidance, SARIF, CBOM/dependencies and normalized native references agree|
| Actual JSON/SARIF metadata and official SARIF schema |134objects validated, no patches|
| Compact Node and read-only doctor |PASS (3Node tests; correct default binary/tool/rule identity)|

Ignored entries exactly match099, and are not converted to successes. Worker
entrypoints are driven by their existing supervisors. The unrelated installed
OpenSSH offer collector remains explicitly ignored, distinct from the unchanged
historical099 mandatory authenticated communication proof.

[Actual CLI comparison](evidence/20261207-projection-01/cli-acceptance-final1.json)
uses the retained099 build, current cargo-build executable, old098 KB and a genuine
HEAD pre-remediation package, with exact input/rule/KB/binary bindings. Existing
JSON values, SARIF messages/title summaries/locations, ordering, Finding/asset
identity, native references, assurance and CBOM remain unchanged. Run-bound
observation IDs are mapped through their actual occurrence-key associations;
asset/Finding IDs are not normalized away. Every occurrence retains complete
reference examples, conditions, cautions, validation and source/capability links.
Synthetic secrets stay masked. No scanned project/dependency/KB example is executed.

[KB/CLI checks](evidence/20261207-projection-01/metadata-cli-final1.json) include
publishable validation, diff, unchanged default-rule export, old-engine rejection,
help/version/list, invalid language/size and positive/negative actual scans with
inventory and CycloneDX1.7. [Feature CLI](evidence/20261207-projection-01/feature-cli-final1.json)
binds every actual feature-cache executable to its final build receipt.

The frozen default build is
`0a48085161e9cd9b5f261663ff90607ca2e70c9796db89388a04e6c75ca4dfdc`, at
`target/task100-binaries/final1-default`; its final cache artifact has the same hash.
This is the cargo-build profile, not a diagnostic cargo-test executable.

Tests also cover unknown/false/conflict/purpose/source/role/declaration boundaries,
old/public constructors and readers, missing/malformed/mismatched metadata,
258unknown-condition schema boundary, admitted4097-character citations, synthetic
secrets/injection and repeated occurrences. Existing rules, KB and all prior
machine schemas remain byte-identical; only the new focused schema is added.

## Presentation, independent applicability and existing failures

[Independent source assessment](evidence/20261207-projection-01/independent-source-assessment-final1.json)
found no implementation/test-design blocker. [Independent CLI/applicability](evidence/20261207-projection-01/independent-cli-applicability-final1.json)
verified binary/source/artifact hashes and full EN/JA report correspondence.
HTML differs only in its two Generated time elements per locale, Markdown in its
Generated line and native-validated run-bound observation IDs; rules HTML is
identical. Task100 changes no rendered presentation/interaction, so no new browser
execution is required or claimed. Existing099 browser observations remain historical
applicability evidence; its server/tab were not touched.

An additional, non-applicable migration-evaluation UI diagnostic has59passed/1failed
(test34's existing English text expectation). It fails identically on099, with
migration.js, migration copy and the test byte-identical. [Baseline reproduction](evidence/20261207-projection-01/supplemental-migration-baseline.json)
and [independent applicability](evidence/20261207-projection-01/independent-diagnostic-applicability-final1.json)
confirm it is outside RG15/RG16 and unchanged HTML/Markdown routes. It is never counted
as a mandatory PASS; withdrawn095 UI work is not reopened and no test is weakened.

Development failures and their corrections remain in raw logs and execution-notes:
stripping-test null insertion, an intentionally invalid duplicate concrete KB
identity, missing Markdown run-ID normalization and a verifier's incorrect probe
subcommand spelling. No product change followed the frozen final1 source capture.

## Evidence reuse and storage

Existing099 communication is historical working-example evidence for unchanged
KB/fixture/environment inputs, not a task100 runtime claim. Task100 executes only
fixed verification commands and reviewed owned fixtures. Static scan inputs and
arbitrary KB code are never executed or resolved. HTML/Markdown old/new equivalence is proven above, independently assessed, and
does not substitute for browser checks when actual presentation changes.

Reports/logs remain within100MiB. Necessary fixed binary66MiB, reproducible
selected-source29MiB and schema helper9MiB are separately retained; the announced
combined estimate is130MiB. Existing compatible caches were reused sequentially
with5GiB reserve and2GiB estimated additional build peak; about12GiB remain free. Only new
run-owned disposable scratch may be removed after its processes exit. Historical
outputs, frozen binaries and pre-existing caches are retained.
