# Source-preserving migration policy and task095 gaps

## 2026-12-08 task102 integrated acceptance

Task102 completes technical verification of all RG01-RG30 and fifteen families/twenty-one language-role subcases on the unchanged final101product source. Actual same-binary KB-only updates, integrated safety/compatibility and the frozen091resource comparisons passed independent correctness/test-adequacy assessment. Earlier final-source workspace/optional-feature and real EN/JA browser evidence remains applicable only within the verified source/input/binary boundaries; new hostile-display browser observations supplement it. [Results](../../../../tasks/102/RESULTS.md) and [independent assessment](../../../../tasks/102/REVIEW.md) retain measurements, individually explained differences and final correspondence. [Task102](../../../../tasks/102/task.yaml) owns completion status. Earlier dated registration/status notes below remain historical. These results neither publish a release nor establish user-environment support, production deployment or unmeasured general OSS quality; held work remains held.

## 2026-12-07 policy applies to the expanded 099 scope

Apply the source-preserving policy to Apache HTTP Server(C13), HAProxy(C14) and Envoy(C15). Promote them from strategy-only scope to mandatory real-communication-verified 099 examples. Pin the product configuration, TLS role, exact edition/build/backend; explain required upgrades as future-target examples. The current plan has fifteen families; original twelve-family freeze/execution evidence remains historical and unchanged.

## Task095 revision and acceptance

The user explicitly reopened task095 on 2026-12-06. The original completion decision is superseded; its measurements remain historical evidence. Shared selection and C01–C04 implement the policy below, including compiler-target declarations distinct from runtime support. The latest status and final-source validation belong to [task095](../../../../tasks/095/task.yaml) and its [results](../../../../tasks/095/RESULTS.md). Tasks096 onward remain unstarted. The initial gap table below describes the superseded six-example completion snapshot.

## Decision and evidence boundary

The 2026-12-06 clarification adopts this policy: prefer upgrading the implementation family already used by the detected operation, then show the corresponding verified API/configuration change. Present a different library, provider implementation family, API family or JDK distribution as a separate alternative, with its additional migration work. Required changes between bundled providers within the standard JDK stack belong in the primary route and must be explained. A dependency appearing elsewhere in the project does not establish which implementation a call uses.

The initial document was a design amendment and gap assessment. The reopened task095 now implements the shared contract and the Java/Node routes described in the revision status above; final acceptance is recorded in its results. It supplements RG06–RG11 and C01–C12; it preserves their original acceptance, the twelve-family floor and the working-example admission gate. The original design already required occurrence-specific API/purpose matching and scoped versions. It did not explicitly require preserving the implementation family, separating alternatives, or pairing an upgrade plan with an example for the future environment.

The assessed product is task095's snapshot `de19ad186bebf0aeee309b9310715355e1831bb64eecfe627a47b4cfe46019c7`, HEAD `1b97b179c39f4e4409e7799c5dc321e0da249717`, including its recorded dirty source. [Task095 results](../../../../tasks/095/RESULTS.md) and [independent review](../../../../tasks/095/REVIEW.md) establish six fixed signature examples, not comprehensive source-version migration routing. Their executions and historical completion record remain evidence for that scope.

## Initial gap assessment (superseded completion snapshot)

| Concern | Original requirement/design | Initial task095 source | Required policy change |
| --- | --- | --- | --- |
| Working examples | C01–C04, RG13/RG14: real JCA, BC and Node crypto/WebCrypto examples with execution and admission | Six Java/JS/TS examples executed; all use ML-DSA-65 | Retain the evidence and admission gate; do not relabel it as ML-DSA-44 or TLS evidence |
| Java source routing | RG06/RG09: trusted library/API/purpose match; separate Java variants | Fully qualified `java.security.Signature.getInstance("SHA256withRSA")` is supported in the bounded context path. JCA and BC recipes have identical source predicates; the second provider argument is not used for routing. Imported `Signature.getInstance` remains unknown | Resolve recognized imports and provider arguments/objects safely; distinguish explicit BC, standard-provider policy, other providers and unknown selection |
| Node source routing | C03/C04 distinguish APIs; RG06/RG09 bind source operations | The tracked RSA `crypto.Sign.sign` source selects both crypto and WebCrypto targets; JS/TS are distinguished. This is not a source-WebCrypto-specific migration route | Keep Node crypto as the primary route for crypto calls and Node WebCrypto for recognized WebCrypto calls; expose crossing between them as an alternative |
| Versions and upgrades | RG08: scoped exact/constraint/missing/conflicting declarations; RG10: reject known-incompatible targets | Project declarations remain distinct from installed support. The six recipes do not derive an upgrade plan from those declarations; exact target conditions describe the frozen task091 environments | Distinguish current declared constraints, observed deployment, documented support bounds, proposed target and exact executed fixture environment; derive an explicit upgrade/check plan |
| Priority and presentation | RG11: deterministic order; no explicit primary/alternative distinction | JCA/BC and crypto/WebCrypto coexist under numeric order, without a policy meaning for retaining the implementation | Represent and display primary migration and alternatives separately; numeric order alone is insufficient |
| JDK distribution | Task091 pins a reproducible JDK environment | Java target predicates include Eclipse Temurin 24.0.2+12 and the selected provider | Keep Temurin as exact test provenance. Do not require switching an existing JDK distribution merely because that fixture used Temurin; broader support needs its own admitted evidence |
| Java TLS | C01/C02 cover signatures; RG10 separates protocol purposes | No task095 Java JSSE negotiation fixture or adopted hybrid-TLS recipe | Treat JSSE as a separate operation/family extension, with dedicated negotiation and compatibility evidence; signature success cannot admit it |

