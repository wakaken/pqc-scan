# Develop knowledge inventory

Baseline: `04719d48d811e305d7ff37d8ae861515271bd2ad`.
Inventory owner: task088. No other worktree's v0.6 plan or product changes are
inputs. This is a static investigation, not an accuracy or runtime assessment.

## Current paths and migration destinations

| Consumer | Knowledge to extract | Destination | Logic to retain |
| --- | --- | --- | --- |
| `rules/default/*.yml` | 139 exact definitions, category/risk/severity/confidence, descriptions and migration hints | Detection definitions plus local assessment/presentation references; generated legacy YAML | Rule parsing, regex compilation limits, custom scope and rule ordering |
| `source_facts/bindings.rs` | 20 rule/adapter/language bindings and exact default-definition comparisons | Detection binding records | Implemented adapter capability dispatch and exact-definition authorization |
| `source_facts/{c_family,csharp,php}.rs` and values modules | Exact API/class/type/parameter spellings, operation/role selections, accepted algorithm dialects | Detection records and normalized algorithm references | Scope, shadowing, mutation barriers, role tracking, privacy and budgets |
| Other source_facts language modules and source_api helpers | Module/API/type names, selected literal algorithms and constructor/operation metadata | Detection/identity records | Existing language-specific binding and parsing capability, including current limits |
| `observation.rs`, `observation/source_api.rs` | Exact canonical names, aliases, purpose/parameter descriptors and finite source library labels | Algorithm/detection records with legacy projections | Bounded public-token validation, source-span binding and assurance limits |
| `observation/source_configuration.rs` | Provider/property names and accepted bare TLS group list | Scoped configuration detection records | Exact list syntax, no effective-configuration inference |
| `certificate_detector.rs` | Signature OID display mapping and rule association knowledge | Role-specific identifier records | Container selection, parsed-object handling and source evidence |
| `certificate_detector/attributes.rs` | OID names, named curve descriptors, known public/signature lengths, parameters constraints | Encoding/parameter facts using existing extractor capability IDs | DER validation, RSA modulus extraction, EC-point shape checks, no cryptographic verification |
| `key_detector.rs` | Recognized PEM marker identities | Detection data; privacy guard remains independently conservative | No private body decoding; masking and bounded marker search |
| `assessment.rs` | OID/name tables, purposes, construction, standards, quantum exposure, classical concerns, thresholds and attack-model parameters | Algorithm identities and source-scoped assessment assertions | Pure condition checks, contextual use and component evaluation |
| `migration/technical.rs` | Sources, exact TLS/SSH IDs, hybrid components and parameter consistency metadata | Sources, detection, constructions and assessment assertions | Saved-observation assurance, context and purpose checks |
| `policy.rs`, `migration/decision.rs` | Candidate families, prerequisites by use, validation actions | Migration data and action references | Decision order, known-failure precedence, claims/time binding and aggregate completeness |
| `recommendation.rs`, `recommendation/languages.rs` | Library/runtime version conditions, wrapper identity, middleware guidance, action payloads and sources | Capability/migration/message records | Manifest parsing, unknown declared runtime semantics, action selection execution |
| `report/japanese.rs` | Localized rule/action text containing repeated knowledge | Message catalog referencing the same factual inputs | Sanitization and rendering; no policy in writers |
| TLS/SSH probe/readers | Available reported names and registry mappings | Shared role-specific identities | Actual provider-supported handshakes, transport limits, certificate trust checks and advertised/negotiated distinction |
| `risk.rs` | Existing local presentation policy | Preserve as versioned local policy, distinguish from sourced algorithm safety | Confidence gate, sensitive-category severity adjustment and fixed precedence |

The source manifest and literal search index under task088 evidence make the
candidate population inspectable. A literal search is deliberately inclusive
and may include parser syntax, diagnostic strings and colocated unit tests.
It is not a completed semantic extraction or primary-source verification.

## Confirmed baseline counts

Default rule kinds: regex60, tree_sitter39, dependency19, certificate18, key3.
The 139 IDs are unique across 13 files. The machine inventory retains each
parsed rule, exact file position, source hash and proposed ownership split.

