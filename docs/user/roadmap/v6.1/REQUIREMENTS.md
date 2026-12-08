# v0.6.1 remediation guidance requirements

## 2026-12-08 task102 integrated acceptance

Task102 completes technical verification of all RG01-RG30 and fifteen families/twenty-one language-role subcases on the unchanged final101product source. Actual same-binary KB-only updates, integrated safety/compatibility and the frozen091resource comparisons passed independent correctness/test-adequacy assessment. Earlier final-source workspace/optional-feature and real EN/JA browser evidence remains applicable only within the verified source/input/binary boundaries; new hostile-display browser observations supplement it. [Results](../../../../tasks/102/RESULTS.md) and [independent assessment](../../../../tasks/102/REVIEW.md) retain measurements, individually explained differences and final correspondence. [Task102](../../../../tasks/102/task.yaml) owns completion status. Earlier dated registration/status notes below remain historical. These results neither publish a release nor establish user-environment support, production deployment or unmeasured general OSS quality; held work remains held.

## 2026-12-08 task101 bilingual human guidance

Task101 implements RG17/RG18/RG19/RG20/RG24 in the existing HTML/Markdown renderer. Redacted detected source is separate from reference before/after examples. Occurrence guidance retains exact action, private supplement and selected EN/JA message identity; shared guidance is used only for complete matches. Conditions, cautions and validation remain reachable at each occurrence. HTML provides responsive comparison, after-only copying and localized accessible manual copying when clipboard permission is denied. Source and code are not translated. [Results](../../../../tasks/101/RESULTS.md) and [independent review](../../../../tasks/101/REVIEW.md) record final-source checks, actual browser/clipboard observations and evidence applicability; [task101](../../../../tasks/101/task.yaml) owns current status. Task102 remains unstarted. Original requirements and historical planning notes below are preserved.

[日本語](REQUIREMENTS.ja.md) · [Current state](CURRENT-STATE.md) · [Design](REMEDIATION-DESIGN.md) · [Roadmap](ROADMAP.md) · [Tasks](TASKS.md)

## 2026-12-07 task 099 middleware scope expansion

Add Apache HTTP Server (C13), HAProxy (C14) and Envoy (C15) to 099. Preserve C01-C12 and their evidence; the current mandatory floor is fifteen families and twenty-one language/role subcases. All added families require authenticated real communication and positive/negative tests, not strategy-only coverage. Task 099 owns the additive exact API/environment freeze; 102 reconciles integrated evidence. [Task 099 plan](../../../../tasks/099/PLAN.md) is authoritative. This revision plans work only; no new example is implemented, executed or admitted.

## 2026-12-06 source-preserving policy clarification

[Migration policy and task095 gaps](MIGRATION-POLICY.md) supplements RG06–RG11 and C01–C12: prioritize the detected implementation/API family, use scoped version information to explain required upgrades, and separate different implementations/distributions as alternatives. Distinguish the current environment from a proposed future target and its independently executed example. Preserve known-incompatibility rejection and the working-example admission gate.

The original six-example completion did not implement this policy. Task095 was reopened to correct shared selection and Java/Node routing; its current acceptance is recorded in [task095 results](../../../../tasks/095/RESULTS.md). Java JSSE hybrid TLS is an additional operation outside the original C01–C12 matrix; signature execution does not complete it. Original clauses, owners and historical evidence below remain intact.

## Purpose and baseline

Help users decide what and how to change by adding accurate reference examples and migration strategies to existing static findings and risk reports, reusing the KB and recommendation/reporting mechanisms.

Source baseline: develop `6f993143747397ae0b39c649c007e07e2b7b0fb6`. Registration date: 2026-12-06.

This change registers documentation and pending task definitions only. The following clauses are mandatory future acceptance, not completed implementation or execution proof. The user requested directory v6.1; the product version is v0.6.1.

## Mandatory clauses and primary ownership

Each clause has exactly one primary owner. C01-C15 owners deliver complete knowledge, implementation and positive/negative execution for their families. Task 091 freezes prerequisites; it does not complete the examples. Task 102 reconciles final evidence and cannot substitute for missing component implementation/tests.

