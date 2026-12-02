# Cryptographic Knowledge Base contract

[日本語](KB-DESIGN.ja.md) · [Roadmap](ROADMAP.md)

Status: adopted architecture and v2 assessment amendment, 2026-12-02.
Scope and original acceptance: [ROADMAP](ROADMAP.md), task088.
Baseline: `04719d48d811e305d7ff37d8ae861515271bd2ad`.

The user approved the overall architecture, offline data replacement and
source-backed correction policy. The version contract conflict discovered
below was not represented in the original plan. The user explicitly selected
v2 KB assessment outputs with retained v1 input reading on 2026-12-02.
This document records the adopted design. Implementation, verification and both independent review stages are complete; see [task088 results](../../../tasks/088/RESULTS.md).

## Package and immutable loading

One package consists of `manifest.json`, verbatim pinned CycloneDX JSON/schema,
curated YAML records and local validation schemas. A generated legacy rule
directory accompanies detection updates. These are data artifacts, not an
executable plugin system. A KB may not request network, filesystem discovery,
module loading, script execution, or additional parser capabilities.

The manifest has exactly these fields:

| Field | Type/constraint |
| --- | --- |
| `schema_version` | Integer, exactly1 |
| `data_version` | Three-component release version; initially0.6.0 |
| `assessment_catalog_version` | Required canonical three-component assessment data edition; initially2.0.0 |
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

V1 support claims retain their original family scope. A configured migration
path applies only to its selected family, or to its exact parameter identity
with a verified family ancestry. Adding an alternative to the KB cannot apply
those claims to that alternative. With no configuration, known v1 support
booleans cover only the existing v1 family vocabulary. Unscoped alternatives
remain unknown proposals; explicit v1 configuration is still a closed input
contract. The flat v1 assessment context cannot represent new candidate-specific
support and leaves those prerequisites unknown.

Source records contain publisher/document/edition/publication status, exact
URI, retrieval date with actual precision, raw hash and redistribution terms.
Record-level evidence adds exact clauses. Local advisory judgments are labeled
as local policy and cite their basis; they are not quotations from a standard.
Review errata and supersession explicitly. Git retains change history.

English/Japanese messages reference rule/action IDs and shared factual inputs.
Versions, thresholds and conditions are formatted from common data. Messages
contain presentation text, not an independent compatibility judgment.

Bounded message-capability references format one capability's library-version
range, and advisory version-baseline conditions compare a declaration against
its minimum. Both require explicit engine capability declarations and validated,
admitted references. Baseline comparisons are available only in recommendation
conditions, preventing recursive derived safety/capability claims. They do not
prove provider, build, installed version or protocol support; unresolved versions
and unavailable dated facts remain unknown. The same dependency is traced and
reported by semantic KB diff. Exact field/reference/comparison complements are
disjoint; unrelated references are not assumed equivalent.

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

### Adopted amendment: explicit v2 assessment output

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

### Default-wrapper implementation boundary

Under the adopted v0.6 KB/v2-output decision, unversioned Rust entry points and
normal CLI evaluation use the fixed bundled snapshot. They keep their Rust
signatures and read historical v1 observations, but produce truthful v2
assessment envelopes. Explicit requests for retired v1 evaluation catalogs or
profiles fail with a migration diagnostic; no alias silently changes a requested
v1 output. Callers that parse assessment output must update to v2.

Default saved-input wrappers retain at most the format's already bounded input
bytes in a private buffer whose Debug implementation prints only byte count.
Evaluation reprojects those same hashed bytes with the captured snapshot and
explicit requested date. It never reloads files or chooses a newer KB. Explicit
KB/date readers remain bound to that exact date. Session previews can instead
project directly at the saved collection instant using their supplied snapshot,
without consulting the bundled KB for a metadata-only preflight.

C source rule-group routing uses `source.c.rule:<canonical-name>` descriptors
with a validated target and one existing rule group. Certificate signature
descriptors may select `legacy_scope: oid` for historical/custom composite
matcher input. These local compatibility conventions carry implementation
evidence and do not assert cryptographic safety or runtime support.

### Alternative: freeze v1 evaluation meaning

Keep existing assessment outputs and finite interpretation unchanged while
moving their checked knowledge into a pinned compatibility dataset. Expose
new facts/corrections through a separate explicit KB assessment path and
versioned output. This avoids changing existing assessment commands, but it
amends the earlier preference against separating migration and corrections.
It cannot justify treating unverified legacy claims as newly verified knowledge.

