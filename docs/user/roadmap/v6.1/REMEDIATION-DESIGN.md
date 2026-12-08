# v0.6.1 remediation guidance design

## 2026-12-08 task102 integrated acceptance

Task102 completes technical verification of all RG01-RG30 and fifteen families/twenty-one language-role subcases on the unchanged final101product source. Actual same-binary KB-only updates, integrated safety/compatibility and the frozen091resource comparisons passed independent correctness/test-adequacy assessment. Earlier final-source workspace/optional-feature and real EN/JA browser evidence remains applicable only within the verified source/input/binary boundaries; new hostile-display browser observations supplement it. [Results](../../../../tasks/102/RESULTS.md) and [independent assessment](../../../../tasks/102/REVIEW.md) retain measurements, individually explained differences and final correspondence. [Task102](../../../../tasks/102/task.yaml) owns completion status. Earlier dated registration/status notes below remain historical. These results neither publish a release nor establish user-environment support, production deployment or unmeasured general OSS quality; held work remains held.

## 2026-12-08 task101 bilingual human guidance

Task101 implements RG17/RG18/RG19/RG20/RG24 in the existing HTML/Markdown renderer. Redacted detected source is separate from reference before/after examples. Occurrence guidance retains exact action, private supplement and selected EN/JA message identity; shared guidance is used only for complete matches. Conditions, cautions and validation remain reachable at each occurrence. HTML provides responsive comparison, after-only copying and localized accessible manual copying when clipboard permission is denied. Source and code are not translated. [Results](../../../../tasks/101/RESULTS.md) and [independent review](../../../../tasks/101/REVIEW.md) record final-source checks, actual browser/clipboard observations and evidence applicability; [task101](../../../../tasks/101/task.yaml) owns current status. Task102 remains unstarted. Original requirements and historical planning notes below are preserved.

[日本語](REMEDIATION-DESIGN.ja.md) · [Current state](CURRENT-STATE.md) · [Requirements](REQUIREMENTS.md) · [Roadmap](ROADMAP.md) · [Tasks](TASKS.md)

## 2026-12-08 public naming follow-up

Current optional guidance uses [remediation v2](../../../../schemas/remediation-v2.schema.json): readable conditions, capability descriptions and document citations replace private graph keys. A new [knowledge receipt v2](../../../../schemas/knowledge-v2.schema.json) binds consulted record hashes to numbered public citations. Historical v1 schemas remain available. Private selection identity still prevents common-help conflation. Owned public examples have fresh execution and independent admission; saved-assessment human labels use document editions/source numbers. Existing public Finding/asset and canonical saved-assessment correlation IDs remain intact. See task100 results for final verification status.

## 2026-12-07 task100 machine guidance

Task100 implements the JSON/SARIF portion of the public-types/report-projection design below. The optional object is specified by [remediation v1](../../../../schemas/remediation-v1.schema.json). Existing private action binding is extended with selected message identity for exact locale provenance. JSON and SARIF share sanitized canonical English metadata; SARIF common help uses full-payload intersection and retains every complete occurrence action. Legacy-only writers, public construction, inventories and CBOM remain unchanged. See [results](../../../../tasks/100/RESULTS.md) and [independent review](../../../../tasks/100/REVIEW.md) for verification/status; this does not implement101/102.

## 2026-12-07 authenticated middleware communication extension

Follow the [099 plan](../../../../tasks/099/PLAN.md) for mandatory Apache server, HAProxy frontend/backend and Envoy downstream/upstream examples. Preserve C11/C12 and completed 091 freeze evidence. 099 freezes exact editions/APIs/TLS implementation/build premises for the five added role subcases, independently reviews facts, then implements and executes communication/rejection tests. All fifteen families/twenty-one subcases need applicable evidence. One proxy TLS leg cannot prove the other; key agreement remains distinct from certificate authentication.

## 2026-12-06 policy amendment

[Source-preserving migration policy](MIGRATION-POLICY.md) adds the primary/alternative distinction and an explicit current-environment → upgrade → future-target transition. It records the task095 routing gaps and the cross-language implementation/acceptance policy. Exact task091 test pins remain provenance, not automatic user migration targets. The existing v1 rejection and applicability semantics remain unchanged for legacy recipes. Reopened task095 adds a capability-gated after-upgrade contract with independent target premises; [its results](../../../../tasks/095/RESULTS.md) record compatibility and independent acceptance.

## Adopted architecture