Source anchors: [Java context extraction](../../../../crates/pqc_scan_detectors/src/tree_sitter_detector/reference_context.rs), [current recipe predicates](../../../../knowledge/curated/migration/reference-java-node.yml), [exact target capabilities](../../../../knowledge/curated/capabilities/reference-java-node.yml), [selection](../../../../crates/pqc_scan_knowledge/src/selection.rs), [scoped declarations](../../../../crates/pqc_scan_core/src/recommendation/project.rs), and [task091 matrix](../../../../tasks/091/API-MATRIX.md). Existing checking strategies are not a complete version-aware upgrade route.

## Java facts and intended routes

Primary English sources checked on 2026-12-06:

- JDK 24 introduced ML-KEM and ML-DSA implementations: [Oracle migration guide](https://docs.oracle.com/en/java/javase/24/migrate/significant-changes-jdk-24.html), linking JEP496/JEP497. An algorithm's introduction is not proof for every provider, distribution, build or protocol.
- JDK 27 added SunJSSE hybrid TLS 1.3, including the exact group name `X25519MLKEM768`: [Oracle Java team explanation](https://inside.java/2026/02/17/tls-post-quantum-hybrid-key-exchange/). The supported default can avoid application-code changes when peers support the group; classical-only overrides can prevent that path. Negotiated hybrid key exchange does not imply ML-DSA certificate authentication.
- The [Oracle JDK 25.0.5 release notes](https://www.oracle.com/java/technologies/javase/25-0-5-relnotes.html) also document that hybrid TLS feature. Therefore, do not encode “Java 27 or later only” across all distributions/update streams or infer the same backport in another distribution. These are feature-history facts, not recommendations to deploy an old test/update release.
- [BC Java 1.79's announcement](https://www.bouncycastle.org/resources/latest-nist-pqc-standards-and-more-bouncy-castle-java-1-79/) documents standardized ML-KEM/ML-DSA/SLH-DSA support. It does not establish that task095's exact API/provider/encoding fixture works unchanged in 1.79. Task095 executed BC 1.85; Java regular, LTS and FIPS streams need separate evidence.
- [Adoptium](https://adoptium.net/temurin) identifies Temurin as an OpenJDK distribution. Distribution choice is distinct from the JCA API and provider choice. Existing Temurin users should stay on that distribution where suitable; switching another distribution to Temurin is an alternative.

Use **JCA** for the cryptographic API and **JSSE** for Java TLS. “Standard JCA” does not prove use of the SUN provider: provider-less `getInstance` can select a registered provider. Keeping the standard JDK implementation does not require keeping the identical provider name for different algorithms. An explicit BC string/object can bind a BC route only when its identity is statically trustworthy. A BC dependency alone cannot bind every Java signature call to BC. BC lightweight API and BC's JCA provider are distinct source interfaces.

| Recognized source and version information | Primary guidance | Separate alternative / restriction |
| --- | --- | --- |
| JCA RSA signature, standard-provider use established, older Java declaration | Keep JCA and the existing distribution; explain the runtime/build-target update needed for the admitted ML-DSA target, new keys and verifier provisioning; show the verified post-upgrade signature example | BC/provider or distribution switch is an alternative. A declaration alone cannot establish deployed support |
| Same source, documented compatible deployment premises established | Keep JCA; show API/key/provisioning changes without an unnecessary feature-introduction upgrade | Do not automatically pin users to Temurin 24.0.2 or downgrade a newer runtime; preserve normal maintenance updates |
| Explicit BC JCA RSA signature, older BC release | Keep BC JCA; identify the BC artifact/release and any independently required JDK update; retain explicit provider setup and show the admitted post-upgrade BC example | Standard-provider JCA is an alternative. Do not require JDK 24 solely because the BC test fixture used it |
| BC lightweight API | Keep that API family when a verified recipe exists; otherwise provide a code-free assessment strategy | A JCA-provider rewrite is an explicitly labeled alternative, not the same call style |
| Provider-less JCA, dynamic provider or ambiguous binding | Explain provider resolution and the standard-JCA migration policy; leave provider support unconfirmed | Do not claim the current provider is SUN or BC, or assert a provider-preserving concrete route without evidence |
| JSSE TLS 1.3, default groups or a recognized classical-only override | Keep JSSE; check the distribution/update-specific hybrid support and peer support. Preserve suitable defaults, or fix an override that blocks the admitted group; verify actual negotiation | Do not substitute ML-DSA signature code or force a library switch. A runnable Java TLS recipe requires new owned fixtures and admission |
| RSA encryption, JWT/JOSE or certificate operations | Use operation/protocol-specific strategy and separately admitted recipes | No automatic signature-to-KEM replacement, invented JOSE identifier or claim of PQC certificate support |

ML-DSA-44/65/87 are separate parameter-set choices. Do not choose a set from the source RSA algorithm or Java version alone. Explain the selected security/interoperability policy; a displayed 44 example requires its own exact fixture and admission. Existing 65 evidence remains 65 evidence.

## Shared selection and display contract

1. Bind the operation, API/library, provider/backend and protocol role to the exact trusted occurrence where possible. Resolve imports/aliases within existing bounds and preserve ambiguity, shadowing and conflict. A library present in a manifest is insufficient by itself.
2. Associate only the nearest applicable bounded project declarations. Keep exact values, constraints, missing, unresolved and conflicting information distinct; never borrow a sibling version or treat a declared language/build version as an installed backend.
3. Consider candidates in the same implementation/API family first. Distinguish retaining a provider/backend from changing one even within the same API. Explain a required bundled-provider change within the standard JDK primary route; switching to an external implementation family is an alternative. If the primary route is unavailable, explain the blocker and separately identify supported alternatives. Do not silently promote an alternative to a source-preserving route.
4. Evaluate documented feature/API support, each operation, platform/provider/build requirements and exact execution coverage separately. An introduction version, an exact tested edition and a recommended maintained target are different claims. Do not widen exact fixture coverage to all later releases or backports without admission.
5. Show the detected declaration/unknown state, required upgrade or configuration work, proposed target, the point at which the reference example becomes usable, and remaining verification. If version/provider is unknown, say what must be checked; do not invent a current version or a numerical upgrade delta.
6. Keep primary migration and alternatives visibly separate in EN/JA HTML/Markdown and, when implemented, their optional machine guidance. Applicability (`matched`, `conditional`, `strategy`) and candidate role (primary/alternative) are independent. “Alternative” does not mean supported or executed.

### Old environments and examples after an upgrade

The current v1 rule remains valid: a known-false current-environment prerequisite excludes that recipe; it cannot become `conditional` merely by ignoring the old version. Legacy recipes continue to receive code-free strategy in that case.

The desired behavior adds an explicit transition: **current environment → required upgrade/configuration → proposed future target → verified example for that target**. An old current version must not suppress all useful future-target guidance, and a future-target example must never appear as currently applicable. Keep present incompatibility, completed/not-completed upgrade steps and unconfirmed future deployment premises separate. Conflicting source declarations must not be “resolved” by picking a desired target.

Before implementing this transition, define bounded KB semantics and the private supplement/report projection for the transition and candidate role, including rejection behavior and compatibility with old KB/binaries. Reuse existing records and condition evaluation; do not introduce a second engine or weaken v1 admission. New semantics that an old engine cannot interpret must require an appropriate engine capability. Do not silently add unvalidated reserved keys or change the meaning of `conditional`.

Admit the post-upgrade example only after its full owned fixture runs successfully and receives independent factual, correctness and test-adequacy assessment. Required negative cases include unsupported original versions, failed/absent upgrades, wrong provider/backend, and a future target whose premises are false or unknown. A reference link to another implementation is not an executable replacement example.

### Implemented task095 contract

Reopened task095 implements this transition with the required engine capability `remediation-transition.v1`. A closed, validated set of KB message fields describes primary/alternative role, after-upgrade stage, scoped version source, admitted recipe minimum and tested edition. The recipe digest binds this metadata and execution evidence; old binaries reject the new capability, while old KB recipes keep v1 semantics.

Current declarations remain unchanged. Only independently supplied `target.*` premises evaluate the proposed future environment. Known false or conflicting future premises suppress code, and the unconfirmed upgrade/configuration stage keeps a working future example conditional. Java compilation targets are separate from runtime support. Trusted standard-provider/BC and Node crypto/Node-owned WebCrypto source routes stay distinct; alternatives are code-free. [Task095 results](../../../../tasks/095/RESULTS.md) record final-source tests, actual execution, display checks and independent acceptance. This contract does not execute later language-family tasks.

## Applying the policy to other languages and configurations

The following are selection policies, not new claims of available or executed APIs. Task091's exact environments remain frozen. C05–C12 are still pending; this amendment does not execute or complete tasks096–099.

| Detected implementation | Primary path and relevant upgrade axes | Separate alternatives / boundaries | Existing family owner |
| --- | --- | --- | --- |
| Node `node:crypto` | Keep crypto; check Node/OpenSSL build support and JS/TS-specific declarations, then use the admitted crypto API | WebCrypto or another library; JWT libraries require their own protocol support | C03 / 095 |
| Node WebCrypto | Keep Node WebCrypto; check runtime/API support, experimental status and TS types separately | Node crypto; Node support never proves browser support | C04 / 095 |
| Go `crypto/tls` | Keep standard TLS; update Go when required and remove/change a recognized classical-only group override; verify peers | Third-party TLS/crypto stacks; primitive ML-KEM availability is not TLS negotiation proof | C05 / 096 |
| Rust rustls | Keep rustls; identify crate version, actual selected crypto provider and Cargo features, then update within that route | Changing provider (for example, ring to aws-lc-rs), TLS stack or FIPS mode must be explicit | C06 / 096 |
| Python cryptography | Keep cryptography; distinguish package version, wheel/source build and actual OpenSSL backend | Another PQC package; a separately installed OpenSSL executable does not identify the wheel's backend | C07 / 097 |
| C# standard .NET / BC C# | Keep the detected family; .NET needs runtime/OS/backend conditions, BC needs its own artifact/API release | Moving between .NET and BC is an alternative; BC Java versions cannot establish BC C# support | C08 / 097; BC C# strategy |
| C/C++ OpenSSL | Keep OpenSSL APIs; distinguish headers, linked runtime, provider and build, then upgrade/configure those components | BoringSSL/liboqs/another provider; compiler success alone is insufficient | C09 / 098 |
| Ruby OpenSSL | Keep Ruby's OpenSSL interface; check the gem API and linked OpenSSL separately | Another library or native interface; backend support alone does not prove the Ruby method exists | C10 / 098 |
| nginx | Keep nginx directives; identify nginx build and linked TLS backend, preserve authentication and verify effective negotiation | A different proxy/TLS stack; an installed OpenSSL command is insufficient evidence | C11 / 099 |
| OpenSSH | Keep OpenSSH; distinguish client/server release, KEX settings, peer support and host-key authentication | Another SSH library/stack; hybrid KEX does not imply a PQC host key | C12 / 099 |
| Apache HTTP Server / HAProxy / Envoy | Keep each product and its exact TLS role; freeze actual linked TLS implementation/build and verify authenticated communication for every required role | Changing to another proxy/TLS implementation is a separate alternative; defaults, OS OpenSSL or another role cannot establish support | C13, C14, C15 / 099 |
| PHP, JOSE, frameworks and deployment configuration | Keep the recognized package/protocol/configuration role; provide scoped upgrade/check strategies until an admitted recipe exists | Generic primitive code, a language upgrade alone, or a container/Helm label cannot establish framework/backend/protocol support | RG12 / 094; integrated coverage / 102 |

## Implementation order and acceptance

First reconcile the shared source/provider/version and upgrade-transition contracts in the existing RG06–RG11 work areas. Then correct Java/Node routing and candidate roles, retaining the six valid fixtures and adding missing source-specific routes/upgrade cases. Apply the same contract to the other mandatory families before their examples are accepted as policy-complete. Machine projection and presentation belong to the existing RG15–RG20 areas, with final reconciliation under RG28/RG30. These are responsibility links, not new task creation, changed task dependencies/statuses or authorization to execute later tasks.

Acceptance must cover: same-operation different provider/API pairs; below/at/above admitted bounds; current old versus proposed future target; missing/constraint/conflicting versions; imported/aliased/shadowed/dynamic calls; unrelated dependency and sibling-project controls; primary versus alternative presentation and stable identity/deduplication; EN/JA parity; and all existing fixture/admission/privacy/resource/compatibility gates. No candidate may acquire code through ordering alone or execute scanned dependencies.

At the initial assessment, task095's six fixed examples were complete within their recorded scope and the clarified policy was **not implemented**. The earlier conclusion that the next task could proceed covered existing dependencies and fixture readiness; it did not establish this policy's readiness. Resolve the common selection contract before propagating current routing to more families. Java JSSE is an additional operation beyond the original C01–C12 matrix and needs explicit scoped implementation, sources and negotiation tests; it must not be counted as an already completed C01 signature example.

## Historical validation boundary of the initial amendment

The initial amendment added planning prose and links only. Check local references, paired EN/JA tables/requirements, primary-source claims and consistency with the cited source. Product source/KB, fixed executable examples, task definitions and historical receipts are preserved. No Rust build, fixture execution or policy implementation success is claimed by this amendment.
