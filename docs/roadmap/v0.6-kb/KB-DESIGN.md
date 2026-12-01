# Cryptographic Knowledge Base contract proposal

Status: adopted architecture and v2 assessment amendment, 2026-12-02.
Scope and original acceptance: [ROADMAP](ROADMAP.md), task088.
Baseline: `04719d48d811e305d7ff37d8ae861515271bd2ad`.

The user approved the overall architecture, offline data replacement and
source-backed correction policy. The version contract conflict discovered
below was not represented in the original plan. The user explicitly selected
v2 KB assessment outputs with retained v1 input reading on2026-12-02.
This document records the adoption; implementation and verification remain open.

## Package and immutable loading

One package consists of `manifest.json`, verbatim pinned CycloneDX JSON/schema,
curated YAML records and local validation schemas. A generated legacy rule
directory accompanies detection updates. These are data artifacts, not an
executable plugin system. A KB may not request network, filesystem discovery,
module loading, script execution, or additional parser capabilities.

The proposed manifest has exactly these fields:

| Field | Type/constraint |
| --- | --- |
| `schema_version` | Integer, exactly1 |
| `data_version` | Three-component release version; initially0.6.0 |
| `reference_date` | Explicit UTC calendar date used only where the query has no existing evaluation time |
| `required_capabilities` | Unique sorted adapter/condition/extractor capability IDs |
| `files` | Sorted objects containing `path`, `sha256`, `role` |
| `upstream` | Publisher, repository, exact commit, original URLs and raw/schema file references |
| `generated_rules` | Digest of the associated generated default rule set |

Roles distinguish upstream data/schema, curated category, messages and local
schemas. Paths are normalized package-relative regular files, without `..`,
absolute paths or links. Use the repository's existing secure read conventions.
Read through bounded regular-file descriptors. Reject duplicate paths, hashes,
unknown roles, unsupported capabilities and missing required files. Validate
all bytes and references before exposing any queryable snapshot. No lazy
reopening of authored files during scan or evaluation.

Apply explicit loader budgets: 4MiB per data/schema file, 32MiB per runtime
package, 100,000 records, 256 nested YAML/JSON levels, 64KiB per scalar and
1MiB compiled-regex size. Source PDFs and acquisition evidence are outside
the runtime package. Bound conditional/composite traversal separately, reject
cycles, and retain existing stricter scanner budgets. Validate adversarial
fixtures at these boundaries before release; changing a limit is explicit.

Disable YAML aliases, tags and duplicate keys rather than accepting their
expansion. Local JSON Schema validation does not resolve remote references.
Typed Rust deserialization denies unknown fields. Shape validation does not
substitute for semantic, citation, conflict and reference checks.

Package identity is SHA-256 over a versioned length-framed sequence of manifest
bytes and listed relative file paths plus actual content hashes, in sorted
order. The manifest does not contain its own digest. Preserve source raw byte
hashes separately; parse/reserialize is not raw-byte preservation.

## Record identity and shared fields

Use namespace-qualified immutable IDs, including `alg:`, `family:`, `curve:`,
`construction:`, `det:`, `claim:`, `cap:`, `migration:`, `src:` and `action:`.
Names and arbitrary source spelling are not IDs. Namespace determines record
kind, and every reference must target the expected kind. IDs are not reused
after withdrawal. Never use a JSON array offset as persistent identity.

Every authored knowledge record contains:

| Field | Meaning |
| --- | --- |
| `id` | Immutable typed identity |
| `verification` | `draft`, `verified`, or `rejected` |
| `reviewed_by`, `reviewed_at` | Required for verified records; independent confirmation tied to the reviewed data revision |
| `evidence` | Source references plus exact clauses/tables/entries and bounded scope notes |
| `valid_from`, `valid_until` | Optional applicability interval, not retrieval/check dates |
| `supersedes` | Optional references; history is retained in Git |

Verification is admission status. A verified obsolete/draft-standard fact is
not upgraded to final/approved. A sunset or negative capability fact remains
useful; it must not disappear merely because it is unfavorable.

Only verified records enter formal queries. Draft/rejected records remain
inspectable in authoring/validation output. They are not usable fallback facts.
Review identities and source hashes provide traceability, not a claim that a
hash authenticates a publisher or that a writable file authenticates a reviewer.

## Algorithms, identifiers and constructions

Algorithm records contain `kind` (`family`, `algorithm`, `curve`,
`construction`), `name`, optional `family_ref`, `upstream_ref`, public parameter
descriptors, and legacy projection fields. Construction records additionally
have role-tagged components. Limit component depth to8 and reject cycles.