### Human adoption boundary (satisfied below)

The maintainer selected the compatibility/default behavior before dependent
implementation, as recorded below. The source rule is `AGENTS.md`, Security and Compatibility:
"Stop affected work and obtain human review for" "storage format changes"
and "rule changes that could break compatibility". The accepted roadmap also
requires review of schema/read-boundary/compatibility design before implementation.
Preparation and primary-source acquisition may continue without changing these
contracts. Neither implementation nor test review replaces this human decision.

## Adoption record

On 2026-12-02 the user selected: v0.6 KB assessments move to v2 output,
old v1 data remains readable, and integrations consuming assessment outputs
need updating. This authorizes the recommended versioned-output amendment,
including the concrete KB schema/read boundary described above. V1 source
input formats and historical schemas remain retained. No claim of completed
implementation or independent source verification follows from this adoption.

## Wire representation and intermediate integration notes

This section and the public-object boundary notes below retain intermediate
implementation checkpoints. Statements about draft data, transitional wrappers
and open migration work describe those earlier checkpoints, not the completed
package. The final default-wrapper boundary above and [task088 results](../../../tasks/088/RESULTS.md)
describe the accepted implementation.

The v1 KB record schema is in `knowledge/schemas/records-v1.schema.json` and
its Rust counterpart is `pqc_scan_knowledge::Body`. Algorithm records use the
shared `algorithm` body tag; typed ID prefixes distinguish family, curve and
construction identities. `legacy` contains the preserved external identity.
Detection records use `channel`, `adapter`, `language`, a namespaced `key`,
`target_ref`, adapter-specific bounded `values`, an optional `rule` matcher
binding, and optional `message_ref`. This is the concrete representation of
the conceptual match/selector fields above. Unknown source handler capabilities
are rejected; no arbitrary code or expressions run from values.

The initial 139 matcher definitions reference 139 English message records for
finding labels, local risk/severity/confidence and compatibility advice. The
matcher no longer owns a second editable copy of those fields. These messages
are not algorithm safety assertions. Factual versions and prerequisites still
need extraction into shared capabilities/migration inputs and paired Japanese
messages before release; copying baseline advice does not verify it.

Lookup bindings with the same key may coexist only in disjoint record-level
date intervals. Selection uses the explicit query date, with no last-writer
precedence. The reference date selects generated default rules. Both matcher
semantics and data capabilities must agree before specialized source analysis
is authorized. Existing parser state, shadowing and work limits remain in Rust.
The nested API/type/operation tables inside all 20 handlers are not yet fully
migrated; the handler binding change alone does not meet that exit criterion.

`generated_rules` hashes the sorted deserialized Rule definitions encoded by
Rust's JSON serializer. It is independent of YAML formatting and differs from
the per-run digest for a custom matcher set. Export refuses an inconsistent
expected digest. `kb info` shows expected/compiled digests; the explicit
`refresh-manifest --binary` authoring operation can refresh the derived digest
without changing any record's verification status.

`scan.knowledge.v1.json` records consulted IDs and their sources, not a claim
that every inspected assertion was applied. Its current trace covers explicit
KB observation/assessment paths and matching finding rules. Migration of the
remaining consumers is required for full trace coverage. Report hashes are
captured from the exact bytes handed to the safe publisher, without reopening
mutable output paths. The sidecar excludes itself and stale unrequested files;
it does not promise that another process cannot alter files after publication.

All production candidate records are currently draft. Formal queries exclude
them, and publication validation fails. The opt-in synthetic integration tests
prove transport and data-driven changes; they do not establish primary-source
admission or v0.6 seed completeness. Default legacy consumers, complete saved-protocol
data, full old-table removal, distribution, paired user documents,
OSS accuracy evaluation and required independent reviews remain open.

## Implemented public-object and saved-input boundaries

The `public-der.v1` adapter binds `der.public_key:<oid>`,
`der.signature:<oid>` or `der.curve:<oid>` to an admitted identity. Its finite
shape vocabulary is RSA positive integers, DSA positive integers/parameters,
EC point shape or fixed raw octets. Parameter rules are explicit and bounded;
records cannot install another ASN.1 decoder. Fixed lengths and curve field
sizes are conditional assessment facts. Missing knowledge is incomplete,
never a statement that a key/signature is valid or a certificate trusted.
Owned curve names are retrieved at projection rather than leaked into the
historical public `Option<&'static str>` field. Legacy wrappers retain v1
behavior until the complete seed/consumer migration can be admitted.

