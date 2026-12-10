# Task097 final v4 results

Status: **done** for C07 Python cryptography and C08 built-in .NET only.
Final independent implementation-correctness and test-adequacy assessment: **PASS**.
The previous v3 completion remains superseded history below; no later task was started.

## Final source and resource correction

HEAD `1b97b179c39f4e4409e7799c5dc321e0da249717`; dirty product snapshot
`363a21601c5aa68013d9163feec3ca28dad4074310687eae099e710524597042` (559 files, 87 dirty).
[Capture v4](evidence/20261207-signatures-01/capture-v4.json) binds root and
selected-source integration inputs. [Preservation](evidence/20261207-signatures-01/final-preservation-v4.json)
records 20 changed/added product paths, no removals and
539 unchanged baseline files; all092–096 edits and evidence remain.

The independent comparison found the prior C# guidance lookup consumed existing
Names fuel: budget465 lost a later detection and526 changed Complete to Truncated.
The correction records private provenance during the original resolution and only
reads it for guidance. It performs no additional shared-fuel lookup, refund or limit
increase. Factory/typed/var positives and generic, chained, alias, rebind, unknown-call
and ambiguous negatives are covered. The fixed274-byte input's4096-budget comparison
has zero legacy detection/status/diagnostic differences. The last pure raw-name
predicate leaves those factory names unchanged; its applicability is independently
assessed, not misrepresented as a newly rerun4096 comparison.

[Budget repair](evidence/20261207-signatures-01/independent-budget-fix-v4.json)
and [final static assessment](evidence/20261207-signatures-01/independent-static-final-v4.json)
close that regression. Fixed465/526/538 budgets also have observable regression tests.
Public API, detection/classification/risk, IDs/order, redaction, output formats and
resource/path/symlink limits remain preserved. No report UX redesign was resumed.

## Final integrated checks

The frozen [v4 validation index](evidence/20261207-signatures-01/validation-index-v4.json)
binds commands, source/dirty inputs, exact test/CLI binary hashes, exits and raw logs.
Rust1.93.1, locked/offline dependencies, jobs/test threads2, debug0/incremental0,
configuration-specific caches and isolated short TMPDIRs were used.

| Check | Final result |
| --- | --- |
| Fresh selected-source default full workspace |1286 passed, 0 failed, 3 existing ignored; actual test binaries stable before/after. |
| Fresh selected-source all-feature full workspace |1352 passed, 0 failed, 5 existing ignored; actual test binaries stable before/after. |
| Default/all Clippy, build, format |PASS; all-target warnings denied, source unchanged. |
| tls/ssh/kex/combined startup/remediation |32 tests pass,14 actual CLI startup/KB/help commands pass; no network peer probed. |
| Final actual CLI/exports |65 findings,9 intended reference files; exact EN/JA code, unchanged identity/risk/CBOM/inventory, source-negative/privacy/escaping controls, old-KB compatibility and old-engine/new-KB rejection PASS. |
| Final KB diff |Exactly28 added records, no old changed/removed records; publishable validation PASS. |
| Final actual browser |Canonical EN Python and JA .NET rendered;1280×900 light and390×844 dark, source/conditions/code, keyboard focus and loaded-origin-unavailable search/reset/locale checks PASS. |

The original checkout's historical task_ids exit101 from missing direct089/090
records remains a failure. Full-suite passes use the approved selected-source
boundary retaining direct task definitions and frozen inputs, excluding historical
evidence trees. They are not original-root full-suite PASS. No required signature
operation is replaced by an ignored test, IsSupported=false or a skipped positive.

## Native examples, admission and limited evidence reuse

