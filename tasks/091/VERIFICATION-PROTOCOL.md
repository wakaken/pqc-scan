# Task091: frozen working-example and comparison protocol

[API/environment matrix](API-MATRIX.md) · [Results](RESULTS.md) · [English requirements](../../docs/user/roadmap/v6.1/REQUIREMENTS.md) · [English design](../../docs/user/roadmap/v6.1/REMEDIATION-DESIGN.md)

## Authority, phases and non-admission

Frozen on 2026-12-06 before any v0.6.1 product implementation or before/after resource measurement. Source baseline is develop `6f993143747397ae0b39c649c007e07e2b7b0fb6`; preserve the pre-existing uncommitted roadmap/task definitions recorded in the task091 baseline receipt.
Use English implementation references. This session owns task091 only. pstack and superpowers are prohibited. Before another task starts, use the handoff skill and a separate session; do not execute task092 here.

The completed task091 preflights establish real API names, exact environment/dependency compatibility and a fixed verification procedure. They do not admit report examples, implement scanner guidance, complete C01-C12 or establish migration readiness. Later owners must implement and independently assess the complete displayed example, including the existing-code before case and all required negatives.
Do not execute a snippet just because a KB record says verified. Only reviewed, repository-owned fixed fixtures and an allowlisted runner command are executable. KB values, arbitrary external-KB files, scanned repositories and their dependency files cannot select commands or executable code.

## Immutable inputs and fixture correspondence

Each family owner creates one fixture record per subcase below, before evaluating it. Future fixture files belong to that task, not a scanned third-party project. A record contains:

- Stable fixture ID, owner, source/target operation and purpose, language/configuration role, exact source/target environment references and the corresponding C requirement.
- Official Source identity, edition, locator and raw-byte SHA-256; existing or proposed operation-specific Capability IDs and full version/provider/backend/OS/build conditions. Proposed IDs remain unadmitted until independently checked.
- Exact before/after code/configuration hashes, imports, initialization, key generation/provisioning and any surrounding harness. Identify the exact displayed region and compare its bytes with the compiled/executed region after only documented line-ending normalization. Do not substitute keys, source values or pseudocode into a template.
- Fixed commands as argument arrays, owned input/output paths, bounded timeouts, expected exits, positive/negative assertions, dependency locks and environment/binary hashes. No unresolved helper functions or unrecorded setup commands are allowed.
- Actual observations, unabridged necessary nonsecret output, assertion outcomes, privacy checks and independent factual/correctness/test-adequacy assessment applicable to the final source.

Dedicated test dependencies are prepared explicitly from pinned publisher artifacts. Record package locks, download hashes and image digests. No dependency resolution occurs in the scanner. Test execution uses the prepared environment with networking disabled; TLS/SSH peers communicate only within the owned loopback namespace.
Fail if an expected prerequisite, operation or positive assertion is unavailable or skipped. The selected exact environment is a reproducible target, not a promise about all versions above its minimum. Any changed dependency, displayed region, provider, feature, toolchain, source or protocol requires reassessing affected evidence.

## Sixteen required working subcases

These are frozen future fixture IDs and procedures, not files or tests claimed executed by task091. Every subcase needs a valid before case, valid after case, meaningful negatives, source-bound selection and EN/JA report projection. The family owner cannot close a C row with only another subcase's results.