The 20 source handlers are adapter implementations, not proof of20 independently
extensible data-driven families. Current code often looks up fixed rule IDs,
uses fixed `&'static str` hit keys, and recognizes names again in observation
normalization. All three barriers need migration; changing the YAML alone
does not establish the user-requested end-to-end extension capability.

## Source/logic boundaries requiring care

- Java's existing source-fact handler matches bounded method invocation/error
  nodes against a selected rule. It does not currently prove a fully qualified
  `javax.crypto.KEM` symbol binding. A KB record must not increase assurance.
- Library and source configuration markers explicitly do not create active
  algorithm use or runtime support. Keep this distinction through KB lookup.
- DER extraction checks specific public structures and byte lengths. New name
  data cannot implement a new structure parser or attest key validity/trust.
- Unknown or partially interpreted parameters are not exact variants. Do not
  infer standard compliance from an algorithm name or a recognized OID.
- Preserve Kyber/Dilithium drafts and older hybrid identifiers separately from
  final algorithms. Components do not establish combiner implementation safety.
- Existing `Risk`, severity, primitive facts and advisory policy results are
  different products. One blanket safety string must not replace their axes.
- A legacy public `&'static str` return cannot borrow a selected transient KB.
  Keep old wrappers on the static bundled snapshot; explicit-snapshot APIs
  use owned or lifetime-bound return values. Never leak per-run allocations.

## Assessment output version discovery

`schemas/assessment-v1.schema.json` fixes `catalog_version` to
`local-assessment-1`, profile ID to `migration-review-v1`, and profile version
to `1.0.0`. `SavedEvidence::from_bytes_with_catalog` in
`crates/pqc_scan_core/src/migration/mod.rs` also rejects a different catalog
ID/version pair. The migration result schema pins its version vocabulary.

The accepted roadmap requires both honest versioning of changed assessment
meaning and backward compatibility. A provenance sidecar alone does not
resolve these fixed contracts. The detailed decision is retained in the
KB design before changing published schemas or loader acceptance.

## Primary-source discrepancy found during implementation

The baseline `certificate_detector/attributes.rs::pqc_signature_size` applies
one modulo-six length table to NIST `sigAlgs` numbers 20 through 43. The pinned
CSOR source separates pure SLH-DSA (20–31), HashML-DSA (32–34), and prehash
SLH-DSA namespaces. The baseline interval is not an authoritative family map.
Do not transfer it as a verified fact or infer prehash support from it. V2
encoding facts use exact admitted identities, with separate pure/prehash
records. The draft seed currently includes only the checked pure identities
and lengths. Extending prehash interpretation requires its own source checks.
The relevant primary-source receipt and candidate cross-checks are retained
under `tasks/088/evidence/primary-sources/`.


## Node target propagation and candidate integration checks

The selected-KB Node adapter now carries the resolved algorithm through existing
local key bindings and downstream signer/receiver calls. API-scoped prefix and
exact-literal factory descriptors are additive; conflicting concrete targets stay
unknown. Selector and receiver-key positions are finite indices 0 through 5;
spread arguments at or before a selected position prevent inference. Legacy wire
markers are retained separately from algorithm identity. Reassignment, scope and
privacy guards remain parser responsibilities.

The pinned Node 25.9.0 documentation states that RSA-SHA256 supplied to
createSign/createVerify selects a digest. It does not establish an RSA key.
Candidate data now records the SHA-256 reference separately and removes the
unconditional RSA-key inference and the factory-only RSA regex branch. The local
EC signing experiment corroborates the distinction for the recorded runtime;
it is not an assertion about every Node version or deployed configuration.

Development evidence: node-key-target-data-only07.log passed three CLI cases and
one filtered KB case, including new constructor/receiver argument positions,
exact/prefix ambiguity, scope, reassignment and private-argument canaries.
standards-display-combined01.log passed 23 CLI integration and 28 report cases.
These do not replace final-source workspace/feature/browser/corpus verification.

