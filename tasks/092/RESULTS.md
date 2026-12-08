# Task092 results: KB remediation semantics and provenance

[Task definition](task.yaml) · [Requirements](../../docs/user/roadmap/v6.1/REQUIREMENTS.md) · [Design](../../docs/user/roadmap/v6.1/REMEDIATION-DESIGN.md)

## Disposition

Task092 is complete for RG02, RG03, RG04, RG05 and RG27. Applicable validation
and the [independent assessment](REVIEW.md) pass with no unresolved findings.
Final source/document/task-identity integrity is recorded separately without
rewriting the reviewed command evidence. The session owns task092 only. Tasks093 onward and C01-C12 have not been implemented or admitted here.
There are still zero newly admitted working remediation examples.

## Implementation and compatibility

- RG02: existing Message string maps, Recommendation selection, immutable
  KnowledgeSnapshot, Capability/Source records and existing diff/receipt paths
  are reused. No engine, crate, database, network lookup or executable KB record
  was introduced.
- RG03: `remediation-guidance.v1` gates the reserved keys. Validation rejects
  unknown/empty/oversized/partial values, unsupported kinds, incomplete example
  triplets, examples on strategies, expression-bearing identity/reference/example
  values, inconsistent operation IDs, unsupported capabilities, mixed target
  algorithms/library subjects, contradictory known purposes and disjoint known
  deployment premises. Concrete examples require prerequisites, validation and
  direct operation references; cautions are optional and nonempty when present.
  EN/JA variants retain matching validity/disposition, structural reserved keys,
  literal examples, output identity/priority and factual template ID/property sets.
- RG04: direct and textual capability dependencies retain reviewed, date-valid
  capability/algorithm/source records. Capabilities require primary evidence;
  synthetic authority is test-only and fails publication admission. Message's own
  source dates are also checked. Rendering rechecks the evaluation date. Existing
  record review, evidence, supersession, manifest hashing and publication gates
  remain in force. Structural validation does not attest working code.
- RG05: old packages remain readable, schema version/public Body construction are
  unchanged, and unsupported capabilities fail closed. Explicit KB selection
  cannot fall back to bundled knowledge. Queries/rendering reuse the captured
  snapshot. Reserved source-context descriptor namespaces fail as unsupported
  until their bounded consumers exist; this task does not implement extraction
  or applicability selection.
- RG27: the English authoring guide documents exact-source capture, independent
  admission, pinned fixture preparation, meaningful positive/negative execution,
  displayed-code binding, EN/JA maintenance, manifest/diff/publishable checks,
  same-executable updates, versioning and historical retirement. EN/JA user guides
  explain loading failures and the distinction between validation and execution.

The bundled KB data edition becomes `0.6.1`; only the data version and descriptive
record-schema annotation/hash change. Authored knowledge records, rule bytes,
assessment catalog/model versions and machine schemas retain their existing
semantics. The assessment golden changes only its expected KB data edition.
No new capability fact, source admission or report example is adopted.

## Source, inputs and evidence

Baseline HEAD: `939f1ae810acacbce0057435101408f56dbccbc9`.
Final integration HEAD: `cb1fa44f49483418969b55b31f19d123351d2290`.
The concurrent 25-file evidence/quality/distribution/CI commit contains no owned
product changes. Its [independent integration review](evidence/20261206-remediation-01/integration-head-review.json)
confirms source and evidence applicability; it does not approve that other work.
Current closing records use the new compact
[source identity](evidence/20261206-remediation-01/closing-source-identity.json).
Earlier source maps/receipts remain unchanged with their original interpretation. The initial dirty state
and pre-existing tracked/untracked file hashes are in
[baseline.json](evidence/20261206-remediation-01/baseline.json). The handoff and
English task091 matrix/protocol are prerequisites, not execution/admission proof
for examples. Their original files and task089/task090 history are preserved.

Owned product changes are in `crates/pqc_scan_knowledge/src/{remediation,messages,
validation,lib}.rs`. Owned tests are its remediation tests/module registration,
the CLI data-update test/helper, standalone-KEX command regression and the
assessment golden. Documentation changes
are `knowledge/README.md` and the EN/JA knowledge user guides, plus the descriptive
schema annotation and manifest refresh. Task092 owns this result, its definition,
independent review and evidence. Other visible quality/distribution changes belong
to concurrent work and are not part of this implementation.