`SavedEvidence::from_bytes_with_knowledge` and `read_with_knowledge` read v1
saved formats with an explicit snapshot and evaluation instant. The ordinary
v1 constructors/evaluator retain the historical catalog. KB projections are
bound to their evaluation instant and use `evaluate_with_knowledge`, producing
`migration.assessment.v2.json` with `cryptographic-knowledge/2.0.0` and
`migration-decision-v2/2.0.0`. The adopted decision-table order remains Rust.
Target IDs retain the exact input/occurrence identity; v2 candidate/decision
identity additionally binds the selected KB digest. Validation recomputes
against that snapshot, date and scoped context rather than accepting another
report with plausible references.

Saved protocol bindings use `saved-protocol.v1` and namespaces `tls.version`,
`tls.cipher_suite`, `tls.group`, `ssh.kex`, `ssh.host_signature` and
`ssh.marker`. Unknown records do not promote saved assurance or resistance.
Registry names/IDs must agree; a known name cannot be borrowed by a different
numeric ID. Version-specific wire consistency checks remain part of the
existing saved-format parser. No network or handshake occurs during reassessment.
The production protocol candidates and complete primary validation remain open.

The explicit `assess --kb-dir` workflow writes v2 plus a knowledge receipt.
The receipt identifies the current evaluator, consulted records and exact
published report bytes. Its rules field is null: the v1 input does not contain
the original rule digest. This does not replace missing collection knowledge
with the current KB or imply collector authenticity. Existing writers that
promise v1 output reject a v2 report; the new writer is explicitly named.

## Single identity projection and scoped normalization

Admitted algorithm records index their canonical `(namespace, identifier)`
projection directly. Separate `identity.v1` records describe aliases, OIDs and
other external namespaces. An alias cannot contradict an active canonical
identity; multiple applicable canonical projections are unknown. This avoids
requiring a second canonical-name record for every algorithm addition.

Source normalizer records point to that identity with `target_ref`; their
`values` may add only bounded public parameter bindings and supported selector/
parameter admission flags. They cannot restate namespace/name/purpose. Optional
source-language restrictions require a matching source language, including at
observation normalization. An API queried without language context cannot use
a language-specific mapping. Handler bindings select language through matcher
scope, and canonical identity aliases remain language independent.

The shared curve query uses the admitted role-qualified curve descriptor and
conditional `field_bits` claim. DER shape extraction, source parameter checks
and assessment consult the same descriptor rather than storing separate OID/
size tables. Curve bindings agree with any pinned upstream OID/form. Algorithm
parameter rules request `interpret_named_curve`; no local `curve.<oid>` width
map is accepted. Record-level verification/date and unknown premises still apply.

Construction components have optional bounded `parameters`, defaulting empty.
These describe an existing primitive's role-specific parameters and reuse the
same assessor; they are not another algorithm-safety catalog. Identity defaults
and supplied contradictory parameters cannot silently overwrite one another.

Migration queries index the source/use-case pair and retain applicability for
audit. Their candidate/requirement envelope is bounded before use. Repeated
candidates merge requirements, steps and sources; unknown overlapping conditions
prevent a ready migration rather than silently dropping a possible requirement.

The finite Node source adapter uses `source.node.module:*`, `api:*`, `type:*`,
`key_property:*` and `factory_selector` lookups. API values select implemented
`keypair`, `signer_factory` or `reference` roles. The initial keypair/factory
selector supports argument zero; other positions are rejected, rather than
silently interpreted with the wrong call shape. Type targets share canonical
Algorithm projections. JavaScript and TypeScript use the same language-neutral
Node bindings, while matcher scope still gates the handler. Nested object options
use conservative presentation privacy when the existing flat assignment analysis
cannot establish their references.

Rust source descriptors use `source.rust.crate`, `type`, `generation`, `receiver`,
`tls_type` and `tls_method` lookup namespaces. The crate descriptor declares
whether the implemented tuple-keypair analysis applies; receiver rows select only
positions zero or one. Wildcard imports remain bounded local bindings. These
rows do not load crates, resolve dependencies, evaluate code or negotiate TLS.

