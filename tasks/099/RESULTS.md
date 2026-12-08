# Task099 execution results

Status: **completed** under the authorized selected-source verification boundary.
All C11-C15 requirements, five products and eight role subcases passed meaningful
execution and independent factual/technical assessment. The original acceptance
criteria and plan remain unchanged. No task100-or-later work, commit, push, merge
or publication was performed.

## Final acceptance

| Clause/product | Mandatory role(s) | Fixed implementation | Passing communication receipt |
| --- | --- | --- | --- |
| C11 nginx | TLS server |1.28.1 / OpenSSL3.5.4|[nginx-v6](evidence/20261207-middleware-01/nginx-v6.json)|
| C12 OpenSSH portable |client and server|10.0p2 / OpenSSL3.5.4|[openssh-v6](evidence/20261207-middleware-01/openssh-v6.json)|
| C13 Apache HTTP Server |server / virtual host|2.4.66 / OpenSSL3.5.5|[apache-v5](evidence/20261207-middleware-01/apache-v5.json)|
| C14 HAProxy Community |frontend and backend separately|3.2.6 / OpenSSL3.5.1|[haproxy-v6](evidence/20261207-middleware-01/haproxy-v6.json)|
| C15 Envoy official non-FIPS |downstream and upstream separately|1.36.4 / BoringSSL0.20250514.0|[envoy-v8](evidence/20261207-middleware-01/envoy-v8.json)|

Each role proves classical Before and hybrid After with authenticated real data
transfer. TLS1.3 uses X25519 versus X25519MLKEM768; SSH uses curve25519-sha256
versus mlkem768x25519-sha256. Wrong trust/identity, no common group, invalid or
unsupported settings/builds and role/default/override cases reject independently.
Hybrid KEX is never represented as PQC certificate or host-key authentication.

[Final checks](evidence/20261207-middleware-01/final-checks-final8.json) bind35
required check receipts plus18 feature CLI commands, exact whole-config exports,
schemas/rules/references, detection/identity/risk/assurance compatibility, privacy,
resource/context controls and actual browser observations. Default workspace:
1312passed/0failed/3existing worker entrypoints ignored; all-features workspace:
1378passed/0failed/5existing ignored entries. Worker entrypoints run through their
bounded supervisors; the unrelated installed-OpenSSH offer collector test remains
explicitly isolated/ignored. No mandatory099 operation was skipped. Four isolated
optional builds/startup/remediation checks and their actual CLI comparisons passed.

[Independent technical completion](evidence/20261207-middleware-01/independent-technical-completion-final8.json)
is PASS with no unresolved technical finding. [Factual applicability](evidence/20261207-middleware-01/independent-applicability-final8.json)
confirms unchanged communication inputs and admitted64 new records. Product source
is `6b4fb4d3d94a63506a3bfb4017b8114ca1a1ad08b7fa96db1638f38df9b102c9`;
actual default build is `63d228eac01ec5cb6cde19f2b141004201e3d19e8a4d8458a732bd2d1f7fc4b5`.
Only completion prose/status/record metadata changed after executable checks;
product/KB/fixtures and task IDs/dependencies remain unchanged. Final metadata
and terminal correspondence are recorded in the closing evidence below.

The original-root historical task_ids failure remains unrepaired and is not
claimed passing. The authorized selected source includes direct task definitions
and frozen integration inputs, and excludes historical task/evidence directories.
Earlier failed attempts and provisional assessments below remain historical.

## Scope, source and preservation

Work started on 2026-12-07 in the existing worktree, HEAD
`1b97b179c39f4e4409e7799c5dc321e0da249717`. No branch/worktree, commit, push,
merge or publication was selected. [Baseline](evidence/20261207-middleware-01/baseline.json)
preserves the initial dirty-path inventory and authority hashes. The handoff
SHA256 was checked against `47d364f2f6ed48b5174a3657934029bcacdd5d37d1a32eb6cf677f91440834de`.
Task098's historical product identity and tests are not unconditional099 proof;
planning/task099/task102 changes since098 remain distinguished from old receipts.

## Fixed environment and operation evidence

[API matrix](API-MATRIX.md), [immutable environments](evidence/20261207-middleware-01/environments.json),
[additive source index](evidence/20261207-middleware-01/source-index-v3.json) and
[owned fixture contracts](evidence/20261207-middleware-01/fixture-contracts.json)
identify the actual executables, linked/bundled implementations, fixed commands
and whole display regions. The initial freeze received an independent scoped
PASS after its provenance correction; that PASS did not admit recipes.

