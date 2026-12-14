# Task091 results: API and environment freeze

[API matrix](API-MATRIX.md) · [Verification protocol](VERIFICATION-PROTOCOL.md) · [Task definition](task.yaml)

## Disposition and scope

Task091 freezes the RG01/RG13/RG14 prerequisites for twelve families and sixteen required language/role subcases. The evidence supports exact API/version/environment compatibility and the frozen procedure, not adoption of report examples or completion of C01-C12.
No concrete before/after report recipe has been admitted. Full displayed-code correspondence, meaningful family negatives, scanner selection, EN/JA reports, actual TLS/SSH negotiation and applicable independent assessment remain mandatory in tasks095-099 and final integration.

The user selected only task091 in this session, requires English implementation references, prohibits pstack/superpowers and requires a handoff plus another session before the next task. Tasks092-102 remain unchanged and pending.

## Source and changes

- Baseline: develop `6f993143747397ae0b39c649c007e07e2b7b0fb6`.
- Final integration HEAD: `939f1ae810acacbce0057435101408f56dbccbc9`. Two intervening commits from other work affect only CI policy/scripts/tests and their guidance. The [integration review](evidence/20261206-api-freeze-01/integration-head-review.json) binds their exact paths/hashes and records why unchanged product/KB/API inputs retain applicable evidence. The first final check conservatively rejected the changed HEAD; its failure remains in final-validation-attempt01.json.
- Pre-existing uncommitted roadmap and task definitions are recorded with hashes in [baseline.json](evidence/20261206-api-freeze-01/baseline.json). They are not evidence of a different tested product revision.
- This task changes only its definition, English matrix/protocol/results and owned evidence. No product code, default rules, production KB, existing schema, Cargo configuration, formal-verification asset or historical task evidence was changed.
- Evidence run: `tasks/091/evidence/20261206-api-freeze-01/`. Primary-source paths/hashes/locators are in [source-index.json](evidence/20261206-api-freeze-01/source-index.json); immutable targets and pending operation IDs are in [api-matrix.json](evidence/20261206-api-freeze-01/api-matrix.json).

## Completed prerequisite checks

| Criterion | Result and scope |
| --- | --- |
| RG01: twelve real API/environment rows | Exact targets, operation-specific existing or explicitly reserved new Capability IDs, primary-source editions/locators/SHA-256 and positive/negative procedures are frozen for all twelve rows |
| RG13: no fictitious/unverified adoption | The protocol rejects invented APIs, unsupported settings, pseudocode and undefined helpers. No recipe is admitted; conditional remains restricted to a separately working recipe with unconfirmed user premises |
| RG14: displayed-code and evidence contract | Sixteen fixed future fixture IDs, imports/initialization/key handling/region hashes, runner/dependency identity, meaningful negatives and raw result requirements are frozen before implementation |
| Dedicated environment readiness | Selected linux/arm64 image digests and locally prepared image IDs exist; successful bounded API/compiler/backend probes are retained. No host application dependency was modified |
| Repeatability | Exact Node lock, Rust lock, Python wheel report, BC/Ruby/OpenSSH publisher checksums and preparation command/source hashes are retained; derived environments are available on this host |
| Before/after procedure | Input sizes, ABBA sequence, units/denominators, raw/canonical retention, identity comparison, same-binary KB A/B and resource/storage interpretation are fixed before any such measurement |

The source index has 38 provenance entries, including sixteen unchanged admitted Source records and newly captured exact primary editions. Fifteen initially selected retained records matched their stored SHA-256; ten immutable Git blob identities and decoded contents were freshly confirmed against publisher APIs. The additional .NET algorithm record was also matched to its retained bytes. These counts are provenance coverage, not scientific accuracy or example-admission counts.

## Bounded API/environment observations

| Family | Observed result | Receipt |
| --- | --- | --- |
| JCA and BC | Temurin 24.0.2+12 / SUN and BC 1.85 generated ML-DSA-65 keys, signed/verified and rejected altered data; the BC jar matches its publisher checksum | [Java/BC](evidence/20261206-api-freeze-01/java-bc-api-feasibility.json) |
| Node crypto/WebCrypto, JS/TS environment | Node 25.9.0 / OpenSSL 3.5.5 with TS 5.9.3 and types 25.0.0 compiles strict TS and executes the resulting JS sign/verify/tamper checks; WebCrypto ExperimentalWarning is retained | [Accepted typed probe](evidence/20261206-api-freeze-01/node-js-ts-api-feasibility03.json) |
| Go TLS | Exact Go 1.24 API and hybrid configuration compile/run offline; there is no claimed public ConnectionState.CurveID or performed handshake | [Go](evidence/20261206-api-freeze-01/go-tls-api-feasibility.json) |
| rustls | Rust 1.93.1, rustls 0.23.27, aws-lc-rs 1.13.0 and resolved aws-lc-sys 0.28.2 compile/run the pinned provider/config API with hybrid first; no handshake | [rustls](evidence/20261206-api-freeze-01/rustls-api-feasibility.json) |
| Python | cryptography 48.0.0's OpenSSL 4.0.0 wheel generates/signs/verifies and raises InvalidSignature for tampering | [Python/Ruby](evidence/20261206-api-freeze-01/pyca-ruby-api-feasibility.json) |
| .NET | SDK 10.0.100/runtime 10.0.0 on Alpine 3.22.2 with libcrypto3 3.5.4-r0 executes support, key generation, SPKI public-key transfer and sign/verify/tamper checks; experimental encoding annotations remain a qualification | [.NET](evidence/20261206-api-freeze-01/dotnet-api-feasibility.json), [native backend](evidence/20261206-api-freeze-01/dotnet-native-backend.json) |
| Native OpenSSL C/C++ | Both compilers accept/run the real OpenSSL 3.5.4 group setters, accept the hybrid group and reject an invalid group; no handshake | [C/C++](evidence/20261206-api-freeze-01/native-c-cxx-api-feasibility.json) |
| Ruby | Ruby 3.4.7 / openssl gem 4.0.0 / OpenSSL 3.5.4 exposes groups=, accepts the hybrid list and rejects an invalid group; no handshake | [Python/Ruby](evidence/20261206-api-freeze-01/pyca-ruby-api-feasibility.json) |
| nginx | Real nginx 1.28.1 image is built/loaded against OpenSSL 3.5.4; the exact module source has ssl_conf_command and its backend lists the hybrid group. This is not a changed-config/handshake acceptance | [nginx](evidence/20261206-api-freeze-01/nginx-env-api-feasibility.json) |
| OpenSSH client/server | Publisher-checksummed upstream 10.0p2 builds and installs client/server/session/key helpers without host-key generation, reports p2 and lists the real KEX; no client/server reference handshake | [Full environment](evidence/20261206-api-freeze-01/openssh-full-environment.json), [source correspondence](evidence/20261206-api-freeze-01/openssh-source-correspondence.json) |