| Fixture ID | Owner / clause | Required positive result | Required negative/compatibility results |
| --- | --- | --- | --- |
| java-jca | 095 / C01 | Pinned SUN provider generates a new ML-DSA-65 pair; signs and verifies through the documented JCA APIs; provisions the matching public key | Altered message/signature and wrong public key reject; RSA private key cannot be reused; old/missing provider/version cannot select this code |
| java-bc | 095 / C02 | Exact BC 1.85 jar/provider generates a new pair and signs/verifies; runtime and jar checksums match | Wrong provider, absent jar, tampered message and wrong key reject; BC is not silently replaced with BCPQC/BCFIPS |
| node-crypto-js | 095 / C03 | Plain JS uses real node:crypto key generation and null-digest sign/verify with separate public key | Wrong digest convention, altered message/signature and wrong key fail; JWT name/dependency alone does not select this example |
| node-crypto-ts | 095 / C03 | Strict TypeScript compiles against the frozen types and executes the same documented operation | Compiler errors cannot be counted as success; preserve the JS negatives and exact runtime/API identity |
| node-webcrypto-js | 095 / C04 | Node's webcrypto generates a documented ML-DSA-65 key pair and signs/verifies | Tampering/wrong key reject; expose the experimental stability qualification; no browser/JOSE support is inferred |
| node-webcrypto-ts | 095 / C04 | Strict TS compiles and runs with a fully defined checked key-pair narrowing where typings lack that overload | Preserve typing failure controls and runtime key shape checks; do not invent an API, suppress all type checking or call an undefined helper |
| go-tls | 096 / C05 | TLS1.3 succeeds with trusted certificate/hostname checks and an authenticated peer allowing only X25519MLKEM768 | A non-overlapping group fails; a separately allowed classical fallback is recorded as classical, not PQC; do not invent public ConnectionState.CurveID in Go 1.24 |
| rustls-tls | 096 / C06 | Frozen non-FIPS aws-lc-rs provider/features and lock complete a verified TLS1.3 connection; documented negotiated group is X25519MLKEM768 | Wrong provider/features, no shared group and invalid trust/hostname fail or receive the appropriate separate outcome; dependency presence is insufficient |
| pyca-mldsa | 097 / C07 | Exact cryptography wheel/backend generates, signs and verifies with the public key | InvalidSignature for tampering/wrong key; unsupported backend and unresolved version are not positive success or guessed guidance |
| dotnet-mldsa | 097 / C08 | IsSupported is true and a new MLDsa65 key signs; a public-key-only verifier accepts the original and rejects altered data | IsSupported false, wrong key and invalid encoding fail; disclose experimental SPKI APIs and scope any diagnostic acknowledgement to the actual API |
| openssl-c | 098 / C09 | C compiles with the pinned headers/libraries, checks setter returns and completes a trusted TLS1.3 hybrid connection | Invalid/unsupported groups return failure, non-overlap/trust errors fail; accepted configuration alone is not negotiation |
| openssl-cxx | 098 / C09 | The native example also compiles/runs as C++ and verifies the same outcome | Independently exercise C++ compilation and the native negatives; C success cannot close this subcase |
| ruby-tls | 098 / C10 | Exact openssl gem 4.0.0 and backend expose groups= and complete a trusted TLS connection with the documented group observation | Old wrapper without groups=, invalid groups, unsupported backend and trust/hostname errors remain distinct; backend availability alone does not prove wrapper support |
| nginx-tls | 099 / C11 | Actual selected nginx/OpenSSL build parses/loads the owned SSL configuration and negotiates the intended group with a trusted dedicated peer | Invalid directives/groups, unsupported linked backend, inheritance/override, non-overlap and authentication failures are checked; do not assume an annotation is an effective directive |
| openssh-client | 099 / C12 | The built 10.0p2 client loads the owned client configuration and logs the intended KEX with an authenticated dedicated server | Wrong/missing host trust fails; incompatible KEX fails or separately reports an explicitly permitted classical fallback; preserve StrictHostKeyChecking |
| openssh-server | 099 / C12 | The built 10.0p2 server validates/loads its own server configuration, starts with installed helpers and negotiates the intended KEX with a trusted client | Invalid configuration, unsupported/non-overlapping KEX and failed client authentication are exercised; client configuration evidence alone cannot close server coverage |

For cryptographic negatives, assert the documented exception/false return or nonzero exit rather than merely absence of an output file. If a particular signature format rejects malformed bytes by exception rather than false, freeze that exact expected outcome before executing the case.
Generate test keys ephemerally and never print or retain private key bodies, credential values or signature contents in logs, screenshots or reports. Keep private temporary key files outside served report directories and source fixtures. Public trust material may be retained with provenance where required. Do not disable certificate, hostname or host-key verification to make a positive case pass.

## Fixed runner and environment contract

