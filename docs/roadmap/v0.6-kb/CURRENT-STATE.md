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