API preflight is intentionally narrower than reference acceptance: no generic API-name match, successful compilation, accepted setter or supported group list is treated as deployed protection. The full twelve-family/sixteen-subcase release floor remains unchanged.

## Preserved failures and corrections

- Docker backend/CLI initially timed out. The user explicitly authorized a restart. Graceful restart failed; only confirmed Docker.app processes were terminated, Docker was relaunched and API health recovered. There were no running containers after recovery. The restart attempts and observed process targets are retained; no cache prune or unrelated application restart was performed.
- Several guessed candidate image tags returned 404 and were rejected. Published nginx 1.28.1-trixie and .NET 10.0.100-alpine3.22 platform digests were resolved instead. No missing tag was presented as a usable environment.
- The default .NET SDK image had OpenSSL 3.0.13 and was rejected for this purpose. The selected Alpine backend is 3.5.4 and executed the actual operations. The base Ruby gem 3.3.0 lacked groups=; the dedicated, checksum-pinned 4.0.0 environment supplies it.
- RubyGems' unqualified version metadata initially selected the Java-platform gem. That download is retained as rejected provenance for the native environment. The corrected `ruby`-platform publisher entry, downloaded native gem and installed container gem cache share SHA-256 `185711ed93d4e9c9a9db6efea7edb202dfe04f7d3692fbab988e3d84e498ee91`; [the correction receipt](evidence/20261206-api-freeze-01/ruby-native-artifact-provenance.json) records the actual comparison.
- JShell's first quoting attempt printed syntax errors despite exit zero. It is explicitly marked failed; the corrected direct-stdin probe and compiled Java/BC test passed. Exit code alone was not accepted as evidence.
- Two TypeScript attempts failed because the pinned definitions infer CryptoKey rather than the ML-DSA pair. The accepted strict probe uses a fully defined runtime type guard; failing narrowing and conversion attempts are retained separately.
- The aggregate OpenSSH SHA256 URL did not exist, and the current official announcement provides the p2 checksum. The p2 artifact's top directory still says p1; its version header, checksum, matching tag/manpage bytes and built banners all prove p2. No package-name guess was substituted for these facts.
- OpenSSH emitted upstream compiler/Makefile warnings; the complete raw output is retained. These are environment build observations, not silent approval of an upstream implementation or a claim that a required task095-099 check passed.

## Storage, safety and remaining work

Retained task evidence is below the default 100 MiB report/log budget. Software preparation uses dedicated Docker caches/images and a task-owned OS temporary artifact directory recorded in dedicated-artifacts.json; the peak estimate was revised from 6 to 8 GiB and about 59 GiB free remained after preparation. A 5 GiB reserve was maintained. Existing shared/historical caches and task089/090 evidence were not pruned.
No scanned project was executed and no scanned dependencies were fetched. Only explicit dedicated environment artifacts and owned bounded probes ran. No private keys/signature contents were printed. Containers used for preparation have exited; frozen images/cache artifacts remain available for later authorized tasks.

Task091 does not constitute independent approval of a production cryptographic example, new KB record or test harness. Existing admission evidence is reused only for unchanged exact sources. The owner tasks must obtain the applicable independent correctness/factual/test-adequacy assessments before admitting their working examples and closing C rows.
Product workspace/build/feature/CLI/browser checks were not run: no product executable or report presentation was changed here. They remain required by the implementation owners and task102. No before/after performance or corpus-quality result is claimed.

The final task091 document/source/ownership/protected-file and environment-integrity check results are recorded in [final-validation.json](evidence/20261206-api-freeze-01/final-validation.json). Eleven prerequisite integrity checks passed; the repository's exported documentation checker also passed for thirteen English/Japanese documents and 351 local links. Task091 is done for the prerequisite scope above. Task092 must start in a different session with the handoff document; it is not started by this result file.