C07 actually generated ML-DSA-65 keys, signed, transferred raw public bytes and
verified with a public-only verifier using Python3.12.12, cryptography48.0.0 wheel
and bundled OpenSSL4.0.0. C08 did the same using SDK10.0.100/runtime10.0.0,
Alpine3.22.2 linux/arm64 and OpenSSL3.5.4-r0, with a public-only SPKI verifier.
Both reject tampering, wrong keys, bad/truncated signatures and invalid public encodings.
Python UnsupportedAlgorithm on source-built OpenSSL3.0.18, provider configuration
InternalError, invalid-encoding errors, .NET PlatformNotSupportedException on
OpenSSL3.0.13 and CryptographicException are kept distinct.

[Explicit unchanged-evidence reuse](evidence/20261207-signatures-01/unchanged-evidence-reuse-v4.json)
verifies every consumed language fixture/lock against the native receipts and exact
local immutable image IDs. The additive unittest is not called by those fixed
commands; the Python provider run does not consume the changed .NET Before sibling.
The native examples/KB records were unchanged by the C# metadata repair. This is
scoped reuse of actual executions, not a claim of new native runs. Both Rust full
suites ran freshly. Earlier API preflight/TLS success never substitutes for signing.

Independent primary-source/API and execution assessment preceded admission of paired
EN/JA records. Existing keygen/sign/verify capabilities are reused; four SPKI/raw-key
export/import capabilities and16 sources accurately cover their own operations.
.NET10 SPKI import/export alone are experimental SYSLIB5006; the examples disclose
that qualification and acknowledge only those lines. New keys and authenticated
public-key provisioning remain deployment requirements. Declared versions, missing
runtime metadata and source references do not attest actual installed support;
unknown/conflict/wrong-library/wrong-purpose cases do not gain unsupported recipes.