Evidence is under `evidence/20261206-remediation-01/`. Each check receipt records
argv/cwd, source hashes, tool/configuration, exit result and log hash. Driven CLI
and feature test executable hashes are bound where applicable. The original
`0.6.0` package is captured from HEAD as 111 exact files under `old-kb/`, indexed
by [old-kb-inputs.json](evidence/20261206-remediation-01/old-kb-inputs.json).
Rust/Cargo are pinned to 1.93.1; runs use `--locked --offline`.

## Verification and retained failures

The 12 remediation tests cover positive code/configuration/strategy contracts,
old schema/data reading, exact bounds (eight references, 32 fields, 4,096 bytes),
unknown/conflicting purposes, invalid/unverified/expired references and sources,
EN/JA factual parity, retirement dates and immutable data-only updates. Existing
KB tests also cover bounded packages, unsupported schemas, path/symlink control,
missing facts and snapshot immutability.

The CLI test uses one unchanged executable and fixed synthetic inputs/rules,
changes only a referenced capability, checks semantic diff and consulted IDs,
compares report content excluding generated time, identical nonempty asset arrays
and complete observation payloads except their documented run-bound IDs,
confirms distinct run/observation IDs, and rejects synthetic publishable admission and proves invalid explicit-KB
failure without fallback. It executes neither scanned Java nor KB contents.

Initial targeted failures are retained rather than relabeled: locale-copy test
needed to preserve its factual template after parity became enforced; CLI checks
initially compared generated times and run-local usage IDs, then omitted an
explicit rules directory on the negative invocation. Final tests use a common
repository scope, explicit rules and real `observations` array assertions.
Two early wrapper attempts stopped before launching tests because they were
unnecessarily hashing historical default-cache executables. The first strict observation comparison also exposed that observation IDs
intentionally include run identity; final tests compare stable occurrence/asset
references and all remaining fields while verifying the expected ID difference.
A source-capture attempt was stopped after a formatting mismatch was detected; the shell had
incorrectly continued to Cargo after the preflight failure. No success is claimed
for those attempts. Final checks capture after formatting and assert source
identity inside the wrapper before executing commands.

Native original-checkout `cargo test --workspace` and a focused task-ID rerun
failed because historical `tasks/089/` and `tasks/090/` contain evidence without
`task.yaml`. The existing task-ID test enumerates every directory. No historical
directory or task-ID test was modified or removed. The final validation uses the
unchanged source-capture boundary in `tests/protocol/container_runner.py`, already
documented in `tasks/README.md`: direct task definitions/guide and fixed integration
fixtures are build inputs; other historical evidence is excluded. The same
2,264 captured files are bound by SHA-256 and tested natively without manual
test skips. The default suite passes 1,225 tests; three existing TASK-047
supervisor worker entry points remain ignored by their authored test attributes. This is not a passing original-checkout invocation.
An independent reviewer assessed this boundary and required final input identity
and full-test evidence. Concurrent quality/distribution script changes seen in
the original attempt are recorded and preserved; they are outside the Cargo/Rust checks' actual
consumed inputs. Captured Python-only differences are reassessed below.

The [validation summary](evidence/20261206-remediation-01/validation-summary.json)
binds 31 passing selected command receipts and their raw logs. All commands use
Rust/Cargo 1.93.1; Cargo checks use `--locked --offline`. `cargo fmt --all` was
applied and its owned diff inspected, followed by passing `--check`.