Use the exact images and dependency inputs in API-MATRIX.md/api-matrix.json. The following are allowlisted command shapes for owned fixtures; bracketed paths are fixture-record parameters, not commands provided by KB values and not existing files claimed by this document:

| Family | Compile/validate and execute procedure |
| --- | --- |
| Java | javac with the fixed BC classpath only where required, then java with the owned class output; missing dependencies fail |
| Node | Exact locked npm environment; strict tsc with the frozen target/module/types for TS, then node on the owned JS output; retain JS/TS region correspondence |
| Go | GOTOOLCHAIN=local, GOPROXY=off, GOSUMDB=off; go test on the dedicated standard-library fixture, never scanned modules |
| Rust | cargo test --locked --offline in the owned fixture with the frozen lock/provider/features; no scanner or corpus dependency resolution |
| Python | python -m unittest on the owned module in the prepared wheel environment; do not install/upgrade packages during verification |
| .NET | dotnet run --project the owned console assertion fixture --no-restore, or an independently frozen test runner; a skipped IsSupported check is not pass |
| C/C++ | Separate cc and c++ compilation with warnings checked and exact libssl/libcrypto; run both owned assertion executables |
| Ruby | ruby on the owned assertion fixture in the prepared gem/backend environment; no gem resolution during verification |
| nginx | nginx -t on the owned absolute config, then an isolated foreground server and trusted peer; observe the actual group, not the printed config alone |
| OpenSSH | Installed owned ssh/sshd/ssh-keygen helpers; ssh -G, sshd -t/-T, then an isolated unprivileged-port server/client with exact owned known_hosts and authorized_keys |

Preserve actual command arrays, source/stdin hashes, package reports, image IDs, executable hashes where applicable, commands/exits and raw necessary assertion output. Instrumentation/probes are not product examples: do not copy a preflight's deliberately limited trust setup or lack of a handshake into a claimed complete reference.
For SSH, derive known_hosts from the controlled server's pre-created public key rather than trusting an unauthenticated keyscan. Build/installation must include sshd-session and key tools. The selected install-nokeys path created no host private keys; later fixtures supply their own ephemeral keys.

## Scanner selection and report tests

For every recipe define paired source inputs and expected guidance before execution:

- Exact source/API/library/purpose/configuration and project version matches; supported target prerequisites; both EN/JA projections.
- Missing user deployment conditions produce conditional only for a separately working admitted recipe. Missing source/API/purpose, comments, algorithm-name literals, dependencies and untrusted labels do not produce concrete replacement code.
- Known false, conflicting or unsupported target conditions exclude the recipe. Wrong signing/encryption/KEM/TLS/JOSE purpose or protocol role must not be converted into unknown applicability or a different primitive example.
- Below/at/above documented version boundaries, unresolved constraints, missing/competing declarations, nested projects, excluded/unreadable/truncated manifests and sibling leakage.
- Deterministic order/action identity, duplicate variants, valid terminal semantics, old/external KB packages and custom/untranslated copy fallback.
- Invalid/unverified/expired sources and Capability references, wrong operations, oversized/malformed fields, absent optional metadata and unchanged public constructors/readers.
- All actions and supplements must reach existing formats without changes to detection/classification/assurance, risk/severity/confidence, Finding/asset IDs, ordering or CBOM/inventory contracts except the expressly approved guidance additions.

Actual source/snippets remain separate from reference code. Test grouping on full payload plus supplement and locale identity, including different missing conditions, mixed languages and missing snippets. Verify JSON/SARIF remain language-independent. SARIF fixes/artifactChanges must be absent; reference examples are never patches.
Use synthetic canaries and hostile markup/URLs/fences/control characters to verify redaction/escaping after localization and in clipboard text. No real secret values are fixture inputs. Do not run a scanned project to infer its source facts.

## Frozen before/after resource and compatibility procedure

Task102 executes this procedure after relevant component work. No resource measurement or product scan has been performed by task091. Existing held performance studies remain held; this is a bounded observation of the new guidance's effect, not a representative benchmark or general precision/recall study.