This is the approved design to implement, not an implemented capability. Reuse the current Recommendation Engine, RecommendedAction, CodeExample, SourceSnippet and immutable KnowledgeSnapshot.
Keep knowledge in KB records and parsing, bounded traversal, condition evaluation, identity, redaction and rendering in the existing crates. Add neither a new engine/crate nor a database, runtime LLM, network knowledge lookup or executable KB records.

The intended flow is: trusted occurrence facts and scoped declarations → existing recommendation query → target capability checks → existing action plus guidance supplement → sanitization and localized presentation → existing report writers.
Risk evaluation and asset classification do not consume the new guidance supplement.

## KB representation and compatibility

| Existing record | Responsibility |
| --- | --- |
| Recommendation | Explicit source-match conditions, stable order, terminal policy and action_ref |
| Message | EN/JA copy, one before/after example, prerequisites, cautions and validation instructions |
| Capability | Documented availability of the target algorithm/operation under version/provider/backend/OS/build conditions |
| Migration | Purpose-specific candidate strategies, staged steps and constraints; do not create a second candidate catalog |
| Source | Exact primary document edition, URI, locator, retrieval date, content hash, publication status and usage terms |

Use the existing Message.fields string map. These reserved keys define the new semantics:

| Key | Value/meaning |
| --- | --- |
| `remediation.kind` | `code`, `configuration` or `strategy` |
| `remediation.prerequisites` | Localized prerequisite paragraph; required for concrete examples |
| `remediation.cautions` | Localized migration cautions, including key and interoperability consequences |
| `remediation.validation` | Localized post-change verification instructions; required for concrete examples |
| `remediation.capability.<operation>` | One Capability record ID for each required target operation; at most eight references |
| `example.language`, `example.before`, `example.after` | Existing triplet; one complete pair of reference examples per Message |

Paragraph fields are strings, not JSON-encoded arrays or an embedded expression language. Existing steps/references remain available. Independently applicable API/version variants get separate Message/Recommendation records and stable recipe identities; new variants must not collide under external action-ID deduplication.
Concrete examples need admitted capability references for every API operation whose availability they depend on. Key-generation availability alone cannot admit signing, verification, protocol identifiers or certificate support. Strategy messages carry no concrete before/after example.

Keep the record shape and KB schema version 1. Require the new engine capability `remediation-guidance.v1` whenever reserved remediation semantics or their source-context descriptors are used. Do not add a field to the public Body variants just to store data already expressible in Message.fields.
The new binary reads existing KB packages; old binaries reject a new package requiring an unsupported capability. The existing strict schema-compatibility comparison must continue accepting the old schema: only descriptive schema annotations are planned, not a structural replacement.
Use KB data version `0.6.1` for the initial new edition. Do not change assessment catalog/model versions merely to revise guidance. A genuinely incompatible schema/model change needs a concrete reviewed amendment before implementation.

Extend semantic validation for reserved keys, allowed kinds, nonempty required fields, complete example triplets, operation/algorithm/purpose consistency, verified/date-valid references, EN/JA parity and the existing limits. Retain the 32 Message fields, 4,096-byte text values, finite conditions, 4 MiB per file and 32 MiB package bounds.
Validate unknown reserved-key spellings rather than silently dropping them. No substitutions are allowed in identity/reference keys. Extend the existing bounded capability substitutions to prerequisite/caution/validation text only; do not introduce expression evaluation or substitute scanned values into examples.

Register direct capability dependencies in message validation, kb diff and provenance tracing. Reuse record verification, reviewed_by/reviewed_at, evidence, validity dates and supersession. Structural validation or a verified flag alone is not technical execution proof.

## Occurrence and project context

Recommendation source facts come from trusted detector/source-fact outputs and KB-admitted matcher bindings, not arbitrary evidence text, report labels, confidence alone or caller-forged metadata. Reuse existing occurrence associations; ambiguous joins must preserve unknowns.
Keep the added finite context internal rather than changing identity input, observation assurance or the legacy serialized inventory. Additional facts distinguish:

- Canonical algorithm identity/family and operation or use case: signing, verification, key agreement, encryption, TLS/SSH configuration or unknown.
- Source kind: recognized API call reference, configuration directive, comment, display text, name literal, dependency reference or unknown.
- Language, canonical library/API, configuration format/directive and trusted source provenance.
- Project-scoped runtime/library declarations, exact numeric version versus constraint/unresolved, missing or conflict.

An AST call reference is still static evidence; it does not prove runtime execution. Existing parsers determine syntax/binding, while admitted KB mappings supply API names, library identities, operations and configuration meanings. Do not hardcode a parallel library/API recommendation catalog in Rust.
For configuration, require recognized syntax/directives and correct role. A filename or extension alone is insufficient; comments, includes, templated values and ambiguous server/client blocks cannot become effective settings. New bounded extraction belongs in the existing detector/source-fact path, not a new general configuration engine.