| Final coverage | Result | Evidence |
| --- | --- | --- |
| Default workspace | 1,225 passed, zero failed, three authored worker entries ignored; final test-only changes independently assessed with affected reruns | `snapshot-workspace-final-01.*`, `default-test-evidence-reuse.json` |
| Default changed CLI cases | Probe absence and data-only guidance/trace/hash proof pass | `integrated-default-{probe,remediation}-01.*` |
| Format, workspace Clippy, workspace build | All pass; Clippy uses `--all-targets -- -D warnings` | `integrated-{format,clippy,build}-01.*` |
| TLS, SSH, SSH-KEX and combined features | Separate compile/no-run, KB/probe/resolver tests, same-binary guidance proof and all-target Clippy all pass | `feature-{tls,ssh,kex,combined}-*-02.*` |
| All-feature workspace | 1,291 passed, zero failed, five authored ignores; all-target all-feature Clippy passes | `feature-all-{tests,clippy}-02.*` |
| All-feature focused guidance/hash proof | 13 passed, zero failed/ignored, two A/B packets | `feature-all-remediation-proof-01.*` |
| Actual old/new KB loading and publication validation | Both pass; semantic record diff empty, upstream unchanged; only edition/schema annotation metadata changes | `integrated-{old-publishable,new-publishable,kb-diff}-01.*`, `old-new-manifest-diff-01.*` |
| KB authoring tests | Six pass in the captured final source | `integrated-authoring-tests-01.*` |

The all-feature five ignored entries are four pre-existing bounded TASK-047
supervisor workers and one installed-OpenSSH interoperability test requiring
explicit isolated daemon/keygen execution. The latter remains held under the
existing CI/protocol policy and is not an affected requirement: no protocol,
parser, trust, offer algorithm, OS preparation or KB facts changed. The independent
reviewer confirmed that applicability. No OpenSSH interoperability, authentication
success, held research or C12 completion is claimed.

The initial standalone `probe-ssh-kex` Clippy run exposed pre-existing unused
fixture/import code in `probe_commands.rs`, which previously had no active test
in that single-feature configuration. Its final test-only repair enables the
existing denial helper for KEX, supplies the existing fixed public host pin and
checks exit 3, address denial, no connected peer, zero sent bytes and EN/JA parity.
Default/TLS/SSH/KEX/combined/all affected configurations were rerun; product and
trust code are unchanged. The failure is retained in `feature-kex-clippy-01.*`.

Actual A/B binary/input/KB/manifest/rule/source/output hashes for all six
configurations are indexed in
[same-binary-proof-hashes.json](evidence/20261206-remediation-01/same-binary-proof-hashes.json).
The executable, input and rule hashes match within each A/B pair; KB content
hashes differ. Full original fixture bytes are deterministically regenerated from
the hashed, fixed test source; no scanned input or KB text is an executable runner.

After the passing default run, concurrent Python changes triggered the next
preflight. The independent reviewer verified that these files are not compiled,
read or executed by the Cargo/Rust checks: the sole Python subprocess calls the
unchanged standard-library-only `scripts/knowledge.py`. Rust/Cargo/KB/rules/schema,
fixed Rust fixtures and that script still match exactly. The applicable passing
Rust evidence is retained under the repository's reuse policy; this does not
establish success of those separate Python suites. Every remaining check rejects
new unassessed differences and records current old/new hashes for the seven
independently assessed non-input paths in
[noninput-applicability-v2.json](evidence/20261206-remediation-01/noninput-applicability-v2.json).
The captured source itself remains immutable. Source-layout and test-only reuse
are explicitly scoped; no passing result is claimed for the changed external
Python suites. The two failed source-copy intermediates were reclaimed only after
all original files were reconstructed and rehashed from the retained successful
snapshot plus exact overlays; see
[cleanup record](evidence/20261206-remediation-01/cleanup-failed-source-intermediates.json).

## Storage and execution boundary

Retained reports/logs use the default 100 MiB budget. Dedicated feature/default
build caches have a 12 GiB additional-peak budget and a 5 GiB free-space reserve.
Existing/shared caches and other tasks' artifacts are not pruned. Source capture
and original-KB copies are task-owned and explicitly indexed.

No scanned project or arbitrary KB code is executed, and no scanned dependencies
are acquired. Cargo uses local pinned dependencies offline. No Docker restart,
held performance study, disabled CI job, commit, push, publication or later
numbered task is selected. No report writer/layout/interaction is changed, so
new browser acceptance is not part of this KB-contract change; existing report
contract/compatibility tests remain required and are exercised by the suites.

The final document/link/whitespace and source/task metadata receipt is
[final-integrity.json](evidence/20261206-remediation-01/final-integrity.json).
Task identity/dependencies, original acceptance and historical planning remain
unchanged; only status/description and the execution references are reconciled.