Every dedicated connection retains CA/DNS or SSH host-key/user authentication.
Private keys remain in owned container tmpfs. TLS clients use brief output;
keylog/exporter/session-secret output is disabled. Peers share only an owned
network-disabled namespace and public CA material. No scanned source/dependencies
or arbitrary KB command is executed. Hybrid KEX does not establish PQC authentication.

All eight roles have authenticated classical/hybrid application-transfer evidence.
Fixture/input correspondence and independent factual/data admission passed
([admission2](evidence/20261207-middleware-01/independent-admission2.json)).
Actual final-build CLI/export/browser acceptance passed (details below).
Integrated workspace/feature validation and terminal independent review remain pending.
Proxy TLS legs are varied separately. Origin readiness/application response and
product-specific diagnostics/counters strengthen attribution of rejection controls.

## Failures and corrections retained

- Initial source retrieval failures are retained; exact HAProxy3.2.6 manual/INSTALL
  came from its publisher-checksummed archive, not the moving3.2 manual.
- `openssh-v1` executed its assertions but failed input stability because the
  runner changed during that preliminary run. It is not a passing acceptance run.
- Apache `-t` accepted an invalid Groups value. `apache-v1` failed its expectation;
  later checks test actual startup rejection as well as syntax separately.
- HAProxy `haproxy-v1` failed the assumed wrong-host negative. Exact3.2.6 uses SNI
  first and verifyhost only without SNI; later tests distinguish all four precedence
  combinations. This was a test expectation error, not an authentication bypass.
- Early Envoy requests using HTTP1.0 were rejected426. Dedicated requests and
  admin observations now use HTTP1.1. The wrong-CA counter is fail_verify_error,
  distinct from fail_verify_san; failed counter expectations remain recorded.
- The first old-nginx comparison omitted Docker stdin forwarding and therefore
  failed rather than proving rejection. Corrected runs execute the fixed script.
- Old OpenSSH9.2p1 did not configure against OpenSSL3.5.4. The comparison uses
  the existing compatible OpenSSL3.0.18 environment; no version check is bypassed.
  Missing privilege user/host-key setup in subsequent attempts is retained as
  failure evidence, not mislabeled unsupported-KEX success.
- Independent review found source-context false positives through Envoy metadata,
  multiline quoted scalars, comments and HAProxy names/argument values. The
  bounded subset and regression tests were tightened before production admission.

- The initial full integrated test exposed the old curated-record count assertion
  (3676 instead of3740). The assertion now includes the64 reviewed additions.
- Final4 full workspace tests exposed two legacy configuration-selection
  regressions. New middleware selection constraints are now limited to migration
  plans; the original configuration-selection regression test passes on final5.
- Actual rendered Envoy examples exposed overmasking of the sole
  `private_key.filename` file reference, making the displayed JSON invalid.
  A reference-example-only correction retains a strictly shaped public absolute
  filename while source/evidence and actual secret masking remain protected.
  Final7 independent scoped assessment, three targeted boundary tests and actual
  whole-JSON CLI/browser/manual-copy checks passed. Final6 targeted failures
  (a missing fixture `highlighted` field and quote tokenization mode) are retained;
  both were corrected before the successful final7 targeted run.
- Final5 dispatcher/workspace attempts were explicitly superseded to add the
  independent reviewer's privacy boundary tests. Only identified owned processes
  were stopped; canceled checks remain non-PASS/source-stable records.
- The first final7 Node command used the wrong test path. Its exit1 is retained;
  the corrected canonical `node --test shell/compact-report.test.cjs` passed.
- Metadata CLI attempt1 compared the rule-export root instead of `default/`.
  The helper assertion failure is retained; v2 actual CLI checks and exact default
  rule projection passed without product changes.

## Historical admission and verification gates

[Initial admission assessment](evidence/20261207-middleware-01/independent-admission1.json)
is REQUIRES_CHANGES/NOT_ADMITTED. Its A1-A4 requests cover negative attribution,
role-isolated unavailable environments, local build/provider premises and complete
EN/JA setup. The corrected v2 data received independent admission2 PASS; production data
retain the reviewed body/evidence bytes. That scoped admission does not complete
the task. Required final scanner correctness,
test adequacy, source/version/role selection, schema/reference/compatibility checks,
workspace/features/builds, actual CLI/browser acceptance and terminal record
reconciliation must all pass before099 can be marked done.

## Storage

