# Cryptographic Knowledge Base design specification

[日本語](KB-DESIGN.ja.md) · [Roadmap](ROADMAP.md)

This document defines the v0.6 KB's data, runtime behavior and compatibility
rules. The [roadmap](ROADMAP.md) defines implementation phases and acceptance
criteria. Work history, review decisions and execution results are kept in task
records, not in this specification.

## 1. Purpose and division of responsibility

The KB is a local collection of cryptographic knowledge. Rust code loads it once
and shares a fixed, read-only view, called a **snapshot**, throughout one scan or
evaluation. The same executable can use a different complete KB package.

| Responsibility | KB data | Rust code |
| --- | --- | --- |
| Identification | Names, aliases, OIDs, protocol identifiers and algorithm relationships | Read existing parser results and resolve the registered mappings |
| Detection | API/type names, selectors, supported argument positions and rule definitions | Parse syntax, resolve local names, track reassignment and extract evidence |
| Assessment | Parameter limits, quantum/classical facts, standards notes and conditions | Compare values and apply the existing decision order |
| Migration | Purpose-specific candidates, support conditions and required checks | Evaluate applicability and aggregate migration decisions |
| Presentation | Paired messages, public display names and references to shared facts | Protect sensitive data, group results and render reports |

For example, an API using an already-supported call shape can be registered in
KB data. A new language construct, ASN.1 decoder, state-tracking method or network
handshake needs a code change. Data cannot execute scripts, add arbitrary state
machines, read source files on its own or request network access.

The design uses Git-managed JSON/YAML files. It has no database server, vector
index, RAG, online knowledge service or runtime auto-update. New crypto-agility
assessment, dependency graphs and protocol analyzers are outside v0.6.

## 2. Package layout and loading

### Package contents

| Location | Content |
| --- | --- |
| `knowledge/manifest.json` | Versions, required engine capabilities, file paths/hashes, upstream information and generated-rule digest |
| `knowledge/upstream/` | Pinned CycloneDX data, matching schema, license and acquisition information; original bytes are retained |
| `knowledge/curated/algorithms/` | Algorithm, family, curve and construction identities |
| `knowledge/curated/detection/` | API/identifier mappings, lookup descriptors and default matchers |
| `knowledge/curated/assessments/` | Conditional parameter, safety, standards and encoding facts |
| `knowledge/curated/capabilities/` | Documented library/protocol support under stated conditions |
| `knowledge/curated/migration/` | Migration candidates and local recommendation rules |
| `knowledge/curated/sources/` | Source editions, exact locations, hashes and authority |
| `knowledge/curated/messages/` | English/Japanese labels, explanations and action text |
| `knowledge/schemas/` | Local validation contracts |

Upstream files are never edited by curated data. Curated records reference the
pinned upstream snapshot and add pqc-scan-specific knowledge. Importing the whole
Registry does not imply detection, assessment or deployment support for every entry.

### Manifest

| Field | Contract |
| --- | --- |
| `schema_version` | Integer `1` |
| `data_version` | Three-component KB release version; initially `0.6.0` |
| `assessment_catalog_version` | Required canonical three-component numeric assessment-data edition; initially `2.0.0` |
| `reference_date` | UTC date used only when a query has no explicit evaluation time |
| `required_capabilities` | Unique, sorted engine capability IDs |
| `files` | Sorted entries with `path`, `sha256` and `role` |
| `upstream` | Publisher, repository, exact commit, original URLs and data/schema references |
| `generated_rules` | Digest of the corresponding generated default rules |

### Loading sequence

1. Select the explicitly requested local package, or the bundled package.
2. Read the declared regular files within the limits in Appendix A.
3. Check hashes, schema compatibility, record types, references, conditions and conflicts.
4. Build indices from verified records and publish one immutable snapshot.
5. Pass that snapshot to all consumers. Do not reopen package files during the run.

Reject invalid packages before scanning. Failed or interrupted loading must not
publish a partial snapshot. There is no network lookup, mutable global selection
or silent fallback from a requested external KB to bundled data.