C# descriptors use `source.csharp.class` and bounded longest-prefix `prefix`
lookups to select existing semantic roles, Algorithm targets and one of the three
existing C# rule families. Exact class definitions precede namespace prefixes.
`parameter`, `parameter_family`, `generation_parameters` and `component` rows
supply canonical targets. `operation`, `factory`, `init`, `constructor_selector`
and `crypto_operation` rows select existing syntax/state paths. No data-defined
state machine is executed. Factory keys contain role, family and method. PQC
factories require an explicit family; only classical/construction compatibility
rows use a family wildcard, and only construction references permit a method
wildcard. Factory values distinguish no selector from the existing argument-zero
selector and state whether the selector is required. Encoded key bytes never
become an algorithm parameter through that selector. Known family compatibility
uses admitted family references rather than a name-prefix guess.

Registered source argument spans feed the existing bounded presentation analysis
for explicit-snapshot C/C++, PHP, C#, Python, JavaScript/TypeScript and Rust. This
protects values for newly registered APIs while preserving typed public references.
Malformed argument shapes and unresolved nested values keep conservative protection.

PHP descriptors use `source.php.class`, `static`, `compat`, `function`, `key_type`,
`agreement_type`, `member`, `xml_method`, `guard_type` and `opaque_static`
namespaces. Class descriptors select implemented semantic roles and existing
rule families. Generation descriptors declare the two existing tuple positions'
roles. Function descriptors distinguish fixed references, key generation,
signature references and agreement references, with bounded argument indices and
named labels. Known output arguments invalidate prior local values; incomplete
output descriptors are rejected. Unknown calls remain conservative. Key-type
constants select canonical targets; signature keys without local provenance do
not default to RSA. These lookups never load a PHP extension or establish runtime
versions, implementation validation or successful execution.

JOSE descriptors use `source.jose.module`, `method`, `algorithm` and `options`.
The finite signing adapter retains its existing three-argument options shape,
property uniqueness checks, matching header override and namespace stability
rules. Module and method names and the three option/header keys are data.
Algorithm identifiers reference shared Algorithm records and source normalization
mappings. Existing pure relative wrappers use the same root snapshot; consulted
IDs share a per-run trace, while lexical bindings remain local to each parsed file.
Possible private arguments stay protected independently of whether the algorithm
or its parameter set can be established. JSON Web Algorithm validity, a library's
accepted selector and deployed runtime support remain separate claims.

`manifest.assessment_catalog_version` is a required canonical three-component
numeric edition, initially `2.0.0`. It is separate from `data_version`,
`schema_version` and the code-owned policy/model execution versions. V2 live
assessment `catalog_version` and `knowledge.catalog_version` carry the selected
edition, as do saved v2 decisions and their receipt. The catalog ID is fixed by
the supported assessment model. A changed data edition may change assessment and
candidate IDs while preserving observed input/target/asset identities. V2 schemas
accept the edition's canonical syntax, and saved-result validation still recomputes
against the exact selected snapshot. An incompatible model/capability requires
code/schema support; a new catalog data edition does not require a new executable.

External package I/O uses cap-std/cap-fs-ext 4.0.3 directory capabilities on
supported native platforms, with no-follow traversal for each internal component,
regular-file checks and bounded reads. Unix file opens are nonblocking. Package
paths use a portable filename subset that rejects devices, streams and ambiguous
Windows spellings. A caller-selected root is the explicit ambient authority;
package entries cannot select another root through links or parent traversal.

Record and Registry schema programs are code-owned model definitions. The binary
compiles its embedded supported schemas, after checking that supplied contracts
match. Documentation annotations may change; property names, enum data, refs,
constraints and combinators remain significant. Unknown schema programs are not
executed. This preserves data-only knowledge updates without allowing a package
to disable validation or introduce recursive validators. Original upstream/schema
bytes and their hashes remain retained separately.

Additional implemented finite lookup namespaces:
- `source.ruby.namespace`, `class`, `constructor`: existing one-argument cipher
  selection and conservative namespace/mutation analysis; method spelling is data.
- `source.node.receiver`: a method selects the existing sign/verify operation role.
- `source.python.alias_module`: exact import module, with an explicit descendants
  flag for qualified submodules. Dot boundaries and existing binding checks apply.
- `source.display_api`: admitted public callee spelling only; never raw arguments.
- `source.configuration`: admitted literal provider/property/group values; complete
  bounded colon lists only. A reference does not assert availability or negotiation.
- `source.c.selector`: separate selector namespaces and literal/constant forms.
- `source.c.constructor`: fixed identity, selector/index/result role, or one of the
  existing tracked key/context conversions. Raw-key selectors have separate sets.