1. Freeze baseline/candidate scanner source revisions plus complete dirty changes, exact rule/KB/input hashes, fixed Rust toolchain, feature configuration, host and binary hashes before collecting results. Build snapshots/caches must not have concurrent writers or incompatible target configurations. Never infer a tested binary from a HEAD SHA alone.
2. Use minimal owned source fixtures with 0, 1, 20 and 200 uniquely located relevant occurrences. Freeze bytes and expected finding tuples before measurement; cover one repeated guidance family and a separately fixed mixed twelve-family acceptance fixture. Do not use a large OSS repository just to measure layout or restart a held corpus study.
3. Keep scope, limits, rules, input and CLI arguments equal across scanner versions. Use JSON-only output for repeated process measurements; generate canonical cross-format EN/JA acceptance artifacts separately. Record whether KB startup/cache is enabled, warmed or unavailable and keep the state comparable; do not claim cold-cache measurements.
4. Perform one documented warm-up per binary/input, then three fixed ABBA cycles per size: baseline, candidate, candidate, baseline. Preserve every sample, failure, invocation, raw timing output, JSON validity/compatibility assertions, output-byte count and hash. Separate timing stderr from machine JSON.
5. On this macOS host, /usr/bin/time -l reports peak resident size in bytes. If a required supported platform uses GNU time -v, record its KiB unit and convert by 1,024 while preserving the raw number. Record elapsed wall time per process. Stage timings are reported only if an actual source-bound collector measures them; otherwise mark stage attribution unavailable and do not invent it. Missing required RG23 stage evidence keeps that criterion unfinished; overall process timing cannot silently replace it.
6. Retain raw samples and report medians/ranges with exact denominators. Explain differences in startup, selection, serialization, KB and report sizes. Check finite bounds, repeated parsing, per-finding full-KB scans, action duplication and non-linear grouping. Do not invent post-hoc percentage gates or claim representative speedups under uncontrolled host load.
7. Compare existing semantic finding/asset/CBOM fields after excluding only documented generated timestamps and approved guidance changes. Review any identity/detection/risk/inspection difference individually; never bulk-update expectations to hide it. For same-binary KB A/B, keep the executable and rules fixed, record hashes before/after and change only supported KB recipe/copy/condition data; preserve receipts and explicit intended guidance deltas.
8. At run creation, identify repeated measurement reports as disposable intermediates. Keep canonical per-source/input artifacts, all raw measurements/assertions, hashes and reproduction inputs. Only after process exit and secured evidence may those new disposable repeats be removed under STORAGE.md. Never overwrite historical/catalog-bound runs. Estimate bytes first and keep retained reports/logs at most 100 MiB by default; explain any necessary larger budget before generation.

Before this task's environment preparation, the host had about 66 GiB free. Software-cache peak estimate was revised from 6 to 8 GiB for rejected comparison images and dedicated dependencies; this is separate from the 100 MiB report/log budget. Keep at least a 5 GiB reserve. Do not prune pre-existing Docker/Cargo/runtime caches or other tasks' outputs. Only task-owned disposable intermediates can be cleaned after evidence is secure.

## Rendered acceptance and admission

Task101 and final reassessment in task102 use the real browser procedure in docs/agent/REPORTS.md. Serve only canonical generated reports from a dedicated 127.0.0.1 directory; never the repository/home. Observe EN/JA, 390px/desktop, light/dark, first screen, actual-source/reference distinction, links/grouping, keyboard/focus, language switching, copy success/rejection/manual fallback and loaded-offline operation without required external requests. Record browser/version, viewport, captures and URL. DOM tests are not substitutes.

Admit a concrete recipe only after official factual/operation/version checks, working displayed-code-bound positive/negative fixtures, relevant selection/report checks and applicable independent assessment. Follow current knowledge authoring verification, EN/JA consistency, source/license terms, manifest/diff/reference and publishable checks. Preserve historical corrections and failed attempts.
Task091 admits zero examples. Conditional cannot mean untested code; no mandatory family may be replaced by strategy text to complete the release. A missing, failed, unexecuted, unsupported or unavailable required item remains unfinished in its owning task.
