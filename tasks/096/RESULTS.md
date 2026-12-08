# Task096 results

C05 (Go standard crypto/tls) and C06 (Rust rustls) are implemented for the reviewed,
executed fixed environments. Final independent closure is recorded in REVIEW.md.
No task097 onward, report UX redesign, scanned-project execution/dependency
acquisition, commit, push or publication is part of this work.

## Source and preservation

HEAD: `1b97b179c39f4e4409e7799c5dc321e0da249717`, dirty final product snapshot:
`c6feea3d50983d70b9b1ec8298e3e87061fc628c75aa1421d870049c8a4196dd`.
[Capture](evidence/20261207-tls-01/capture-v4.json) binds 548 product files, 75 dirty.
[Preservation](evidence/20261207-tls-01/final-preservation.json) compares the actual
095 rollback snapshot: 15 scoped additions/changes, no removals, all other 533
product files identical. Existing 092–095 edits remain uncommitted and preserved.
Public Rust APIs, detections, finding/asset identity, risk, output ordering,
masking, static-only scanning and resource/path boundaries remain preserved.

## Executed references and admission

Only reviewed owned fixtures were executed, inside pinned images with network
none, read-only root/fixture mount, bounded resources and ephemeral unlogged keys.
All commands, image/code/dependency hashes, exits and binary checks are in the
linked raw JSON/stdout/stderr receipts. Displayed Before/After is the whole reviewed
client source, including imports and authenticated public trust provisioning.

| Clause | Environment and actual behavior | Receipt |
| --- | --- | --- |
| C05 | Go1.24.0 linux/arm64, pinned official golang image; Before classical-only and After hybrid-only peer negotiation; TLS1.3/trust/hostname authenticated; wrong trust/name and disjoint group rejected; explicit X25519 fallback separately succeeds | [go-v9](evidence/20261207-tls-01/go-v9.json) |
| C06 | Rust1.93.1, rustls0.23.27, aws-lc-rs1.13.0/aws-lc-sys0.28.2, non-FIPS, aws_lc_rs/std/tls12/prefer-post-quantum; authenticated TLS1.3 hybrid negotiation and returned negotiated group; wrong trust/name/disjoint group rejected; classical fallback separate | [default-v6](evidence/20261207-tls-01/rust-default-v6.json) |
| C06 preference | Same fixed source without prefer-post-quantum: hybrid remains explicitly available, default preference changes to X25519 | [no-prefer-v6](evidence/20261207-tls-01/rust-no-prefer-v6.json) |
| C06 provider | Explicit ring control rejects hybrid-only peer; missing aws provider cannot compile the displayed recipe | [ring-v6](evidence/20261207-tls-01/rust-ring-v6.json), [no-provider-v6](evidence/20261207-tls-01/rust-no-provider-v6.json) |
| Negative configuration | Missing tls12 feature rejects the retained TLS12 suite constant; Go tlsmlkem=0/default/explicit controls and FIPS-required process reject hybrid; Go1.24 public CurveID does not exist | [tls12](evidence/20261207-tls-01/rust-no-tls12-control.json), [FIPS](evidence/20261207-tls-01/go-fips-on-control-v2.json), [CurveID](evidence/20261207-tls-01/go-no-public-curveid-control.json) |
| Compiler requirements | Declaring Go1.25 on1.24 and Rust1.94 on1.93.1 fails minimum-version enforcement; these are not historical API availability tests | [Go](evidence/20261207-tls-01/go-compiler-version-control.json), [Rust](evidence/20261207-tls-01/rust-compiler-version-control.json) |

Go does not invent a public ConnectionState.CurveID: trusted TLS1.3 negotiation
against a peer restricted to X25519MLKEM768 establishes the hybrid case. Array
order is not claimed as Go preference. Rust availability, default preference and
actual negotiation are separate assertions. TLS1.3 key exchange is not a cipher
suite replacement or PQC certificate authentication. Both examples explicitly
retain classical compatibility; production peer negotiation remains unknown.

[Independent admission](evidence/20261207-tls-01/independent-kb-admission-v6.json)
approved exact sources, capabilities and paired EN/JA messages before
[metadata-only adoption](evidence/20261207-tls-01/adoption.json). Twenty-six Sources,
three Capabilities, four localized Messages, two Recommendations and two closed
Descriptors add 37 records. Recipe versions are execution-admission bounds, not
claims about all versions supporting hybrid TLS. No unexecuted conditional recipe
was admitted. The rustls primary lock is byte-identical to091; ring control only
adds a dependency edge to the already locked package.