An upstream reference contains exact snapshot SHA-256, family name and original
variant pattern; a curve reference contains exact family/name. Retain all raw
patterns but never execute the registry grammar as a detection regex. Do not
generate infinite concrete variants from placeholders. Explicit finite concrete
variants carry primary-source parameter evidence. Unmapped local identities
require a reason and evidence rather than a fabricated CycloneDX ID.

Names/OIDs/JOSE/protocol numbers are detection bindings in distinct namespaces.
Mappings can be role-specific or ambiguous. Keep an ambiguous family such as
RSA/EC without inventing a signing purpose. Pure/prehash, draft/final and
hybrid components retain different identities.

Legacy projection stores the existing normalized namespace/name/parameters and
display spellings where compatibility requires them. It is part of the same
authored identity record, not a second assessment authority. Do not replace
old asset identity input strings globally with the new internal KB IDs.

## Detection records and parser capabilities

Each record contains `channel`, `adapter`, optional `language`, `rule_ref`,
`match`, optional `selector`, `target_ref`, `parameter_bindings`, `evidence`
and the shared review/applicability fields. Channels are lexical source,
source API/type, configuration, dependency, parsed public-object identifier,
and saved protocol identifier. Every adapter has a fixed Rust capability
contract; an unknown adapter is rejected rather than silently downgraded.

Bindings select an existing event shape: exact callable/type/module name,
constant argument/property, receiver role, supported constructor/operation
role, configuration value, parsed public attribute or registry entry.
Role-transition identifiers refer only to transitions already implemented by
the adapter. The data language has no arbitrary state machine or expressions.

Retain original `Rule` and custom YAML interfaces. The KB owns default rule
authoring; an export generates byte-stable legacy YAML. Bind the selected
rule's ID, kind, scope and pattern to its selected KB descriptor before using
specialized analysis. Same ID alone never authorizes richer observation.
Custom altered definitions retain the current generic behavior and assurance.

Current Java matching does not prove a fully qualified library symbol.
The illustrative `javax.crypto.KEM.getInstance` in the original roadmap must
therefore be represented as a public API identity plus the current syntactic
matching capability, not a newly asserted resolved binding. New symbol
resolution would require a separately specified adapter change.

Data additions must pass all downstream boundaries. Dynamic IDs must survive
hit collection, normalized observations, typed safety validation and report
projection without fixed per-algorithm Rust allowlists. Privacy remains
conservative and independent; records cannot authorize emitting raw arguments,
private bodies or unknown scanned strings.

## Assessments and conditions

Assessment records contain `subject_ref`, `property`, typed `value`, optional
`when` and `evidence`. Separate claims for purpose, construction, quantum
exposure, classical concerns, standards status, parameter descriptors,
existing public encoding constraints and ideal attack-model parameters.
Do not store a single `safe` verdict as a substitute for these axes.

Condition atoms are exact enum/string equality over declared public fields,
inclusive integer ranges, ecosystem-aware version intervals and UTC date
intervals. A record has a conjunction of atoms. Alternatives are separate
records. No regex/embedded code is allowed in assessment conditions. String
version ordering and inference from an unresolved dependency range are forbidden.

Queries distinguish a satisfied condition, an unsatisfied condition and
missing/contradictory premises. False means not applicable; missing means
unknown. Matching verified contradictory claims fail package publication;
there is no last-write-wins or automatic preferred publisher. Runtime
descriptor ambiguity yields unknown with fixed reasons. A known concern on
another axis is retained even when one axis is unknown.

Assessments do not infer actual use, resolved runtime/library installation,
implementation validation, trust, standards conformance or operational security
bits. Existing local policy executes in Rust, consuming facts and scoped
operator claims with the existing decision precedence.

## Capabilities, migration and presentation

Capability records contain a library/protocol subject, public operation,
algorithm/construction reference, conditional versions/provider/OS/build
requirements, tri-state documented support and citations. Distinguish
documented availability from an observation of the deployed environment.
Do not infer TLS, JOSE, PKI or peer support from a primitive implementation.

Migration records contain source identity/family, intended use, candidate
references, explicit parameter choice requirements, compatibility/prerequisite
IDs, restrictions and an action reference. Signature candidates cannot serve
KEM use. Preserve existing unknown purpose and prerequisite behavior.
Do not invent PQC JOSE IDs or replace AES wholesale with a public-key scheme.

Source records contain publisher/document/edition/publication status, exact
URI, retrieval date with actual precision, raw hash and redistribution terms.
Record-level evidence adds exact clauses. Local advisory judgments are labeled
as local policy and cite their basis; they are not quotations from a standard.
Review errata and supersession explicitly. Git retains change history.