Paths are normalized and package-relative. Absolute paths, `..`, links, duplicate
paths, unknown roles and missing files are rejected. Native directory access uses
cap-std/cap-fs-ext 4.0.3, checks each internal path without following links, accepts
regular files only and bounds reads. Unix opens are nonblocking. Portable filename
rules reject devices, streams and ambiguous Windows spellings. The caller-selected
root is the explicit filesystem authority.

Validation uses supported schemas embedded in the executable. Supplied schemas
must match those contracts: documentation annotations may differ, but properties,
enums, references, constraints and combinators are significant. Unknown schema
programs and remote references are not executed. YAML aliases, tags, duplicate
keys and unknown typed fields are rejected. Shape checks do not replace semantic
or source checks.

The package digest is SHA-256 over a versioned, length-framed sequence containing
manifest bytes and sorted listed paths with their actual content hashes. The
manifest does not contain its own digest. Original source-byte hashes are retained
separately; parsing and serializing a document is not raw-byte preservation.

## 3. Records and references

The [record schema](../../../knowledge/schemas/records-v1.schema.json) defines the
exact file representation; `pqc_scan_knowledge::Body` is its Rust counterpart.
A record is one unit of knowledge. Each YAML record has shared fields and a
`body` containing one knowledge category.
Nullable fields required by the schema remain present even when no value applies.

| Shared field | Meaning |
| --- | --- |
| `id` | Immutable, namespace-qualified ID |
| `verification` | `draft`, `verified` or `rejected` |
| `reviewed_by`, `reviewed_at` | Independent confirmation tied to the reviewed revision; required for verified knowledge |
| `evidence` | `source_ref`, exact `locator` and a scoped explanation in `scope` |
| `valid_from`, `valid_until` | Applicability dates, separate from retrieval/review dates |
| `supersedes` | Replaced records; Git retains their history |
| `body` | Category-specific data, selected by `kind` |

| Category (`body.kind`) | Main fields | Responsibility |
| --- | --- | --- |
| `algorithm` | `name`, `family_ref`, `upstream`, `unmapped_reason`, `legacy`, `components` | Identity and existing-output mapping |
| `detection` | `channel`, `adapter`, `language`, `key`, `target_ref`, `values`, `rule`, optional `message_ref` | Recognized syntax/identifier to knowledge mapping |
| `assessment` | `subject_ref`, `property`, `value`, `when` | One conditional fact, not an overall safety verdict |
| `capability` | `subject`, `operation`, `algorithm_ref`, `when`, `support`, `requirements` | Documented support: `supported`, `unsupported` or `unknown` |
| `migration` | `from_ref`, `use_case`, `candidate_refs`, `requirements`, `constraints`, `action_ref`, `when` | Purpose-specific alternatives and required work |
| `source` | `publisher`, `document`, `edition`, `publication_status`, `uri`, `retrieved_at`, `sha256`, `license`, `authority` | Source identity, edition and basis |
| `message` | `action_id`, `language`, `fields`, `steps`, `references` | Human-facing text |
| `recommendation` | `match_field`, `match_value`, `when`, `order`, `terminal`, `action_ref` | Local finding-advice selection |

Only `verified` records enter formal queries. Draft/rejected records remain
inspectable for authoring but cannot supply fallback facts. A verified description
of a draft or obsolete standard does not make that standard final or approved.

IDs such as `alg:`, `family:`, `curve:`, `construction:`, `det:`, `claim:`, `cap:`,
`migration:`, `src:` and `action:` identify typed records. Display spelling and
array offsets are not IDs. References must resolve to the expected kind; cycles
are rejected. Withdrawn IDs are not reused for a different meaning.

Source `authority` distinguishes `primary`, `local_policy`,
`implementation_evidence` and `synthetic_fixture`. Scientific/standards claims need
an appropriate primary source; implementation conventions and local policy must
be labeled as such. AI guesses and synthetic test data do not establish formal
facts. Reviewer names and hashes support traceability, not publisher/reviewer
authentication.

## 4. Algorithms and shared identification

Algorithm, family, curve and construction records share `body.kind: algorithm`;
the ID prefix distinguishes their identity types. `family_ref` connects a concrete
scheme to its family. `components` describes a construction with role-tagged
algorithm references and optional bounded parameters, defaulting to empty. Component depth is at most
8, and components reuse the same assessor as standalone algorithms.