Initial free space was approximately15GiB. Additional environment peak was budgeted
at3GiB with a5GiB reserve; retained reports/logs remain within100MiB. Existing
compatible Cargo caches are reused sequentially. Prior task outputs/caches are
preserved. Only new099 containers/tmpfs are retired after process exit and secured
receipts; no cleanup authority is inferred for historical files.

## Final7 preliminary integrated acceptance (superseded by final8)

Product snapshot `f5b1b4683e31ee09e7ec4cc82a82acfcfc0d5462a4198fa248dbd10a1de5c7d4`
binds the final7 checks. Actual `cargo build --workspace --locked` output was
frozen separately from diagnostic test-profile binaries at SHA256
`4f50b6945cd55233df65efc2a2ed91e392d72a0bcfe954d8af7b3c78803e6529`.
[CLI acceptance](evidence/20261207-middleware-01/cli-acceptance.json) verifies
whole displayed fixture equality, all eight roles/nine selected examples, code-free
negative contexts, paired machine output, unchanged existing actions/order,
Finding/asset/risk/assurance/reference/inventory/CBOM projections, secret/injection
controls and no SARIF fixes. Current binary with old KB also passed.

[Metadata CLI](evidence/20261207-middleware-01/metadata-cli-final7.json) binds
actual KB info, publishable validation, semantic diff, exact default-rule export
and old-engine unsupported-capability rejection. Schemas and rules remain unchanged.

[Browser acceptance](evidence/20261207-middleware-01/browser-acceptance-final7.json),
[direct JA file](evidence/20261207-middleware-01/browser-canonical-ja-final7.json)
and [browser metadata](evidence/20261207-middleware-01/browser-version-final7.json)
record real rendered observations, whole Envoy JSON/manual clipboard fidelity,
EN/JA light/dark and390x844/1640x1132 layouts, keyboard disclosure and operations
with the dedicated origin server stopped. Native screenshots remain inline in the
owning chat; no local screenshot artifact path is fabricated. The server was
restarted and the final JA tab retained at `http://127.0.0.1:62199/ja/report.html`.

Baseline CLI receipt `source` is the root context at that baseline execution, not
the old binary's build source. The preserved098 binary SHA/build source evidence
establishes its historical identity separately; final7 candidate and historical098
product snapshot are never treated as the same source.

## Final8 correction and acceptance in progress

Final7 workspace correctly failed the existing report private-dump/public-tail
regression. The new reference-example outer region had incorrectly inherited the
literal/comment whole-dump guard. Final8 limits that guard to LiteralData and
CommentData, preserving the original Source boundary for reference examples.
Core reference tests3 and report privacy tests4 passed; Clippy, real build and
Node UI tests passed. Independent scoped technical reassessment found no unresolved
correctness or leakage issue ([final8](evidence/20261207-middleware-01/independent-technical-final8.json)).

Final8 product is `6b4fb4d3d94a63506a3bfb4017b8114ca1a1ad08b7fa96db1638f38df9b102c9`;
actual frozen build is `63d228eac01ec5cb6cde19f2b141004201e3d19e8a4d8458a732bd2d1f7fc4b5`.
[Final8 CLI](evidence/20261207-middleware-01/cli-acceptance-final8.json) and
[metadata CLI](evidence/20261207-middleware-01/metadata-cli-final8.json) passed.
[Exact full EN/JA HTML equivalence](evidence/20261207-middleware-01/browser-content-equivalence-final8.json)
(except two generated-time elements) supports reuse of the actual final7
keyboard/manual-copy/mobile/theme/loaded-offline observations. The final8 JA page
was freshly reloaded and its whole Envoy JSON parsed successfully in the real
browser ([fresh observations](evidence/20261207-middleware-01/browser-acceptance-final8.json)).
All role communication/fixture/runner hashes were rechecked in
[final8 contracts](evidence/20261207-middleware-01/fixture-contracts-final8.json).
This was the pre-closeout state. Workspace/all-features/optional verification and
independent technical approval subsequently passed as recorded in Final acceptance.

## Closing records

[Final metadata consistency](evidence/20261207-middleware-01/metadata-closeout-final8.json)
records the documentation-only delta, unchanged product identity, preserved original
criteria/091 pins, task-ID/dependency inputs and local links. The
[evidence index](evidence/20261207-middleware-01/evidence-index-final8.json) binds
current records and retained artifacts. The
[independent terminal reconciliation](evidence/20261207-middleware-01/independent-terminal-final8.json)
is the final correspondence check after these records are written.
The retained browser tab serves only the owned static validation report at
`http://127.0.0.1:62199/ja/report.html?theme=light&lang=ja`.