| ID | Required behavior | Primary owner | Required evidence |
| --- | --- | --- | --- |
| RG01 | Freeze all twelve API/environment rows, official editions, conditions and positive/negative verification procedures before dependent implementation. | [091](../../../../tasks/091/task.yaml) | API/environment matrix and source hashes |
| RG02 | Reuse the existing Recommendation Engine and KB record kinds; support recipes through data within the established expression capabilities, without a new engine or crate. | [092](../../../../tasks/092/task.yaml) | KB contract and data-only update cases |
| RG03 | Validate remediation fields, complete before/after triplets, bounded values, operation consistency and EN/JA parity without breaking the existing record shape. | [092](../../../../tasks/092/task.yaml) | Schema/semantic positive and rejection tests |
| RG04 | Preserve independent knowledge admission, exact primary sources, manifests, date validity, supersession, reference integrity, kb diff and receipt dependencies. | [092](../../../../tasks/092/task.yaml) | Admission and broken/expired-reference controls |
| RG05 | Keep one immutable selected snapshot per run and reject unsupported engine capabilities; new binaries must read old KB packages and must not silently substitute another KB. | [092](../../../../tasks/092/task.yaml) | Old/new/external-KB compatibility tests |
| RG06 | Bind canonical algorithm, operation, language, library/API and configuration format/directive to the exact trusted source occurrence. | [093](../../../../tasks/093/task.yaml) | Occurrence-bound source fixtures |
| RG07 | Distinguish API references, actual configuration syntax, comments/display text, algorithm-name literals, dependencies and ambiguous evidence without promoting assurance. | [093](../../../../tasks/093/task.yaml) | Call/comment/name/dependency and shadowing pairs |
| RG08 | Use bounded nearest-project declarations; keep exact, constraint/unresolved, missing and conflicting versions distinct; never borrow sibling or unrelated runtime/backend versions. | [093](../../../../tasks/093/task.yaml) | Monorepo, nested, conflicting and unreadable declarations |
| RG09 | Produce matched, conditional or strategy by separating a known source/API/purpose match from target deployment premises. Conditional requires an independently execution-verified recipe. | [094](../../../../tasks/094/task.yaml) | Three-state and missing-source controls |
| RG10 | Exclude known-incompatible recipes, preserve unknowns and conflicts, and never interchange signature, encryption, KEM, TLS authentication/key agreement or JOSE identifiers. | [094](../../../../tasks/094/task.yaml) | Below/at/above bounds and purpose mismatch cases |
| RG11 | Preserve deterministic ordering, valid terminal semantics, action identity and deduplication; unknown or conditional advice cannot stop later safe guidance. | [094](../../../../tasks/094/task.yaml) | Order, duplicate-ID and terminal regressions |
| RG12 | Provide useful strategies for PHP, major frameworks and existing infrastructure/configuration signals when no concrete recipe is justified; do not invent runtime support. | [094](../../../../tasks/094/task.yaml) | Coverage matrix and negative selection cases |
| RG13 | Freeze the prohibition on fictitious APIs, pseudocode, undefined helpers and unsupported settings, and the dedicated-environment execution/admission policy. | [091](../../../../tasks/091/task.yaml) | Authoring/admission protocol; enforced by C01-C15 |
| RG14 | Freeze displayed-code/fixture correspondence including imports, initialization, key handling, commands, environment/dependency/source hashes and meaningful negative checks. | [091](../../../../tasks/091/task.yaml) | Fixture mapping protocol; executions owned by C01-C15 |
| RG15 | Project optional remediation metadata into existing JSON actions without changing public Rust struct construction, existing fields or language-independent machine semantics. | [100](../../../../tasks/100/task.yaml) | Legacy construction/reader and optional metadata tests |
| RG16 | Retain SARIF messages/title properties and add complete occurrence guidance and common help; never emit reference examples as fixes or artifactChanges. | [100](../../../../tasks/100/task.yaml) | SARIF schema/consumer and no-fixes assertions |
| RG17 | Show the real redacted source/configuration separately from labeled reference examples and make guidance reachable directly from its occurrence. | [101](../../../../tasks/101/task.yaml) | Rendered occurrence/source/reference cases |
| RG18 | Provide responsive before/after comparison and after-only copy with localized success/failure, manual-copy fallback and accessible keyboard/focus/status behavior. | [101](../../../../tasks/101/task.yaml) | Interaction tests and actual clipboard/browser observations |
| RG19 | Keep Markdown guidance semantically aligned with HTML, escaped and navigable by occurrence/common guidance anchors. | [101](../../../../tasks/101/task.yaml) | Markdown contracts, hostile fences and links |
| RG20 | Preserve occurrence-specific conditions when grouping; use admitted EN/JA messages and custom-text fallback without translating source or code. | [101](../../../../tasks/101/task.yaml) | Payload/supplement/locale and mixed-occurrence controls |
| RG21 | Preserve source exclusions, read/symlink boundaries and redaction across source, metadata, translation, machine exports and clipboard; never execute scanned projects or arbitrary KB text. | [102](../../../../tasks/102/task.yaml) | Integrated canary, injection and execution-boundary evidence |
| RG22 | Preserve Finding/asset IDs, detection, classification, risk/severity/confidence, ordering, CLI behavior, public Rust APIs and existing JSON/SARIF/CBOM/inventory contracts except approved guidance additions. | [102](../../../../tasks/102/task.yaml) | Source-bound before/after comparisons and API contracts |
| RG23 | Preserve finite resource/KB limits, compare stage time/memory/package/report sizes under frozen conditions and explain growth; do not reactivate held performance research. | [102](../../../../tasks/102/task.yaml) | Frozen small/repeated-occurrence comparison protocol |
| RG24 | Verify actual EN/JA HTML in a real browser at narrow/desktop widths, light/dark modes, keyboard, copying, links, language switching and offline-loaded behavior via a dedicated loopback server. | [101](../../../../tasks/101/task.yaml) | Browser/version/viewport captures and observations |
| RG25 | Run applicable final-source workspace, formatting, Clippy, builds, optional protocol features, CLI/report and supported-configuration regressions using the fixed toolchain. | [102](../../../../tasks/102/task.yaml) | Commands, features, source/binary bindings and exits |
| RG26 | Prove recipe/copy/condition updates with one hashed executable and changed KB only, using identical scan inputs/rules and complete provenance. | [102](../../../../tasks/102/task.yaml) | Same-binary A/B receipts and unchanged identities |
| RG27 | Document and support repeatable source acquisition, independent admission, fixture validation, manifest/diff/publishable checks, versioning and retirement without automatic updates. | [092](../../../../tasks/092/task.yaml) | Maintenance procedure and rejection/update controls |
| RG28 | Reconcile every original requirement and required family on final integrated source with independent correctness/test-adequacy assessment; missing, failed or unavailable evidence remains unfinished. | [102](../../../../tasks/102/task.yaml) | Final all-row acceptance and applicable independent assessment |
| RG29 | Keep automatic edits/patches, runtime LLM generation, IDE fixes, agility scoring, dependency graphs and KB redesign out of scope; no publication follows from technical acceptance. | [102](../../../../tasks/102/task.yaml) | Scope/behavior review and no-write/no-network controls |
| RG30 | Keep English/Japanese requirements, design, roadmap, task ownership and affected product guides synchronized; distinguish documentation registration, implementation and verified outcomes. | [102](../../../../tasks/102/task.yaml) | Paired-document and task/requirement consistency checks |