An `upstream` reference contains `snapshot_sha256`, `family`, `pattern` and `curve`.
It identifies a pinned Registry entry without inventing a CycloneDX algorithm ID.
A local unmapped identity needs `unmapped_reason` and evidence. Store Registry
patterns as data; never execute their naming grammar as a detector regex or expand
placeholders into unlimited concrete algorithms.

`legacy` holds the normalized `namespace`, `identifier`, `purpose` and `parameters`
needed by existing outputs. KB internal IDs do not replace existing asset-ID inputs.
Canonical `(namespace, identifier)` pairs are indexed directly. `identity.v1`
bindings add aliases, OIDs and other external identifiers; a new canonical name
does not need a duplicate alias row.

An alias cannot contradict an active canonical identity. Ambiguous mappings return
unknown. Keep unknown-purpose RSA/EC references ambiguous. Pure/prehash, draft/final
and standalone/hybrid constructions retain distinct identities. Supplied parameters
cannot silently overwrite contradictory identity defaults.

All consumers share the same named-curve descriptor and conditional `field_bits`
fact. Curve OID/form must agree with the pinned upstream entry. Parameter rules
request `interpret_named_curve`; consumers do not maintain separate `curve.<oid>`
width tables.

## 5. Detection and normalization

A detection descriptor tells an existing Rust adapter how to recognize an API,
type, configuration value, dependency, public-object attribute or saved protocol
identifier. `key` is namespace-qualified; `values` has a bounded adapter-specific
vocabulary. The adapter, not the record, defines parsing and state transitions.
Unsupported capabilities are rejected instead of falling back to weaker analysis.

Source normalizers use `target_ref` for identity and only add allowed public
parameter bindings or selector/parameter permissions. They do not redefine the
canonical name, namespace or purpose. A typed canonical target can use the shared
identity index when no explicit source projection exists. Existing explicit
projections still need a match. Language-specific mappings cannot be used without
the matching language context. Knowing an identity does not authorize interpreting
unknown parameters. Raw lexical recognition retains its own explicit vocabulary.

New registrations must survive detection, observation normalization, assessment
and presentation. No downstream per-algorithm Rust allowlist may silently drop
them. Recognition remains a reference unless stronger existing evidence establishes
actual use. Java syntactic matching, including `javax.crypto.KEM.getInstance`, does
not prove a fully resolved library symbol.

### Example: adding an API name

For a new API with an already-supported argument shape:

1. Add a detection descriptor that names the API and points to an algorithm record.
2. The existing parser extracts the call and its public algorithm argument.
3. Normalization resolves that argument through the shared identity mapping.
4. Assessment reads applicable facts and conditions from the same snapshot.
5. Reporting uses the result and its paired message/source references.

The update changes data. It does not add syntax handling, grant runtime-support
assurance or relax argument masking.

### Default rules and custom rules

The KB owns default rule definitions and messages. Generated legacy YAML remains
a compatibility artifact, not an independently edited source. `generated_rules`
hashes sorted deserialized `Rule` values encoded with Rust's JSON serializer,
independently of YAML formatting. Export rejects a mismatched digest. `kb info`
shows expected/compiled values; `refresh-manifest --binary` refreshes the derived
digest without promoting record verification.

Keep existing `Rule` and custom YAML interfaces. Specialized analysis requires the
actual rule's ID, kind, scope and pattern to match its admitted descriptor. The
same ID alone grants no privilege or same-ID translation. An exact descriptor can
select a finite handler independently of its external rule ID; internal dispatch
aliases cannot authorize custom changes. Additional registrations reuse parsed
trees and share existing match/byte budgets. A rule's explicit target participates
in normalization only under the same exact binding, language and date checks.

## 6. Assessment, conditions and unknowns

Assessment facts describe separate axes: purpose, construction, quantum exposure,
classical concerns, standards status, parameters, public encoding constraints and
ideal attack-model parameters. A single `safe` flag cannot replace these axes.
Rust retains comparison, decision precedence and aggregation.