Associate a finding with the nearest enclosing applicable project declaration among the selected bounded files. Do not borrow a sibling project's version. Conflicting same-scope declarations stay conflict; unresolved inheritance, interpolation, workspace indirection or unsupported version syntax stays unresolved. Do not resolve dependencies, execute package managers or traverse outside the selected root/symlink/read boundaries.
Do not treat Node engines, Rust rust-version or a build target as the installed runtime; do not use a runtime declaration as an unrelated library/backend version. Reuse parsed data and bounded caches where compatible. No claim is inferred from missing, excluded, unreadable or truncated manifests.

## Selection and uncertainty

First evaluate Recommendation match_field/when against source identity and scope. A concrete example requires those source/API/purpose facts to be known and consistent. Use existing anchors with finite additional when premises rather than introducing a ranking model.
Then evaluate the explicitly referenced target Capabilities with their full conditions, using the existing condition evaluator and direct record IDs. Avoid a new whole-KB scan for every finding. Missing or conflicting capability knowledge cannot become support.

| State | Required behavior |
| --- | --- |
| `matched` | A separately execution-verified recipe has matching source facts and all machine-evaluated target premises satisfied. Means static applicability, not successful production deployment |
| `conditional` | The separately execution-verified recipe matches source/API/purpose, but target environment prerequisites remain unconfirmed. Show the missing conditions and verification steps |
| `strategy` | No trustworthy source/API/purpose match, no supported recipe, conflicting premises, or known incompatible target conditions. Show useful migration/checking steps without replacement code |

A known false prerequisite excludes that recipe; unknown does not override false. A version below the supported boundary receives upgrade/assessment strategy, not a supposedly applicable call to an unavailable API. A conditional example must never mean an example that has not been shown to work.
Comments, dependencies, generic algorithm names, low-information regex hits and unknown-purpose RSA do not select a concrete recipe. Do not map signing to KEM, encryption to signature, TLS key agreement to certificate signature, or a primitive API to a JWT/JOSE algorithm identifier. Already-PQC and symmetric observations do not receive unrelated classical migration replacements.

Preserve deterministic order/record-ID sorting, missing-message fallback and existing safety stops. Do not let unknown or conditional advice terminate later guidance. Specific new recommendations must have explicit KB order and disjoint conditions where required, not a changed interpretation of old terminal policy.
Migrate both Java example variants to explicit checks. Retire the active JWT placeholder pairs as concrete examples, preserving historical evidence. For old KB guidance without admission/fixture bindings, do not assert matched or invent capability support; retain honest strategy text and suppress unjustified scanner-selected concrete examples.
Legacy caller-supplied results remain renderable as supplied reference material, with applicability unconfirmed when no trusted supplement exists. Do not rematch custom advice against an unrelated bundled KB.

## Public types and report projection

Preserve public construction/signatures for Finding, RecommendedAction, CodeExample, SourceSnippet and RuntimeProfile. Add only the necessary guidance supplement and applicability enum, plus additive accessors, carried privately by ScanDocument using finding_id and action_id and bound to the selected recipe/action payload.
The supplement contains recipe identity, applicability, prerequisite/caution/validation copy, unresolved condition identifiers and capability references. It is not a second action model or assessment engine. Reuse KnowledgePresentation for snapshot/locale binding; sanitize localized projections too.
Existing functions accepting only ScanResult keep their signatures. Without the supplement they cannot invent an applicability result. The document-aware writers project the supplement as an optional `remediation` property on existing JSON actions. An old reader can ignore it; omission is distinct from matched. Define a focused schema for the optional supplement, leaving native inventory, assessment and CBOM schemas unchanged.

| Format | Intended change |
| --- | --- |
| HTML | Existing cards and filters; real redacted SourceSnippet first, applicability/reason next, labeled reference before/after comparison, conditions/cautions/verification/references |
| Markdown | Same semantics and useful ordering, occurrence/common anchors and safely delimited code blocks |
| JSON | Existing fields plus optional action.remediation from the document-aware projection; language-independent machine data |
| SARIF | Keep existing message/action titles; add full occurrence action/guidance properties and common rule help, without fixes or artifactChanges |
| CBOM/dependency SBOM/inventory | No new guidance fields or identity/classification changes |