## Fifteen mandatory concrete-example families

All fifteen are release requirements. Research coverage alone does not complete a family; strategy text cannot replace a missing mandatory example. References below are existing Capability or official-document starting points. Exact edition/API/environment freezing and execution belong to task 091 onward; no row is claimed execution-verified here.

| ID | Family | Mandatory outcome | Primary owner | Primary-source starting point |
| --- | --- | --- | --- | --- |
| C01 | Java JCA | RSA signing to ML-DSA signing and verification; new keys and verifier provisioning. | [095](../../../../tasks/095/task.yaml) | [Source](../../../../knowledge/curated/capabilities/openjdk.yml) |
| C02 | Java Bouncy Castle | Explicit BC-provider signing and verification with exact release/provider/API names. | [095](../../../../tasks/095/task.yaml) | [Source](../../../../knowledge/curated/capabilities/bouncycastle-java.yml) |
| C03 | Node crypto | Non-JWT ML-DSA signing/verification, executed in JavaScript and TypeScript. | [095](../../../../tasks/095/task.yaml) | [Source](../../../../knowledge/curated/capabilities/node-crypto.yml) |
| C04 | Node WebCrypto | WebCrypto signing/verification in JavaScript and TypeScript, separate from Node crypto. | [095](../../../../tasks/095/task.yaml) | [Source](../../../../knowledge/curated/capabilities/node-webcrypto.yml) |
| C05 | Go crypto/tls | Replace a recognized classical-only group override with a supported hybrid configuration; test dedicated peer negotiation and compatibility. | [096](../../../../tasks/096/task.yaml) | [Source](../../../../knowledge/curated/capabilities/go.yml) |
| C06 | Rust rustls | Hybrid TLS configuration with exact provider/features and dedicated peer negotiation; availability and default preference are distinct. | [096](../../../../tasks/096/task.yaml) | [Source](../../../../knowledge/curated/capabilities/rustls.yml) |
| C07 | Python cryptography | ML-DSA signing/verification and tamper rejection with the documented backend and failure on unsupported backend. | [097](../../../../tasks/097/task.yaml) | [Source](../../../../knowledge/curated/capabilities/pyca.yml) |
| C08 | C# .NET | ML-DSA signing/verification, platform support check and tamper rejection; unsupported environments do not count as positive success. | [097](../../../../tasks/097/task.yaml) | [Source](../../../../knowledge/curated/capabilities/dotnet.yml) |
| C09 | C/C++ OpenSSL | TLS group configuration compiled and run as both C and C++; check return values, provider/build premises and dedicated negotiation. | [098](../../../../tasks/098/task.yaml) | [Source](../../../../knowledge/curated/capabilities/openssl.yml) |
| C10 | Ruby OpenSSL | TLS group configuration using verified wrapper/backend methods and dedicated negotiation, including unavailable-method/backend controls. | [098](../../../../tasks/098/task.yaml) | [Source](../../../../knowledge/curated/capabilities/ruby.yml) |
| C11 | nginx | Recognized TLS configuration and OpenSSL-linked hybrid groups, syntax/load checks and effective dedicated TLS negotiation; retain certificate verification. | [099](../../../../tasks/099/task.yaml) | [Source](https://nginx.org/en/docs/http/ngx_http_ssl_module.html#ssl_conf_command) |
| C12 | OpenSSH | Separate client/server key-exchange settings; validate/load both, test dedicated negotiation and negative peers without weakening host-key verification. | [099](../../../../tasks/099/task.yaml) | [Source](https://www.openssh.org/pq.html) |
| C13 | Apache HTTP Server | Recognized mod_ssl server/virtual-host configuration, syntax/load checks and actual TLS1.3 hybrid negotiation/application transfer with certificate/hostname checks and rejection controls. | [099](../../../../tasks/099/task.yaml) | [Source](https://httpd.apache.org/docs/current/mod/mod_ssl.html#sslopensslconfcmd) |
| C14 | HAProxy | Separate frontend/bind and backend/server roles; prove authenticated hybrid negotiation, application transfer and rejection controls on both TLS legs. | [099](../../../../tasks/099/task.yaml) | [Source](https://www.haproxy.com/documentation/haproxy-configuration-manual/new//latest/) |
| C15 | Envoy | Separate downstream/upstream TLS contexts; pin the actual TLS implementation and prove authenticated hybrid negotiation, application transfer and rejection controls on both TLS legs. | [099](../../../../tasks/099/task.yaml) | [Source](https://www.envoyproxy.io/docs/envoy/latest/intro/arch_overview/security/ssl.html) |

## Working-example admission gate

Reject fictitious APIs, pseudocode presented as a real API, unimplemented/undefined helpers and unsupported settings. Existing JWT placeholder snippets are not reusable concrete examples.
Bind the displayed excerpt to a fixed fixture with imports, initialization and key provisioning/transfer. Compilation alone is insufficient: execute signing/verification/tamper rejection, configuration loading, dedicated peer negotiation and relevant negative cases. Retain commands, exits, environment/dependency editions and code hashes. Failed, unexecuted, unavailable or skipped positive operations are not success.
Conditional means an execution-verified recipe whose user-environment prerequisites remain unconfirmed, never an example of unknown operability. Do not execute scanned projects or obtain their dependencies, or run arbitrary code/commands from KB values. Execute only reviewed dedicated fixtures and never export secrets.

## Strategy coverage and non-goals

Provide evidence-appropriate migration/checking strategies for PHP, major frameworks, Kubernetes/Terraform/Helm and the candidates listed in the design. Do not infer JWT, certificate or protocol compatibility from primitive examples.
Automatic edits/patch application, runtime LLM generation, IDE Quick Fix, Cryptographic Agility evaluation, dependency graphs and wholesale KB redesign are excluded. Registration does not restart held work or perform release/publication.

## Completion rule

Completion requires all RG01-RG30 and C01-C15, applicable final-source checks, independent assessment and real-browser evidence. Failed, unknown, unexecuted or unavailable required work remains unfinished. Definitions, artifact lists and previous done states do not establish completion.