`when` is a conjunction of typed comparisons. Alternatives are separate records.
Use exact `equal`/`not_equal`, inclusive `integer_range` and ecosystem-aware
`version_range`. Record-level dates control applicability. Assessment conditions
cannot execute regex or code. Versions are not compared lexically. An unresolved
dependency range does not establish an installed version.

| Condition result | Query behavior |
| --- | --- |
| Satisfied | Apply the verified fact |
| False | Not applicable |
| Missing or contradictory premise | Unknown; return a bounded reason |

Reject conflicting verified facts with overlapping applicability before publication.
There is no last-writer-wins or automatic publisher preference. Equal lookup keys
are permitted only in disjoint record-date intervals. An evaluation uses its
explicit time; otherwise it uses the package reference date, never an implicit
current clock.

A conditionally applicable concern with unknown premises blocks Pass. Preserve
known parameters and independent quantum/classical risks. An absent optional
concern category is not itself a conditional concern, and absence of an enumerated
concern is not proof of safety.

`classical_standard` describes a published classical specification, not present
approval, conformance, implementation validation or recommendation. Scoped
`standards_restrictions` are separate from that category and from scientific
weaknesses. For example, the DSA restriction in FIPS 186-5 Section 4 must not be
replaced by an unrestricted historical category or a project-compliance verdict.
Unknown applicability does not assert a violation.

A `draft` algorithm category and a source document's publication status are
separate; a CRYSTALS submission is not thereby an IETF draft. Obsolete TLS draft
groups stay distinct from FIPS ML-KEM groups. Ideal oracle search/collision
exponents are model interpretations, not operational security-bit estimates.
`unverified_combiner_no_resistance_inference` means that recognized components do
not prove a combiner implementation, composition proof, runtime or deployment.
Registry membership and concatenation syntax do not prove whole-construction
quantum resistance.

Public `AlgorithmAssessment` remains constructible without new required fields.
Internal reserved concern prefixes cannot be forged by curated values. Accessors
and v2 JSON separate classical concerns, `standards_restrictions` and
`knowledge_uncertainty`; historical v1 schemas stay unchanged.

## 7. Capabilities, migration and recommendations

Here, a library/protocol capability means documented cryptographic support; an
engine capability means a data feature the executable can interpret. These are
different from each other. A capability states documented support for an operation and algorithm under
specific version/provider/OS/build conditions. It does not observe installation,
validate an implementation or prove TLS, JOSE, PKI or peer support. Exact numeric
version text, unresolved constraints and missing declarations remain distinct.

Migration is indexed by source identity/family and use case. Keep applicability
for audit, bound candidate counts, and merge repeated candidates' requirements,
steps and sources. Unknown overlapping conditions cannot silently discard a
possible requirement or yield readiness.

Candidates require a known classical use case. Unknown-purpose RSA does not select
a signature replacement. RSA signatures may have ML-DSA/SLH-DSA proposals while
support prerequisites remain unknown. The initial catalog does not replace an
already-PQC ML-DSA signature or AES encryption. Do not interchange signature/KEM
uses or invent PQC JOSE IDs.

V1 context support claims retain their selected family scope. A configured path
covers that family, or a concrete identity with verified ancestry, not every
alternative later added to the KB. Without configuration, known v1 booleans cover
only the existing v1 family vocabulary. Other candidates keep unknown prerequisites.
The context-v1 input vocabulary remains closed; no context-v2 format is added.

`requirements` describe support premises. `constraints` and ordered action steps
retain mandatory pre-deployment checks, including implementation validation; do not
invent a context-v1 support boolean for that work. Unknown new requirements block
readiness. The migration form gets choices and concrete child parameter names from
the session snapshot. Unknown conditions produce no offers; an empty catalog does
not use legacy frontend choices. Families not representable in v1, such as SLH-DSA,
are not offered for a v1 write; v2 assessment can report data-backed candidates.

Recommendation records select local advice from finite finding/language fields,
typed conditions, bounded `order`, `terminal` and optional `action_ref`. Unknown
premises cannot trigger an action or terminal stop. The recommendation-only
`version_baseline` condition compares a declaration with one referenced capability
minimum using `before` or `at_least`. It cannot recursively derive assessment or
capability facts. Exact complementary field/reference/comparison conditions are
disjoint; unrelated references are not assumed equivalent.