## Selection and compatibility

Bounded syntax context enriches only existing TS_TLS_RSA_CIPHER_LITERAL findings.
It recognizes a directly used Go standard Config or explicit rustls aws provider
with a classical override. Shadowing, imports/conflicts, dynamic or mutated values,
alternate providers/configurations, duplicate fields and non-executed string/comment
lookalikes cannot receive the recipe. A string-length suite expression initially
exposed an overbroad context guard; it was fixed and the actual CLI regression
preserves original findings while suppressing the example.

Occurrence-local and scoped project facts remain distinct from target recipe
conditions. Old/missing/constraint declarations never establish an installed runtime.
A prospective upgrade preserves the detected implementation family; unrelated
runtime or adjacent-project versions are not substituted.

[CLI acceptance](evidence/20261207-tls-01/cli-acceptance.json) binds the isolated final
all-feature binary (`cdc6390c5a9202c2b6dc705b89707518da45ab2a09f76d1aa01fc14574796068`),
16 synthetic static files, rules, KB and all output hashes. Both locales have 45
findings and identical machine data apart from generation time. Seven intended
files receive exact reviewed code. Wrong provider/shadow/dynamic cases do not.
095 baseline and same-final-binary/old-KB comparisons preserve identity/source/risk,
CBOM and dependency inventory. Secrets remain absent, hostile markup escaped,
and SARIF has no automatic fixes. [Regression](evidence/20261207-tls-01/name-literal-control-after.json).

## Final-source verification

Commands/configuration/exits/log hashes and test-binary identities are indexed in
[validation-summary](evidence/20261207-tls-01/validation-summary.json). All Cargo
checks use rust-toolchain1.93.1, locked/offline dependencies, two threads/jobs,
debug0/incremental0 and sequential compatible caches.

| Check | Result and applicability |
| --- | --- |
| Selected-source full workspace default/all v2 | 1279 passed/0 failed/3 ignored and 1345/0/5. These are v2 executions; unaffected coverage is reused only under independent v2→v4 applicability assessment. No full-v4 workspace rerun is claimed. |
| Final v4 default/all affected integration | 94 passed/0 failed/0 ignored each; stable actual test binaries; eight affected integration targets |
| Final v4 remediation selection | 2 passed each; separately repeated stable-binary receipts close the recompilation boundary |
| Final v4 format, default/all Clippy and builds | PASS; source unchanged |
| Optional tls/ssh/kex/combined | Separate v2 builds/configuration tests and 14 actual CLI startup/KB/help commands PASS; unchanged path coverage subject to independent final reuse assessment |
| Final root CLI smoke | PASS, [artifact bindings](evidence/20261207-tls-01/smoke-artifact-bindings.json); root binary has its own extended source/hash identity |
| Report JavaScript | 3 shell and 19 compact-report checks passed; unchanged renderer/JS limited reuse |
| Actual EN/JA report | Desktop1280×900, mobile390×844, light/dark, readable conditions, literal code, real After-only copy, keyboard dialog/focus/Escape, loaded-origin-unavailable filter/locale operation PASS; [browser receipt](evidence/20261207-tls-01/browser-acceptance.json), native screenshots in this chat |
| Original checkout task_ids | Expected historical boundary reproduced: exit101 because089/090 definitions are outside current direct task records. This is not a passing original-checkout workspace test. Selected-source snapshots retain direct definitions/frozen inputs and exclude historical task evidence. No records were invented/deleted to hide it. |

Earlier failed fixture diagnostics, initial record-count expectation, stopped v1
orchestration, v3 over-specific fallback assertion, initial optional help spelling,
and the pre-fix adversarial CLI result remain retained. They are not successful
final evidence. The CLI verified-record count now accounts for exactly37 additions;
all other assertions remain intact. Existing migration-navigation failure is not
reopened as report UX work.

## Storage and review

The explained retained binary/report/log budget is160MiB. Lossless archives bind
intermediate KB drafts and the baseline comparison binary; only redundant new
run-owned copies may be removed after verification. Pre-existing caches,095 outputs,
historical evidence and unrelated tasks are preserved. No TLS container is retained.
The loopback report server exposes only generated canonical report outputs.

Independent implementation-correctness, test-adequacy, evidence applicability and
final record reconciliation are recorded in [REVIEW.md](REVIEW.md). The task is complete within the recorded verification boundary; final metadata
reconciliation remains bound by the independent closure receipt.