For HTML, show before/after side by side where space permits and vertically on narrow screens. Clearly label both as reference examples, separate from actual detected source. Provide a direct occurrence link and one after-example copy button that copies code text only.
Use the existing offline script and styles. Clipboard rejection/unavailability must give localized feedback and select the text for manual copy. Keep keyboard/focus and live status accessible; do not require a network service.
Grouping compares full action, supplement and translation identity. Different missing conditions or prerequisites cannot be merged because action IDs match. Shared guidance remains accessible from every occurrence; never erase individual source or unavailable-snippet states.
Translate explanatory text through admitted EN/JA Messages. Keep code/API names/source unchanged and preserve custom text fallback. Do not move generic technical accounting ahead of findings.
SARIF guidance is advisory reference material, never a patch; consult the [SARIF 2.1.0 specification](https://docs.oasis-open.org/sarif/sarif/v2.1.0/os/sarif-v2.1.0-os.html). No CLI flags, automatic fixes or IDE Quick Fix are introduced.

## Working-example admission and maintenance

Task 091 owns the original twelve-row API/environment freeze; 099 owns the additive C13-C15 freeze before their implementation. Each row records exact official edition/source locator/hash, source/target operations, relevant Capability IDs, version ranges, provider/backend/OS/build conditions, test commands, fixtures and expected positive/negative results. A URL, package name or old admitted snippet is not sufficient.
The matrix covers Java JCA, Java BC, Node crypto, Node WebCrypto, Go TLS, rustls, pyca cryptography, .NET, C/C++ OpenSSL, Ruby OpenSSL, nginx and OpenSSH. JS and TS are required checks for both Node families; C and C++ are required checks for the native OpenSSL family; client/server configuration roles are checked separately for OpenSSH.
Official starting points are already retained in the KB Source records. Task091 must pin the relevant edition for all twelve, including operations missing from the current capabilities. Do not extend a historical bounded capability to a newer edition without admission.

Concrete recipes must have approved fixture-to-displayed-code correspondence, including imports, initialization and key provisioning/transfer. Use valid function parameters or a complete harness, never undefined helper functions or fictitious APIs. Verify signing/verification and tamper rejection, or configuration acceptance and the intended local handshake/negotiation with appropriate negative controls. Do not disable certificate/host verification to make tests pass.
Only repository-owned, reviewed, fixed test fixtures may be compiled/executed. The harness uses an allowlisted fixed command, not commands from KB values, and must not execute arbitrary external-KB example text. Test keys stay ephemeral and are never printed into logs, screenshots or reports.
Freeze dedicated test dependencies separately from scanned-project inputs. Any explicit test-environment preparation must have pinned versions and provenance; scanning itself remains offline and never obtains scanned dependencies. Unavailable prerequisites or a skipped unsupported-operation check are not a successful positive test.

PHP and other frameworks/configurations get useful strategy/checking coverage, not generic primitive code pretending to satisfy their protocols. Review Spring Security/Nimbus/JJWT, jose/jsonwebtoken, Paramiko, CIRCL, russh/RustCrypto, BoringSSL/liboqs, BC C#/identity frameworks, phpseclib/firebase/php-jwt/lcobucci/sodium and ruby-jwt/net-ssh. Cover existing Kubernetes/Terraform/Helm signals with format-appropriate strategy. Unsupported or ambiguous contexts stay explicit.

For subsequent updates: acquire an exact primary edition and errata, create draft knowledge and a fixed fixture, validate facts and operation scope independently, execute positive/negative tests, admit verified EN/JA records, refresh the manifest, run structural/publishable checks and semantic diff, then run affected selection/report/same-binary regressions. Preserve superseded records and original measurements. Within supported expressions, subsequent recipe updates require KB/test changes, not Rust changes.

## Security, resource and release boundaries

Keep all existing source exclusion, read limits, symlink controls, privacy context and redaction. Never parameterize a template with scanned secrets or raw argument values. Sanitize source, action supplements, translated text, references and copy contents, then apply format-specific escaping. KB content is untrusted display data, never HTML/JavaScript or executable instructions.
Record stage timing, peak memory, KB and report sizes on frozen small fixtures and repeated-occurrence cases. Reuse indices and immutable snapshots and prevent quadratic whole-KB/per-occurrence work or accidental code duplication; preserve finite limits. Freeze comparison conditions before measurements and explain deltas without inventing post-hoc thresholds or restarting held performance studies.
All applicable final-source tests, independent correctness/test-adequacy assessment, real EN/JA browser observations and the fifteen executed families remain required. Missing evidence stays unfinished. No packaging publication, release, push or merge is selected by these task definitions.