## 8. Runtime API and output compatibility

`pqc_scan_knowledge` depends on no core, detector or report crate. It provides an
immutable `KnowledgeSnapshot` and identification, detection, assessment,
capability, migration and provenance queries. Results distinguish known, unknown
and not applicable. Algorithms/APIs remain data, not one Rust enum variant each.

Existing function signatures remain available as bundled-snapshot wrappers.
Explicit functions take `&KnowledgeSnapshot` or `Arc<KnowledgeSnapshot>`. Pipeline
workers, detector contexts, normalization, assessment and writers share that same
handle. There are no thread-local/global mutable selectors, accidental bundled
lookups during external-KB runs or allocations leaked to satisfy static lifetimes.
Serve captures the selected snapshot per job; later jobs may select another.

`--kb-dir` selects a complete local KB; `--rules-dir` retains the matcher contract.
Detection updates supply matching generated rules. Record a custom rule set's
actual digest separately from the generated-default digest. Bundled calls are
independent of the working directory.

<a id="assessment-version-contract-decision"></a>
### Assessment output contract

KB evaluations produce v2 output. Keep v1 input readers and historical result
schemas. Existing scan, inventory, SARIF and CBOM contracts remain unchanged.
Assessment-v1's fixed catalog/profile labels are not reused for changed meanings;
consumers of assessment output must update to v2.

Normal CLI evaluation and unversioned Rust entry points use the bundled snapshot
and v2 envelopes while keeping Rust signatures. An explicit request for a retired
v1 catalog/profile fails with a migration diagnostic, not a silently substituted
v2 response. A writer promising v1 rejects v2; use the explicitly named v2 writer.

`manifest.assessment_catalog_version` is separate from data/schema versions and
code-owned model/policy versions. V2 `catalog_version`, `knowledge.catalog_version`,
saved decisions and receipts carry the selected data edition; the catalog ID is
fixed by the supported model. A data edition may change assessment/candidate IDs,
not input/target/asset identity. New data editions do not need a rebuild; an
incompatible model or capability needs code/schema support.

### Saved input and reassessment

`SavedEvidence::from_bytes_with_knowledge` and `read_with_knowledge` bind v1 saved
input to a snapshot and evaluation instant. `evaluate_with_knowledge` produces
`migration.assessment.v2.json`, with `cryptographic-knowledge/2.0.0` and
`migration-decision-v2/2.0.0` for the initial editions. Rust retains decision order.
Validation recomputes against the exact snapshot, date and context; plausible
references in another report are insufficient.

Default saved-input wrappers retain only the already-bounded original input bytes
in a private buffer; Debug prints byte count only. Reassessment uses those same
hashed bytes without rereading files or choosing a newer KB. Explicit date readers
keep that date. Session previews can use their supplied snapshot at collection
time without a bundled-KB metadata preflight. Target IDs retain input/occurrence
identity; v2 candidate/decision IDs additionally bind the KB digest.

## 9. Messages and report provenance

Messages share facts rather than copying thresholds or version ranges into each
language. Index them by `(action_id, language)` and disjoint date intervals.
`ScanDocument` privately retains the selected snapshot. Rule translation requires
the captured matcher and original authored copy; caller-owned custom copy stays
unchanged. Missing/unverified translations show the original text as unregistered,
not a legacy same-ID translation. Advice translations follow the selected English
payload; ambiguous locale identity remains unknown.

English action messages provide public action fields. `output_id` preserves the
external identity and `action_id` selects the paired variant. Optional examples
use only `example.language`, `example.before` and `example.after`. Candidate
translations retain canonical machine steps; unavailable/ambiguous translations
fall back. Both Markdown and HTML expose required checks. Scoped `status.<code>`
descriptions stay bound to the captured snapshot/date.