- `source.c.operation`, `operation_target`, `output`, `transfer`: input key roles,
  registered algorithm-role projection, existing write barriers, and the existing
  generated-key/context-from-key transfers. No arbitrary state machine is loaded.

A detection rule's explicit target also participates in source normalization when
its captured ID, kind, scope and pattern match the actual matcher. Same-ID custom
changes do not inherit that correspondence. Language/date/admission checks apply;
the projected algorithm retains reference assurance, with source IDs in provenance.

`source.library` owns opaque project-reference display labels and markers. It
carries no version/capability or algorithm assertion. Public legacy enum callers
remain compatible, while the selected snapshot can register a new reference
without adding a Rust variant. Owned admitted labels participate in source
ambiguity comparison and target-mismatch clearing. Lifecycle claims embedded in
old wording require primary-source review before seed admission.

## Assessment catalog interpretation policy (candidate v1)

The lifecycle/integration status in this historical candidate note was superseded
by the completed source-scoped standards integration recorded in task088.

`classical_standard` is the compatibility catalog's category for a published
classical scheme specification. It is not a current approval, conformance,
implementation validation or recommendation. In particular, DSA's restriction to
verification of previously generated signatures in FIPS 186-5 must be represented
with the applicable standards/policy conditions; a historical category cannot
authorize new signing. That lifecycle integration is not yet complete.

`draft` can identify a pre-standard submission family. The source document's own
publication status is recorded separately; this category does not turn a CRYSTALS
submission into an IETF draft. Historical TLS draft groups remain separate from
FIPS ML-KEM groups, including when IANA has obsoleted their code points.

Ideal search/collision exponents are local mathematical interpretations of
explicit oracle models. They are not operational security-bit estimates or claims
that classical weaknesses are absent. A missing classical-concern record means
that this catalog enumerates no concern for that query, not proven classical
safety. Unknown/default values do not require duplicate fact records.

`unverified_combiner_no_resistance_inference` records a limit of this analyzer's
knowledge and verification. Component identities can be recognized without a
local verification of a combiner implementation, composition proof, runtime or
protocol deployment. Neither concatenation syntax nor registry membership alone
admits a whole-construction quantum-resistance verdict.


## Conditional advice and locale projection

During the intermediate schema-1 implementation, the model distinguished local finding advice from
primitive migration candidates. `recommendation` records contain `match_field`,
`match_value`, typed `when`, bounded `order`, `terminal` and optional `action_ref`.
Anchors are finite structured finding/language fields. No raw program, source
read instruction, expression evaluator or network operation is accepted. An
English action message supplies the existing public action fields; its
`output_id` preserves the external action identity while its message `action_id`
identifies the selected variant for paired locale lookup. One optional example
uses the closed `example.language`, `example.before`, `example.after` triple.
This is a representation within the not-yet-released KB format, not an amendment
to published v1 inventory/context or v2 assessment outputs.

Only admitted rows enter the bounded advice index. Missing condition premises
remain unknown and cannot trigger an action or terminal stop. A declaration is
classified as exact numeric text, constraint/unresolved, or missing; exact text
still does not establish an installed runtime or provider capability. Advice
recipes must explicitly handle their applicable scope. Existing default/legacy
recommendation paths remain transitional until the admitted seed is complete.

Display messages are indexed by `(action_id, language)` with nonoverlapping
record dates. The selected snapshot is retained privately in `ScanDocument`.
Matched rule messages require the same matcher and original authored copy;
custom copy is preserved. Both HTML locales, Markdown and standalone rule
explanations use this captured identity. Missing/draft locales use a visibly
unregistered original-text fallback, never a legacy same-ID translation.
Advice variant translations follow the selected English payload through existing
grouping; conflicting locale identities for an identical payload remain unknown.
All consulted admitted display/advice records contribute to the output receipt.


## Scoped restrictions and reference classifiers

A `standards_restrictions` text-list claim carries explicitly scoped standards
notes separately from a historical standardization category. Applicable notes
join the existing concern list without erasing quantum exposure; missing
conditions do not apply a restriction. The DSA candidate describes FIPS 186-5
Section 4, not organizational compliance or a universally prohibited operation.
Admitted `status.<code>` messages provide paired human descriptions. Migration
assessments retain these display words privately, bound to the selected snapshot
and evaluation date; their canonical v2 JSON fields stay unchanged. Display source
records participate in provenance. Initial live-scan diagnostic/copy consumers
and remaining legacy terminology still require the final consumer audit.