English/Japanese messages reference rule/action IDs and shared factual inputs.
Versions, thresholds and conditions are formatted from common data. Messages
contain presentation text, not an independent compatibility judgment.

## Common API and per-run integration

`pqc_scan_knowledge` depends on no core, detector or reporting crate. Its public
API exposes immutable snapshots and borrowed/owned DTOs for identification,
detection definitions, applicable claims, capabilities, migration candidates
and provenance. Result states retain known/unknown/not-applicable distinctions
and bounded fixed reasons. Do not add an enum variant per algorithm or API.

Existing functions remain bundled-snapshot wrappers. New explicit-snapshot
functions accept `&KnowledgeSnapshot` or shared `Arc<KnowledgeSnapshot>`.
Thread that handle through pipeline workers, detector context, normalization,
assessment and writers. No thread-local/global mutable selection, accidental
default lookup halfway through an external-KB run, or per-record allocation
leaks to satisfy legacy static lifetimes.

CLI `--kb-dir` selects complete local knowledge. Existing `--rules-dir` remains
the matcher input; a detection update supplies the corresponding generated
rules and their digest. Record actual custom-rule hashes separately from the
generated default hash. A mismatched specialized binding is not trusted.
Default calls use bundled fixed data, independent of the current directory.
Serve pins the selected snapshot for each job; later jobs may select another.
An interrupted/failed load must not publish a partial snapshot.

The metadata sidecar records KB/schema/upstream/actual rule hashes, catalog and
policy versions, reference time, used IDs/sources and output file hashes. It
does not add required fields to existing public structs. It is written after
actual output hashing, does not hash itself, and must not certify stale files
from an earlier run. Reuse safe output boundaries. Preserve captured input
knowledge separately from explicit later reassessment knowledge.

## Assessment version contract decision

### Evidence

- `schemas/assessment-v1.schema.json:7` fixes `catalog_version` to
  `local-assessment-1`; its profile also fixes `migration-review-v1/1.0.0`.
- `schemas/migration-assessment-v1.schema.json` fixes catalog
  `migration-facts-v1/1.0.0` and policy/model version strings.
- `crates/pqc_scan_core/src/migration/mod.rs:216` rejects any other catalog pair
  in `SavedEvidence::from_bytes_with_catalog`.

The approved roadmap requires source-backed corrected facts, honest catalog
versioning, and preserved output contracts. A new provenance sidecar cannot
make a changed catalog label pass an old schema. Leaving the old label on
changed finite-catalog meaning would conceal the change. This conflict must
be resolved before modifying the public evaluator/serialization contracts.

### Recommended amendment: explicit v2 assessment output

Retain v1 input readers and historical result schemas unchanged. Introduce new
versioned assessment envelopes/files for KB-based assessments and truthful
catalog versions. Newly produced KB assessments use the new envelopes; legacy
scan/inventory/SARIF/CBOM contracts remain unchanged. Publish the assessment
output migration and compatibility exception before adoption. This preserves
readability of old data but does not promise that an existing assessment-v1
consumer can consume a new v2 assessment without updating.

Existing Rust signatures remain available; any function promising a v1 result
must retain that promise or receive a new explicit API, never silently return
incompatible data. The exact default CLI behavior is part of this decision:
the recommended new KB workflow uses the new output, while an existing v1
workflow is not silently switched. Corrections are part of the KB evaluator,
not a falsely relabeled historical catalog.

### Alternative: freeze v1 evaluation meaning

Keep existing assessment outputs and finite interpretation unchanged while
moving their checked knowledge into a pinned compatibility dataset. Expose
new facts/corrections through a separate explicit KB assessment path and
versioned output. This avoids changing existing assessment commands, but it
amends the earlier preference against separating migration and corrections.
It cannot justify treating unverified legacy claims as newly verified knowledge.

### Human adoption required

The maintainer must select the compatibility/default behavior before dependent
implementation. The source rule is `AGENTS.md`, Security and Compatibility:
"Stop affected work and obtain human review for" "storage format changes"
and "rule changes that could break compatibility". The accepted roadmap also
requires review of schema/read-boundary/compatibility design before implementation.
Preparation and primary-source acquisition may continue without changing these
contracts. Neither implementation nor test review replaces this human decision.

## Adoption record

On2026-12-02 the user selected: v0.6 KB assessments move to v2 output,
old v1 data remains readable, and integrations consuming assessment outputs
need updating. This authorizes the recommended versioned-output amendment,
including the concrete KB schema/read boundary described above. V1 source
input formats and historical schemas remain retained. No claim of completed
implementation or independent source verification follows from this adoption.