`message-capability.v1` permits direct `library.version` boundary references such
as `{{kb:cap:node-keygen-ml-dsa-44#version_min}}` and
`{{kb:cap:node-keygen-ml-kem-768#version_max_exclusive}}`, not expressions. The
capability must have exactly one such range and pass admission/reference/date
checks. A displayed upper review boundary is not a removal/deprecation date and
does not prove runtime/provider/OS/build support. Missing/expired facts suppress
the affected message, not an independent known concern. Rendering returns consulted
IDs; authored bytes remain the digest/diff authority, including direct references.
This facility requires an engine capability declaration, not a detection adapter,
and does not alter output schemas or v1 input formats. Bounds are in Appendix A.

`scan.knowledge.v1.json` records KB data/schema/catalog/policy versions, content
and upstream hashes, actual rule digest, evaluation reference time, consulted
knowledge/source IDs and hashes of published output files. Consulted does not mean
every inspected claim applied. Capture hashes from the exact bytes given to the
safe publisher; do not reopen mutable output paths. Exclude the sidecar itself and
stale unrequested files. This does not prevent another process modifying files
after publication or authenticate the collector.

For `assess --kb-dir`, the receipt describes the current evaluator and outputs.
The rule digest is null when saved v1 input lacks it. Do not invent collection-time
KB/rule provenance or silently replace an unavailable requested older KB with the
current one. Collection knowledge and reassessment knowledge remain distinct.

## 10. Source privacy

The KB cannot authorize output of raw arguments, private key bodies or unknown
scanned strings. Registered argument spans feed the existing bounded privacy
analysis in C/C++, PHP, C#, Python, JavaScript/TypeScript and Rust. Malformed shapes
and unresolved nested values remain conservatively protected.

An existing parser role can mark exact public-selector literals with a resolved
algorithm ID for temporary transfer between detectors. These ranges are not new
wire fields. Lexical observations within them remain lexical references. The same
word in payload/key arguments stays opaque. Reassignment, header conflicts or an
unknown API role cannot authorize disclosure; full masking remains independent.
Plain payload-free generation/import syntax keeps existing finding-ID inputs;
opaque arguments use protected display data.

Selective display can reuse only a language-qualified existing global call shape,
or an exact admitted PHP public-key static import role. The latter exposes only
positional slot 0; extra and unmapped named arguments stay protected. The helper's
final boolean must affect the decision. Leaf names, foreign namespaces and C case
variants cannot borrow a shape. Unreviewed layouts retain masking while nearby
ordinary statements remain readable. None of these permissions proves support.

## 11. Knowledge maintenance

Updates are explicit, reviewed Git changes. Pin upstream/source editions, raw
bytes, hashes, exact clauses, publication status, retrieval date and redistribution
terms. Review errata and supersession. Separate quoted facts, interpretation and
local policy. Independent confirmation is needed before `verified`; copying old
advice or acquiring a source alone is insufficient.

Validate schema, references, capabilities, overlap/conflicts and generated-rule
consistency before publishing. Preserve withdrawn/replaced IDs and Git history.
AI can collect and structure candidates or prepare an update PR, but cannot
self-approve, register guesses, auto-merge or update a running scan. Semantic diff
and provenance include factual dependencies used by messages and recommendations.

## Appendix A. Resource limits

These limits apply in addition to stricter existing scanner limits. Changing a
limit is an explicit contract change. Composite/conditional traversal is bounded
separately and cycles are rejected.

| Resource | Limit |
| --- | --- |
| One data/schema file | 4 MiB |
| Runtime package | 32 MiB; source PDFs/acquisition evidence are outside it |
| Records | 100,000 |
| YAML/JSON nesting | 256 levels |
| Scalar | 64 KiB |
| Compiled regex | 1 MiB |
| Construction component depth | 8 |
| Source-facts rule registrations | 128 per package, including drafts; shared parse/match/byte budgets |
| Public-reference classifiers | 128 admitted descriptors and 16 fact names |
| Display-text records | 128 per package, including dated editions; reject before scanning |
| Message substitutions | 8 per text, 128 per record; rendered text at most 4 KiB |

## Appendix B. Finite source-adapter vocabulary

The namespaces below select existing parser behavior. They cannot add arbitrary
syntax/state machines or prove execution, installation or successful negotiation.