Public-reference classifiers use `advice.flag:*` detection descriptors over finite
finding fields or declared dependency names, equality/prefix/contains, explicit
case handling and optional ecosystem exclusion. The loader bounds them to 128
admitted descriptors and 16 fact names. These are local advisory classification
facts, not installed capability assertions or source-read instructions. Advice
conditions also support typed `not_equal`; missing operands remain unknown, and
equality/inequality contradictions are considered during overlap checks.

## Bounded factual display and v1 authoring choices

`message-capability.v1` permits only capability `library.version` boundary
substitution in display fields/steps. Examples are
`{{kb:cap:node-keygen-ml-dsa-44#version_min}}` and
`{{kb:cap:node-keygen-ml-kem-768#version_max_exclusive}}`. These are direct
references, not expressions. A capability must contain exactly one such range.
Reference integrity/admission, eight substitutions per text, 128 per record and
4KiB rendered text bounds apply. Catalog dates gate message/fact availability.
A rendered edition boundary does not assert that provider, OS, native backend,
build, actual version or operation inputs satisfy capability conditions.
An upper review bound is not a newly inferred removal/deprecation date.

The common API returns rendered record data and consulted IDs. Advice, paired
presentation and generated rule metadata use it; original authored bytes remain
the digest/diff authority. Missing/expired facts suppress the affected message,
not an independent known concern. The new engine capability must be declared;
it is not a detection adapter. Diff output includes direct factual references.
No output schema or v1 input format is changed by this display facility.

The migration form's private target response supplies admitted catalog choices
and concrete child parameter names from the session snapshot. Migration claims
with unknown conditions do not produce offers. The existing migration-context
v1 vocabulary/use-case association remains a compatibility filter, not an
assertion that these are universally appropriate candidates. A nonrepresentable
family such as SLH-DSA is not offered for a v1 write. The v2 assessment can still
report its own data-backed candidates. An empty selected catalog does not fall
back to legacy frontend choices. Legacy no-KB UI fallback remains pending the
seed/default transition. No context-v2 storage format is introduced.

## Public selector facts and source privacy

Exact literal ranges selected by an existing parser role may carry the resolved
public algorithm identifier across detector boundaries. They are ephemeral;
none of the ranges or surrounding arguments is a new wire field. A lexical
observation contained in such a literal retains lexical assurance and referenced
usage. Other matching words in payload/key arguments remain opaque, even when
identical to the public selector's name. Reassignment/header conflicts and
unknown API roles do not authorize these ranges. Full source/argument masking
continues independently.

A typed canonical named target resolves through the shared admitted identity
index when no explicit source projection exists. An existing explicit language
projection still has to match. Parameter interpretation still requires explicit
parameter permissions; a known identity does not authorize unknown parameters.
Raw lexical recognition continues to require its explicit vocabulary. This
prevents a newly registered API target from disappearing at a second independently
maintained spelling table. The exact consulted canonical identity joins the
receipt. Plain, payload-free generation/import syntax retains existing finding
identity inputs; opaque arguments continue using protected display data.

## Review correction: unknown conditions and standard scope

The existing public Rust AlgorithmAssessment fields remain constructible without
adding required fields. Its compatibility concern vector uses reserved engine
metadata prefixes internally; curated concern values cannot forge those prefixes.
Public accessors and v2 serialization separate classical concerns, descriptive
standard restrictions and knowledge applicability uncertainty. New optional v2
JSON fields are `standards_restrictions` and `knowledge_uncertainty`; historical
v1 output schemas remain unchanged.

An admitted conditional concern with unknown applicability blocks Pass without
erasing known parameters, quantum exposure or independently known risk. An absent
optional concern category is not treated as a known conditional claim. A standard's
descriptive scope note does not establish scientific weakness or that a project
violated/adopted the standard. Local policy still treats independently known
quantum/classical risks as risks when another attribute is unknown.

### Registered rule identities and literal imports

An exact admitted source descriptor selects a finite handler independently of
its external rule ID. Internal dispatch aliases do not grant privileges to a
custom rule. At most128 source-facts rule registrations (including drafts) are
accepted per package. Additional registrations reuse an existing parsed tree and
share remaining match/byte budgets; syntax/state capabilities remain compiled.