A complete synthetic candidate fixture (all 2,746 records enabled, all 112 source
authorities changed to synthetic_fixture) passes structural integration validation
and fails the publication gate. This test grants no production admission. The
first fixture used an unsupported prerelease data edition; the corrected fixture
uses 0.0.0. The real authored records remain draft. On the same executable,
examples scans retained all 322 finding positions and 353 observations. The
selected inventory adds PS256 and PS512 algorithm assets; a full semantic
comparison and justification remain required. This is example integration, not
source-backed OSS accuracy measurement.

The v1 migration-context format restricts operator configurations to four family
names and checks a fixed use-case association. This is a concrete input contract,
separate from the approved v2 assessment output. Preserve its reader/writer
contract; derive offered choices from admitted KB data within that contract.
Do not silently introduce a v2 context or offer an unrepresentable configuration.
Frontend parameter/candidate tables and the eventual default migration remain open.

## Candidate data and integration follow-up

The captured migration form now obtains representable v1 choices and parameters
from its immutable selected KB. Empty/unknown selected catalogs do not restore
legacy options. The v1 configuration vocabulary remains unchanged. Saved and
flat support claims cannot authorize a newly added alternative: exact selected
parameters require verified family ancestry, and unscoped new proposals retain
unknown prerequisites.

The current authoring package has3,161 independently admitted records in93 declared files (no remaining draft candidates):
175 identities,1,533 detection bindings,374 assessments,254 capabilities,
60 migration rows,132 advice recipes,380 messages and249 sources. The main agent
has cross-checked C/C++ headers, C# and PHP bindings, normalization and shared
library edition facts against pinned primary material. Raw documents, exact Git
blob/SHA-256 receipts, scope limits and per-record cross-checks are under
task088/evidence. These transcriptions are not independent admission; All3,161 precisely scoped records are independently admitted; final regression and release acceptance remain open.
All254 capability records and60 primitive migration rows are admitted. Remaining
rule-message and advice coverage still requires independent admission. Three
Compat reference-only keygen corrections await the explicit scoped approval
record; all other retained API descriptors and sources are admitted.

Bounded capability references now supply edition text in EN/JA. Advisory version
comparisons use the same minimum through a recommendation-only condition. Actual
provider/build/OS/parameter/operation support is a separate query and remains
unknown when premises are missing. OpenJDK, Go, Node, pyca, OpenSSL, rustls, Ruby,
PHP Sodium, BC Java and .NET histories are scoped rather than generalized across
all releases, providers and platforms.

Whole-candidate integration exposed and fixed a concrete regex handoff defect:
the Node signature rule now preserves its AST-selected typed references and
privacy annotations. The old factory-only RSA inference is removed, while the
signature API remains and its exact digest is recognized. examples07 has322 vs320
finding positions, only those two source-backed removals, unchanged common
finding IDs, and no operational assurance increase. This is synthetic/example
evidence, not the required source-backed OSS precision/recall evaluation.

See RESULTS for exact command evidence and failed-attempt dispositions. Default
wrappers and independent legacy knowledge tables, formal data admission, complete
baseline/policy/copy dispositions and final release verification remain open.

The default consumer migration is now in progress. Primitive identification,
assessment and advice wrappers use bundled knowledge rather than independent
algorithm tables or recommendation prose. Loaded custom/default rules capture
the bundled snapshot unless explicitly replaced. Default saved-input readers
retain bounded redacted-in-Debug input bytes for reevaluation at the caller's
explicit date using the same captured snapshot; explicit-snapshot readers remain
date-bound. New evaluation output is v2; explicit retired v1 output selectors
fail instead of falsely relabeling KB facts. Historical v1 input schemas remain.

Source adapter fallback tables and public-DER OID/length tables are being removed
after their selected-KB paths passed controlled integration checks. Detection
routing for C references is now an explicit local-policy crosswalk; certificate
composite input spelling is an explicit compatibility descriptor. These are
local routing conventions, not scientific or capability facts. Final default
consumer behavior and initial data are not yet independently admitted or verified.