| Area | Lookup namespaces / fields | Fixed behavior and restrictions |
| --- | --- | --- |
| Node | `source.node.module:*`, `api:*`, `type:*`, `key_property:*`, `factory_selector`; `source.node.receiver` | Existing `keypair`, `signer_factory`, `reference` and sign/verify roles; keypair/factory selector at argument 0 only; JS/TS share mappings, matcher scope still gates analysis; unresolved nested options stay protected |
| Rust | `source.rust.crate`, `type`, `generation`, `receiver`, `tls_type`, `tls_method` | Existing tuple-keypair analysis; receiver position 0 or 1; bounded wildcard/local binding; no crate loading, dependency resolution or TLS negotiation |
| C# | `source.csharp.class`, `prefix`, `parameter`, `parameter_family`, `generation_parameters`, `component`, `operation`, `factory`, `init`, `constructor_selector`, `crypto_operation` | Exact classes precede bounded longest prefixes; existing roles/targets and three rule families; factory key is role/family/method; PQC requires explicit family; only classical/construction rows permit family wildcard and only construction references permit method wildcard; none vs argument-0 selector and its necessity are explicit; encoded keys are not parameters; family references replace prefix guesses |
| PHP | `source.php.class`, `static`, `compat`, `function`, `key_type`, `agreement_type`, `member`, `xml_method`, `guard_type`, `opaque_static` | Existing classes/roles/rule families; bounded argument indices/named labels; generation pair positions have explicit roles; output writes invalidate old values; incomplete outputs are invalid; unknown signature provenance never defaults to RSA |
| JOSE | `source.jose.module`, `method`, `algorithm`, `options` | Existing three-argument signing/options shape, unique properties, matching header override and stable namespaces; module/method/three option-header keys are data; relative pure wrappers share the root snapshot and trace, with lexical bindings local to each file; JWA validity, accepted selectors and runtime support stay separate |
| Ruby | `source.ruby.namespace`, `class`, `constructor` | Existing one-argument cipher selection and conservative namespace/mutation analysis; method spelling is data |
| Python | `source.python.alias_module` | Exact import module; qualified descendants require an explicit flag and dot boundary; existing binding checks apply |
| C/C++ | `source.c.selector`, `source.c.constructor`, `source.c.operation`, `operation_target`, `output`, `transfer`; `source.c.rule:<canonical-name>` | Separate literal/constant selectors and raw-key sets; existing constructors, argument/result roles, write barriers and key/context transfers; route only to an existing validated rule group |
| Configuration | `source.configuration` | Admitted provider/property/group literals and complete bounded colon lists; reference does not establish availability/negotiation |
| Public API labels | `source.display_api` | Public callee spelling only, never raw arguments |
| Library references | `source.library` | Opaque project labels/markers, not version/capability/algorithm facts; new references need no Rust enum variant; owned labels support ambiguity checks and target-mismatch clearing |

### Literal Go imports

A regex descriptor may select `values.selector: go_import`. Parse actual import
literals once per file, then match the admitted regex against the whole path.
Comments, ordinary strings and non-Go files are not import evidence. There is no
cryptographic package-name table. Reject unknown selectors; custom unregistered
rules retain generic regex behavior. Require both `go-import.v1` and `regex.v1` so
an older executable cannot silently treat this as generic regex.

### PHP reference-only key generation

`php-reference-only-keygen.v1` permits a Compat descriptor with only
`operation: keygen`. It identifies the call/algorithm without propagating key type
through numeric/named destructuring or indexing unless both pair roles exist.
Compat `signingKey`/`verificationKey` arrays do not add associative-array tracking.
Documented numeric extension pairs retain full roles; partial/unknown roles are
invalid. Older executables reject this capability. Extension and Compat names and
return shapes need separate evidence, not inference from similar names.

## Appendix C. Public objects and saved protocols

`public-der.v1` maps `der.public_key:<oid>`, `der.signature:<oid>` and
`der.curve:<oid>` to admitted identities. Shape strategies are limited to RSA
positive integers, DSA integers/parameters, EC point shape and fixed raw octets.
Explicit bounded parameter rules cannot install a new ASN.1 decoder. Length/curve
size constraints are conditional facts; missing knowledge means incomplete, not
validity of a key/signature or trust in a certificate.