[Final browser receipt](evidence/20261207-signatures-01/browser-acceptance-v4.json)
binds the final CLI binary and HTML. Entire canonical EN/JA HTML, code, localized data,
styles and scripts match the prior actual browser artifact except generated-time
metadata. Earlier native pointer/clipboard copies and other viewport combinations
are reused only under that exact equivalence; fresh final clipboard copying is not
claimed. Fresh final rendering, keyboard and origin-unavailable checks are recorded.
Screenshots are native CUA outputs in this chat. Existing navigation limits remain.
[Japanese report](http://127.0.0.1:62098/ja/report.html?theme=dark&lang=ja)
is served only on loopback by the owned quiet delivery server.

## Independent closure and retained history

[Final technical assessment](evidence/20261207-signatures-01/independent-technical-final-v4.json)
and [REVIEW.md](REVIEW.md) independently assess correctness, tests and evidence
applicability. [Final record reconciliation](evidence/20261207-signatures-01/independent-post-record-v4.json)
binds the final records after the technical verdict. The
[author closeout binding](evidence/20261207-signatures-01/closeout-record-bindings-v4.json)
records the pre-terminal REVIEW hash without introducing a recursive hash.

[Storage](evidence/20261207-signatures-01/retention-final-v4.json):
225.52MiB before closeout, within the explained240MiB budget,
with more than5GiB free. A pre-archive accounting check observed243.78MiB,
above the240MiB budget; the redundant new v3 source directory was then replaced
by its verified lossless archive, bringing retained storage within budget.
Prior v3 selected-source bytes were losslessly archived
and verified before retiring only their new run-owned redundant directory. All
historical failures, prior completion/reopening records, images, final binaries,
other tasks and pre-existing caches are preserved. The original v3 record set is
also bound under superseded-v3-records. No commit, push, merge or publication occurred.

## Superseded v3 results, retained verbatim

# Task097 results

Status: **done** for C07 and C08 within the verification boundary below.
Independent implementation-correctness and test-adequacy assessment: **PASS**.
Final metadata is separately bound by the post-record reconciliation receipt.
Only task097 is owned; no later task, report UX redesign, commit, push or publication.

## Source and preservation

HEAD `1b97b179c39f4e4409e7799c5dc321e0da249717`; final candidate product snapshot
`3bb5d4a1028721ee61965016b3dde6c1089c1fca7b7f09c4f1ec30298c88e042`.
[Capture v3](evidence/20261207-signatures-01/capture-v3.json) binds actual dirty
source and the selected-source integration snapshot. The preserved baseline is
096's final `c6feea3d50983d70b9b1ec8298e3e87061fc628c75aa1421d870049c8a4196dd`.
Existing 092–096 code, records, outputs and task definitions are retained.
[Final preservation](evidence/20261207-signatures-01/final-preservation.json)
records19 scoped changed/added product paths, no removals and539 unchanged prior files.

Public Rust constructions/signatures, detections, classification, risk/assurance,
finding/asset identities, ordering, output schemas, masking, finite source reads and
path/symlink boundaries remain unchanged. Source binding enriches accepted findings
only. No scanned project, its dependencies or arbitrary KB code is executed/fetched.

## Executed references

The full Before/After files are fixed owned fixtures. Runs use immutable images,
network none, read-only fixture/root mounts, bounded resources and unlogged ephemeral
keys. Commands, exits, source/input/environment/native binary hashes and nonsecret
raw stdout/stderr are retained in each linked receipt.

| Clause | Actual environment and behavior | Receipt |
| --- | --- | --- |
| C07 positive | Python3.12.12, cryptography48.0.0 wheel/OpenSSL4.0.0, cffi2.0.0, pycparser2.23; RSA-PSS Before; ML-DSA-65 keygen/sign/public-only raw-key import/verify; tampered message/signature, wrong key, truncated signature and invalid public encoding rejected | [Python v3](evidence/20261207-signatures-01/python-positive-v3.json) |
| C08 positive | SDK10.0.100/runtime10.0.0, Alpine3.22.2 linux/arm64, libcrypto3 3.5.4-r0; RSA-PSS Before; ML-DSA-65 keygen/sign/SPKI public-only verify; tamper/wrong-key/signature truncation/invalid SPKI and signing with public-only key rejected | [.NET v3](evidence/20261207-signatures-01/dotnet-positive-v3.json) |
| C07 unsupported backend | Same cryptography48.0.0 source-built with actual OpenSSL3.0.18; UnsupportedAlgorithm, then displayed After exits before signing; not positive success | [Unsupported v3](evidence/20261207-signatures-01/python-unsupported-v3.json) |
| C08 unsupported platform/backend combination | Same SDK/runtime10 on Ubuntu/OpenSSL3.0.13; RSA Before succeeds, After throws PlatformNotSupportedException and exits134; not a successful skipped operation | [Unsupported v2](evidence/20261207-signatures-01/dotnet-unsupported-v2.json) |
| C07 provider misconfiguration | Original positive wheel with unavailable provider properties fails closed with InternalError/RNG fetch failure; distinct from UnsupportedAlgorithm or invalid encoding | [Provider v2](evidence/20261207-signatures-01/python-provider-unavailable-v2.json) |

The positive wheel is never replaced with the comparison build. Frozen wheel locks
come from091; .NET has a fixed global.json, dependency-free package locks and cleared
NuGet sources; the owned project targets net10.0. The negative build uses pinned PyPI source/build-tool artifacts,
its original Cargo.lock and --locked. [Build v5](evidence/20261207-signatures-01/negative-build-v5.json)
and [retained artifacts](evidence/20261207-signatures-01/negative-artifacts.json)
bind the actual compiled wheel/native module and OpenSSL3.0 library.

The exact .NET10.0.0 source annotates SPKI import/export as experimental SYSLIB5006,
not the entire MLDsa type or GenerateKey/SignData/VerifyData. The example acknowledges
only the affected API lines, discloses the qualification in both locales and makes
no stable-encoding/protocol-interoperability promise. New keys and authenticated
public-key provisioning are required; in-memory transfer demonstrates the fixture
only. JWT, TLS and certificate migration are separate.

## Admission and source selection

[Independent API facts](evidence/20261207-signatures-01/independent-api-review.json)
and [RSA facts](evidence/20261207-signatures-01/independent-rsa-api-review.json)
precede [v3 limited admission](evidence/20261207-signatures-01/independent-kb-admission-v3.json).
[Adoption](evidence/20261207-signatures-01/adoption.json) changes only reviewer
attribution and manifest hashes from that approved draft. Twenty-eight records add
16 Sources, four export/import Capabilities, four EN/JA Messages, two Recommendations
and two source descriptors. Existing operation-specific keygen/sign/verify
Capabilities are reused within their admitted bounds.

Python selection is intentionally limited to direct module-level cryptography RSA
generation with the same unmodified key's PSS signing call, recognized rsa/padding/
hashes imports and no earlier unknown calls. Aliases, nested scopes, wildcard imports,
namespace/key rebinding, dynamic builtin access and unknown mutation helpers suppress
code. Calls, nodes, bytes and traversal are bounded. C# requires a direct built-in
RSA.Create receiver with an RSA/var declaration followed by SignData; broad nominal
class/key detections retain their prior behavior without gaining signature purpose.

The new signature-reference-context.v1 engine capability gates these semantics.
Current binaries retain old-KB behavior; incompatible old engines reject the new
package explicitly. Occurrence facts and nearest-project declarations remain
separate from future target support. Old/missing/constraint declarations explain an
upgrade and never prove the installed runtime/backend; conflicts and known false
target conditions suppress the recipe. No sibling/global runtime fact is borrowed.

## Final-source checks

Commands, feature/profile/thread configuration, exits, source/dirty identities,
actual binary hashes and raw-log hashes are frozen in the nonrecursive
[validation index](evidence/20261207-signatures-01/validation-index.json).
Cargo uses Rust1.93.1, locked/offline dependencies, jobs/test threads2,
debug0/incremental0, short isolated TMPDIRs and configuration-specific caches.

| Required check | Result and exact scope |
| --- | --- |
| Selected-source full default v2 |1285 passed,0 failed,3 existing ignored. Independent v2→v3 reuse covers the equivalent Option predicate and README-only change; this is not a fresh full-default-v3 run. |
| Final source v3 all features full workspace |1351 passed,0 failed,5 existing ignored; compile-first/stable test binaries and source identities retained. |
| Final default affected source/core/knowledge |19+21+9 passed,0 failed/ignored; stable follow-up executions close core/knowledge recompilation boundaries. |
| Final default/all Clippy and builds; format |PASS, all targets with warnings denied; applied formatter and final check; unchanged final source. |
| Optional tls/ssh/kex/combined |32 startup/remediation tests pass, with separate compile/execute receipts and configuration-specific binaries;14 actual CLI info/publishable/help commands pass. |
| Owned native signature fixtures |Both complete Before/After references and relevant rejection controls pass in their fixed environments; supplemental Python unittest entry passes. Unsupported operations are not counted as positive. |
| KB publication and diff |Final retained all-feature executable validates --publishable; diff contains exactly28 added records and no changed/removed old records. |
| Real CLI/export compatibility |65 findings and9 intended recipe files; exact displayed code, EN/JA native parity, old-KB compatibility, old-engine/new-KB rejection, unchanged identity/risk/summary/CBOM/inventory, privacy and no SARIF fixes. |
| Actual EN/JA browser |1280×900 and390×844, light/dark, visible conditions/source/code, native After-only copy, keyboard dialog/focus and loaded-origin-unavailable search/reset/locale operations pass. |
| Unchanged renderer/JS |Scoped096 evidence reuse; renderer and JS inputs match. New recipe content has fresh actual CLI/browser evidence. |
| Original checkout task_ids |Historical exit101 reused for the unchanged089/090 missing-direct-definition boundary; not rerun or relabeled PASS. Full passing runs use approved selected-source inputs retaining direct definitions/frozen integration inputs and excluding historical task evidence. |

[CLI acceptance](evidence/20261207-signatures-01/cli-acceptance.json) and
[independent CLI/reuse assessment](evidence/20261207-signatures-01/independent-cli-reuse-v3.json)
separate the096 comparison binary/source, the root checkout at comparison time,
and the final097 source/binary. One fixed final executable drives current/old-KB
comparisons without rebuilding. The baseline is not mislabeled final root source.
[Browser observations](evidence/20261207-signatures-01/browser-acceptance.json)
retain actual clipboard comparisons: Python803 and.NET2059 characters, equal to
the displayed After after removing a terminal LF. Screenshots are native CUA chat
outputs, not invented local files. The original owned server was stopped and curl
returned7 before already-loaded controls were exercised. The quiet delivery server
serves only canonical reports; future reloads cannot modify the frozen HTTP log.

The unchanged root-layout failure and prior migration-navigation limitation remain
outside this scoped implementation. No old process record is deleted and no report
UX improvement is restarted. No existing ignored Rust worker replaces a mandatory
Python/.NET positive operation. All failed/stopped intermediate runs remain history.

## Failures and corrections

Earlier draft/API preflight success is not completion. Independent review corrected
an exact-source locator, rejected wildcard imports, and found dynamic Python binding
mutation paths. Those paths and their negative tests were fixed; the independent
[static v2 assessment](evidence/20261207-signatures-01/independent-static-v2.json)
closes the findings. The pre-fix workspace attempt was stopped, with its partial log
and [cancellation](evidence/20261207-signatures-01/cancel-default-workspace-v1.json)
retained; it is not a full-suite pass.

Negative-environment preparation retained failed attempts for Docker image-ID FROM
resolution, missing setuptools, an unsuitable system backend and incompatible glibc.
The final v5 build explicitly supplies OpenSSL3.0 headers/libraries in a separate
prefix. An initial negative run completed its cryptographic assertions but failed
an artifact hash command hidden by tmpfs; the corrected complete v3 run is counted.
A provider-disabled probe produced InternalError rather than UnsupportedAlgorithm;
its failed expected-diagnosis receipt and the correctly classified v2 remain.
The v2 Clippy checks rejected one nonminimal boolean expression; the equivalent
is_none_or form passes final default/all Clippy. Initial source-context tests exposed import AST handling, C# receiver ordering and
an insufficient nominal-type gate; passing final tests must use the corrected source.

## Storage

The explained retained evidence/binary/source budget is180MiB. Approximately140MiB
is retained, including the actual driven executable and final selected source. Dedicated software
build caches are separate, with a5GiB free-space reserve. Preserve earlier task/cache
outputs and all required negative evidence. No broad Docker/Cargo prune is authorized
or performed. [Lossless intermediate archives](evidence/20261207-signatures-01/archived-intermediates.json)
secure v1/v2 source bytes before retiring only those new redundant directories.
Pinned download duplicates were removed only after equality to retained artifacts
and final Dockerfile identity were verified. [Retention](evidence/20261207-signatures-01/retention-final.json)
records scope, free space, no active signature containers and the quiet report server.
Final independent record reconciliation is required before closure.

## Independent final closure

[Final technical assessment](evidence/20261207-signatures-01/independent-technical-final-v3.json)
**PASS** and [REVIEW.md](REVIEW.md) confirm implementation correctness, test adequacy,
source/evidence applicability, admission and preservation without technical blockers.
The reviewer checked the source, actual outputs and browser observation bindings;
independent visual/browser replay is not claimed.

[Post-record reconciliation](evidence/20261207-signatures-01/independent-post-record-v3.json)
binds final task status, results, paired roadmap notes, review transition, frozen
validation index and unchanged final product source. The nonrecursive
[author closeout binding](evidence/20261207-signatures-01/closeout-record-bindings.json)
retains the technical-review hash before the terminal review append.
This closes only097;098 onward remain unstarted. No commit, push, merge or publication.