Regex descriptors can select `values.selector: go_import`. The selector parses
actual literal Go import paths once per file, then applies each exact admitted
regex to the whole path. It contains no cryptographic package-name table. Unknown
selector names are rejected. Comments, ordinary strings and non-Go files cannot
supply import evidence. Unregistered custom rules retain generic regex semantics.
Packages using this selector must declare `go-import.v1` in addition to
`regex.v1`. The selector is not a separate adapter. This prevents an executable
without literal-import selection from accepting the package with generic regex
semantics.

### V2 candidate boundary

Purpose-specific migration candidates require a declared classical use case.
An unknown-purpose RSA reference does not select a signature replacement. RSA
with declared signature use can expose ML-DSA and SLH-DSA candidates while their
deployment prerequisites remain unknown. The initial catalog does not return a
replacement for an already-PQC ML-DSA signature or for AES encryption. V2 golden
coverage preserves this boundary rather than restoring the v1 generic candidate
list. This candidate difference is independent of seed admission status.

### PHP references with untracked return shapes

The `php-reference-only-keygen.v1` capability allows a Compat key-generation
descriptor to contain only `operation: keygen`. It still identifies the admitted
call and algorithm. Without both pair roles, the existing value extractor returns
unknown and propagates no key type through numeric or named destructuring/indexing.
This is used for Compat ML-DSA's named `signingKey`/`verificationKey` arrays. It
does not implement associative-array state tracking. The extension's documented
numeric pairs keep their complete, validated role declarations. A partial pair or
unknown role remains invalid; an executable without the capability rejects the
package. Extension and Compat method names and return shapes are independently
verified rather than inferred from similar class names.

## Bounded policy and human projection capabilities

`hybrid-monitor.v1` declares the boolean `negotiated_hybrid_monitor` local-policy
fact. The engine preserves known parameters, concern/unknown guards, exact role,
verified-session assurance and applicable known use before consulting it. Missing,
false, draft, expired or conditionally unknown values cannot authorize Monitor.
Quantum exposure remains unknown where the combiner implementation is unverified.
The old status-token vocabulary remains only in frozen v1 validation.

`report-equivalence.v1` permits a bounded `equivalence_group` on admitted English
rule messages. Human projection requires exact captured category/description/hint
and preserves evidence, position, risk and missing/redacted isolation boundaries.
Different selected snapshots and caller-owned copy cannot borrow another group's
metadata. Machine records and identities remain separate and unchanged.

Migration `requirements` describe support premises; `constraints` and the action's
ordered steps retain mandatory validation work. Implementation validation is a
required pre-deployment action, not an invented context-v1 support boolean.
Unknown new requirements still block readiness. Paired candidate messages use the
same captured snapshot and trace, retain canonical machine steps and fall back on
unavailable or ambiguous translations. Markdown and HTML expose required checks.

Selective privacy can reuse only an existing language-qualified global call
shape, or an exact admitted PHP public-key static import role. The latter exposes
only positional slot0; additional and all unmapped named slots remain protected.
The helper's final boolean participates in the actual decision. Leaf names,
foreign namespaces and case variants of C functions cannot borrow a shape. New
unreviewed argument layouts retain conservative literal masking; nearby ordinary
statements remain readable. These rules never establish cryptographic support.


## Display-text membership and parameter diagnostics

The finite `display-text.v1` capability enables `lookup.v1` records keyed by
`display.token:<ASCII-UPPERCASE-TOKEN>` (one `spelling` value) or the single
`display.shape:tls_suite` shape (no values). Both are local presentation policy,
not algorithm identities or safety assertions. Language, target, rule and message
references are prohibited. At most128 display records, including dated editions,
are accepted per package. The loader rejects larger sets before scanning sources.

The same selected snapshot supplies AST lexical prefilters and exact-token
membership to the core display-range projection. Syntax, shadowing, scope, exact
span validation, the bounded TLS identifier grammar and privacy remain Rust
responsibilities. Classification records contribute consulted IDs. A data update
can add a token without changing its parser or downgrading live API requests.
The existing21 exact tokens and TLS shape are independently admitted from the
pinned baseline; the two original Rust word lists are removed.

Missing integer-domain parameters are diagnosed from the selected public DER
binding's existing `dsa_sequence` parser strategy and observed parameter kind.
Display-name compatibility overrides cannot choose this diagnostic. The strategy
executes the existing ASN.1 parser; no new algorithm-specific parser is introduced.