Retrieve owned curve names at projection; do not leak strings into the legacy
`Option<&'static str>` field. Missing integer parameters follow the selected
`dsa_sequence` strategy and observed parameter kind, not a display-name override.
Reuse the existing ASN.1 parser. Signature descriptors can use `legacy_scope: oid`
for existing/custom composite matcher input without asserting security/support.

`saved-protocol.v1` uses `tls.version`, `tls.cipher_suite`, `tls.group`, `ssh.kex`,
`ssh.host_signature` and `ssh.marker`. Registry name and numeric ID must agree;
a known name cannot validate another ID. Unknown entries never raise saved
assurance/resistance. Existing version-specific wire checks remain in the parser.
Reassessment performs no handshake or network access.

## Appendix D. Local policy and display capabilities

| Capability / descriptor | Contract |
| --- | --- |
| `advice.flag:*` | Classify finite finding fields or declared dependency names by equality/prefix/contains, explicit case handling and optional ecosystem exclusion; not runtime support or source-reading instructions; missing operands remain unknown; overlap checks include equality/inequality contradictions |
| `hybrid-monitor.v1` / `negotiated_hybrid_monitor` | Local boolean consulted only after parameter, concern/unknown, exact role, verified-session assurance and known-use checks; missing/false/draft/expired/unknown cannot authorize Monitor; unverified combiners retain unknown exposure; old status tokens stay only in frozen v1 validation |
| `report-equivalence.v1` / `equivalence_group` | Group human presentation only when captured category/description/hint match exactly; preserve evidence, location, risk and missing/redacted boundaries; no sharing across snapshots/custom copy; machine records/IDs stay separate |
| `display-text.v1` with `lookup.v1` | `display.token:<ASCII-UPPERCASE-TOKEN>` has one `spelling`; `display.shape:tls_suite` has no values; no language/target/rule/message references; presentation policy, not identity/safety; the same snapshot feeds AST prefilters and core token membership; token additions cannot downgrade live API requests; syntax, shadowing, exact spans, bounded TLS grammar and privacy remain Rust |

## Appendix E. Protocol identity and source projections

`probe-identity.v1` adds `lookup.v1` descriptors keyed by
`probe.identity:ssh.kex:<name>` or `probe.identity:ssh.host_signature:<name>`.
They contain only the existing public provenance vocabulary and a bounded HTTPS
reference. The canonical `saved-protocol.v1` binding owns identity. Construction
comes from the shared conditional `construction` assessment, not another named
probe table. Missing/conditional/contradictory construction stays unknown;
`classical_public_key` projects to the existing wire word `classical`. TLS group
classification and exact registry-name agreement use the same saved-protocol
descriptor. None of these descriptions authorizes a handshake or raises assurance.

`source-provenance.v1` adds bounded `lookup.v1` descriptors with channel
`source_reference`, no language/target/rule/message, and exactly `edition`,
`clause`, `uri` and `scope_limit`. `provenance.source:<legacy-id>` supplies current
selected saved-evaluation provenance. `provenance.legacy_source:<legacy-id>` is
frozen public API text backed by implementation evidence, not scientific admission;
it is never an implicit fallback for current evaluation. Current source/probe
descriptions require primary or explicitly synthetic-fixture authority. Each of
the three prefixes (`probe.identity:`, `provenance.source:`, and
`provenance.legacy_source:`) is limited to 128 records, including drafts. Local model IDs
LOCAL026/F12/F13/F14 are reserved, remain code-owned and require no bundled lookup.

Legacy public static-returning APIs borrow the immutable bundled snapshot. New
explicit APIs borrow or retain the supplied snapshot without leaking allocations.
Selected SSH observation views serialize the unchanged v1 fields; TLS captures
the same snapshot for group and public certificate interpretation. Live
`probe tls --kb-dir` and `probe ssh --kb-dir` publish a standard knowledge receipt with actual
writer-captured redacted bytes and no invented rule/policy provenance. The fixed
SSH-KEX implementation remains a concrete supported-profile contract.
