# Cryptographic knowledge authoring

This directory contains the single authored KB package. The initial seed contains 3,217 independently admitted records in 102 declared files.
The 2026-12-03 remediation adds 13 admitted source/detection records and updates
the Ruby rule adapter: that remediation produced 3,230 records in 106 declared files.
Release closure adds 41 independently admitted objects (two implementation-source
identities, 17 frozen API source projections, four current source projections,
16 SSH provenance/link descriptors and two shared construction facts). The current
candidate has 3,271 records in 110 declared files. Historical source projections
are implementation compatibility evidence, not current scientific admission.
Exact content approvals, deferred-reference closure, retirement originals and
retained primary sources are recorded in task088. Structural and publication
validation, final regressions and both independent implementation/test reviews
pass. See [task088 results](../tasks/088/RESULTS.md) for the completed acceptance
criteria and the limits of the recorded accuracy evidence. Release publication
is a separate operation.

## Package boundaries

- `manifest.json` selects exact file bytes, the upstream commit, data/schema and
  assessment catalog editions, required capabilities and generated-rule digest.
- `upstream/cyclonedx/<commit>/` retains original registry/schema/license bytes.
  Curated updates never edit those files.
- `curated/` contains algorithm crosswalks, detection descriptors, assessment
  claims, capability conditions, migration candidates, local advice, display
  messages and source metadata. Directory names are editorial organization;
  each record's closed `body.kind` determines its schema.
- `schemas/` describes the supported data model. Runtime validation uses the
  model compiled into the binary; supplied schemas cannot replace that validator.

The loader captures and checks a complete package before use. Queries and report
projection reuse that immutable snapshot without network access or file reloads.
The README is authoring documentation and is excluded from the semantic manifest.

## Prepare a change

1. Identify the affected existing IDs, source consumers and expected behavior.
   Record corrections or retirement reasons rather than erasing historical facts.
2. Capture the primary document edition, exact URI, publication status, section,
   retrieval date, content SHA-256 and applicable usage terms. Keep the relevant
   acquisition evidence with the task. A baseline implementation is extraction
   evidence, not independent scientific or compatibility verification.
3. Add draft records and explicit references. Separate observed names, API
   availability, provider/build conditions, runtime installation, selected
   parameters and negotiated behavior. An absent declaration proves none of these.
4. Check the primary statement and its scope, including errata, dates, operation
   and version boundaries. Separate factual statements from local advisory policy.
   AI may propose or structure data; its own assertion does not admit a record.
5. Obtain the applicable independent review, then record its identity/date and
   the verified disposition. Unresolved facts remain draft or rejected and are
   unavailable to formal queries. Preserve the review and original evidence.
6. Refresh the manifest and run the selected binary's structural validation:

   ```sh
   python3 scripts/knowledge.py refresh-manifest knowledge
   pqc-scan kb validate knowledge
   pqc-scan kb info --kb-dir knowledge
   ```

7. For an admitted package, generate its compatibility rules with
   `kb export-rules --kb-dir <package> --out-dir <rules>`. Follow the CLI's
   generated-rule digest checks; do not independently edit generated definitions.
8. Compare packages with `scripts/knowledge.py diff <before> <after>` and
   `pqc-scan kb diff <before> <after>`. The former compares declared bytes; the
   latter reports semantic records and direct references. Neither is approval or
   a complete behavioral-impact analysis.
9. Run affected positive/negative, unknown, conflict, same-executable data-update
   and regression checks. Apply the repository's final-source and review gates.
   An initial release also needs complete baseline dispositions, source-backed
   corpus checks, paired reports and real browser evidence.
10. Only prepare a distributable package after `kb validate --publishable`
    succeeds. Packaging also binds the supplied binary's embedded package hash
    to the captured package. Do not bypass the gate by changing verification flags.

Upstream acquisition is explicit. `scripts/knowledge.py pin-cyclonedx knowledge
--commit <40-hex-commit>` creates a new immutable intake and does not select it or
promote knowledge. Review registry differences and affected curated crosswalks
before changing the manifest. Automatic fetch, merge and approval are outside
the v0.6 maintenance procedure.

## Conditions and presentation

Typed equality, inequality, numeric/version ranges and record dates have bounded
semantics. Missing premises remain unknown, including inequality; missing is not
evidence for a negative claim. Numeric declarations, unresolved constraints and
missing hints are distinct and do not establish installed runtime support.

Dated standardization status is separate from a version-scoped API description.
Coverage intervals follow the cited edition, not an invented earliest algorithm
publication date. When a source prints only a publication month, a conservative
interval starts on the first UTC day after that month. An unknown transition day
can leave an explicit historical gap; the status in that gap is unknown. FIPS
final status is not applied before its published effective day. A missing status
does not erase separately known component/risk facts or attest approval for use.

Finding advice uses explicit structured anchors, order, typed conditions and an
admitted action message. Terminal rules cannot overlap at the same order; unknown
conditions and unavailable action messages cannot stop later advice. Public
reference flags use finite equality/prefix/contains classifiers over already
recorded fields; they do not read source files or discover deployed libraries.

Message `action_id` binds EN/JA variants. `output_id` on advice messages preserves
the external action ID. Missing or unverified locales use the original-text
fallback rather than an unrelated legacy translation. `status.<code>` messages
provide scoped security/standards descriptions for migration reports without
changing their canonical machine fields. Conditions and safety facts belong in
claims/capabilities, not separately maintained English and Japanese prose.

Version prose can reference a capability boundary with
`{{kb:cap:<id>#version_min}}` or `{{kb:cap:<id>#version_max_exclusive}}`.
The corresponding `backend_version_min` and `backend_version_max_exclusive`
properties format the single `backend.version` range where one is present.
The package must declare `message-capability.v1`. References must resolve to a
capability with one matching library/backend version range. No expressions, code, nested
substitutions or arbitrary fields are evaluated. There are at most eight
substitutions per text and 128 per message. Identity/priority fields cannot
contain substitutions. Expired or unverified facts make the rendered message
unavailable; reports do not display unresolved placeholders. Receipts retain
factual dependencies and `kb diff` reports their direct message impact.

Rendering a catalog boundary does not apply its deployment conditions or prove
installed support. Keep provider/build/operation qualifications explicit in the
paired copy. A maximum applicability bound is not necessarily a deprecation date.
Node crypto/WebCrypto and OpenJDK key-generation boundaries are independently
admitted, along with the remaining254 library capability records. Admission
confirms the cited, bounded descriptions; deployment support still depends on
provider, build, operation and environment conditions. Future unadmitted API and advisory
records remain excluded from formal queries.

Advisory `recommendation.when` can use `version_baseline` with `field`,
`capability_ref` and `comparison` (`before` or `at_least`). Declare
`version-baseline.v1`. This compares a numeric declaration to the same single
`library.version` minimum used by the message reference. It does not evaluate or
prove the capability's provider/build/operation conditions. Missing, expired,
unverified or nonnumeric inputs remain unknown. The operator is restricted to
recommendations; it cannot recursively derive capability or safety facts.
Receipts and semantic diffs include these direct dependencies. Complementary
comparisons of one field against one reference are disjoint; different references
do not automatically resolve overlapping advice.

See the adopted [data contract](../docs/roadmap/v0.6/KB-DESIGN.md) and
[roadmap](../docs/roadmap/v0.6/ROADMAP.md) for the full compatibility and release
criteria. Completion requires usable admitted seed data and removal of superseded
authored knowledge tables, in addition to the loader and API.


Function-definition and conditional-macro spellings use bounded `lookup.v1`
descriptors under `source.c.definition:` and `source.c.conditional:`, requiring
`source-definitions.v1`. Optional top-level, macro-binding and qualified-scope
constraints restrict the existing parser; they do not implement a preprocessor
or prove library provenance/execution. Native identity projection uses
`inventory.identity:<namespace>:<identifier>` with `inventory-identity.v1`.
These local uncertainty descriptors do not change serialized algorithm attributes
or asset keys. Missing explicit interpretation does not establish parameter or
cryptographic validity. Their consultation is retained in the scan sidecar.

## Remediation guidance contract (v0.6.1)

Remediation uses existing Recommendation, Message, Capability, Migration and
Source records. Public `Body` construction and schema version 1 are unchanged.
A package using any `Message.fields` key beginning `remediation.` must declare
`remediation-guidance.v1`. A binary that does not implement that capability must
reject the package. New binaries continue to read old packages. This contract alone does not admit working examples. The bundled 0.6.1 edition
now includes the six Java/Node references independently reviewed and executed in
[task095](../tasks/095/RESULTS.md), plus the authenticated Go/rustls TLS references
independently admitted in [task096](../tasks/096/RESULTS.md). Assessment catalog/model versions and earlier
record admissions remain unchanged.

| Reserved string key | Contract |
| --- | --- |
| `remediation.kind` | `code`, `configuration` or `strategy` |
| `remediation.prerequisites` | Localized deployment premises |
| `remediation.cautions` | Localized key, migration and interoperability cautions |
| `remediation.validation` | Localized post-change validation instructions |
| `remediation.capability.<operation>` | Exact Capability ID whose `operation` equals the suffix; at most eight |
| `example.language`, `example.before`, `example.after` | Complete literal triplet for one reference pair |

Concrete kinds require prerequisites and validation paragraphs, the complete nonempty
example triplet and explicit operation references. Cautions are optional but must
be nonempty when supplied. A strategy has no example
fields. Paragraphs cannot be JSON arrays/objects. Unknown reserved spellings,
empty fields, partial examples and substitutions in examples, identities or
reference values are rejected. The 32-field, 4,096-byte value, 4 MiB file and
32 MiB package limits still apply. Code/configuration contents are display data;
validation never executes, compiles, fetches dependencies or interprets them.

Explicit references must resolve to reviewed, supported Capabilities and a common
algorithm identity and library/API subject for that recipe variant. Operation
classes cannot mix signature, encryption, KEM or TLS key agreement, and verified
unconditional algorithm-purpose facts reject known contradictions. Unknown
operations/purpose facts do not establish purpose or support; factual review must
check them. Known disjoint provider/version premises are rejected. Each explicitly or textually referenced
Capability needs a current primary Source (synthetic sources are test-only and
cannot pass publishable validation). The algorithm and its evidence, the
Capability evidence and the Message's own sources must be reviewed and date-valid.
Active records are checked at the manifest reference date; historical/future
records are checked at the nearest boundary of their own validity interval.
Rendering rechecks the actual evaluation date and suppresses unavailable advice.
None of these checks proves that the reference code works or that deployment
conditions hold.

Pair EN/JA records by action identity and identical validity intervals and
verification disposition. Keep reserved key presence, kind, operation references,
example bytes/language, output ID, priority and factual template dependencies
(ID and boundary property) identical. Explanatory paragraphs may differ by locale.
The bounded `{{kb:cap:<id>#<property>}}` substitutions also work in the three
paragraphs; declare `message-capability.v1` when using them. Existing bounded
substitution behavior for old messages is unchanged. Direct operation references
alone do not require `message-capability.v1`. `kb diff` includes direct Capability
consumers, and rendered-message consultation includes capabilities, algorithms
and sources for the existing receipt path.

### Occurrence descriptors and scoped declarations

`lookup.v1` Detection keys `source.remediation.<source-key>` require
`remediation-guidance.v1`. A descriptor references an existing current Detection
through `values.binding_ref`; it cannot introduce executable parser code. The
source handler must prove the exact occurrence, language and matcher binding.
Keys may append `:api_call_reference` or `:symbol_reference` for distinct syntax;
configuration keys append the client/server role. Unknown reserved spellings
(including unsupported `remediation.` keys) remain unsupported. Older binaries
that reserved `source.remediation.` reject these descriptors instead of silently
ignoring their meanings.

`signature-reference-context.v1` additionally gates task097's two closed signature
contexts. Python `rule:TS_PY_RSA_USAGE:rsa.generate_private_key` enriches an existing
generation finding only when direct module-level PSS signing uses that same
unmodified key with recognized rsa/padding/hashes imports. Nested scopes, aliases,
wildcards, namespace writes, dynamic builtin access and earlier unknown calls
remain unknown. This enrichment is bounded to512KiB,100,000 nodes and256 calls.
C# `source.csharp.class:System.Security.Cryptography.RSA:api_call_reference:System.Security.Cryptography.RSA.SignData`
requires a direct resolved built-in RSA.Create receiver with an RSA/var declaration
and no intervening invalidation. Guidance reads private origin metadata carried
by the original resolution; it must not repeat lookups against shared detection
fuel. Its nominal legacy detections retain their prior
meaning; key generation/type references alone never establish signature purpose.
Old packages retain the previous bindings, while older engines reject packages
requiring the new capability. Neither context establishes deployment support.

The closed values are `binding_ref`, `kind`, `library`, `package`, `api`,
`api_type`, `operation`, `purpose`, `format`, `directive` and `role`. Fields are
bounded literal identifiers. API/type names and operations are admitted data,
not inferred from arbitrary evidence text or confidence. A type reference does
not supply an unknown member API; a known library/operation may coexist with an
unknown algorithm. Symbol descriptors cannot assert an operation. Configuration
descriptors require the actual bounded directive grammar and correct role,
not just a filename. Includes, templating and ambiguous blocks remain unknown.
`kb diff` includes the direct binding dependency. Consultation traces include
matcher/descriptor/algorithm/source records from the selected snapshot only.

The pipeline carries these finite facts outside Finding and native observation
identity. The `occurrence.*` premises preserve call, configuration, comment,
display/name, dependency, symbol and unknown distinctions. Java/Go nominal matches
without proven API ownership remain unknown. A Java `rule:<matcher-key>:<api>`
descriptor may attach context to an existing finding only when the selected
verified generic matcher still matches the exact rule and the bounded parser
proves the fully qualified call or a supported explicit import. The descriptor supplies API/purpose; the selector
alias supplies the algorithm. Ambiguous root-name declarations, imports, unresolved
supertypes, parse errors and exhausted bounds remain unknown. This does not add
or change a detection. Target deployment conditions can use
`implementation.runtime.*`, never global `runtime.*` hints or declarations. Exact typed source facts can retain
canonical algorithm/family without inventing an operation. No static call proves
execution or raises assurance. Task093 introduced these facts without admitting
working recipes; task095 uses the bounded Java extension described above.

Task096 adds two closed `rule:TS_TLS_RSA_CIPHER_LITERAL:<api>` context variants:
Go `tls.Config.CurvePreferences` and Rust `rustls.aws_lc_rs.kx_groups`. They enrich
existing suite findings only; the TLS1.2 suite is not treated as a TLS1.3 group.
Go requires the same imported standard TLS Config literal and direct dial use.
Rust requires the same explicit aws-lc provider, literal classical group override,
known suite list and direct builder transfer, using qualified std::vec/Arc paths.
Imports, ownership and disjoint top-level function indices are prepared once per
bounded file. Unknown bindings, glob/import conflicts, mutation/aliasing, macros,
attributes, parse errors or exhausted bounds withhold these concrete routes.
Target predicates separately require effective Go tlsmlkem and non-FIPS TLS, or
the pinned rustls provider/backend/features. No scanned code is executed. The owned
fixtures prove trusted TLS1.3 hybrid negotiation and distinct rejection/fallback
outcomes; an offered list alone never proves a deployed negotiated group.

`project.*` premises use the nearest enclosing project for that language. Parsed
dependency assertions are reused once per selected file; bounded runtime parsing
uses the same inspected bytes. Exact numeric declarations, constraints/unresolved
values, missing values and conflicts remain distinct. `package` maps an admitted
source namespace to the ecosystem's canonical package identity (for example
`ml_kem` to `ml-kem`); it does not discover dependencies. Node engines, Rust
rust-version, build targets and library/backend versions are separate declarations,
never installed versions. Only ecosystem-specific exact syntax supplies a version.
Conditional, inherited, malformed, failed, excluded or limited scope cannot borrow
an outer/sibling version. Metadata-only boundary discovery uses held no-follow
handles; unavailable platform support stays unknown.

The new context retains no raw constraints, source arguments or secret values.
It is neither serialized into existing reports/inventory nor accepted from caller
metadata. Runtime extraction is capped at 512 KiB/50,000 values, declaration maps
at 512 names per manifest, directory discovery at 256 entries, ancestor traversal
at 128 levels and the per-scan directory cache at 4,096 entries. Exhausted bounds
preserve unavailable/unresolved state. Configuration is parsed once per file
(512 KiB, 1,024 directives, 16 block levels); occurrence positions are validated
in one pass over the inspected text. These are static context limits, not new
package-manager or configuration-evaluation engines.

Task099's `middleware-reference-context.v1` extends occurrence binding to Apache
virtual hosts, HAProxy frontend/backend options and Envoy downstream/upstream
transport sockets. Existing nginx and OpenSSH contexts retain their roles. Only
bounded literal syntax is recognized; includes, templates, ambiguous overrides,
mixed HAProxy listen roles and unsupported syntax stay unknown. Envoy context
binding supports a conservative block-YAML subset with duplicate-key rejection,
structural source paths and same-line scalars; JSON/flow syntax remains unknown
for source selection even though the independently executed reference is valid
Envoy JSON. Metadata, comments, aliases and multiline strings cannot supply a TLS
role. These parsers do not spend shared detection fuel or read additional files.

Under that capability, a configuration recipe requires positive equalities for
the literal `finding.rule_id`, binding, kind, library, format, directive, role,
operation and purpose. A protocol directive is not an algorithm identity: no
X25519/RSA fact is invented merely to select a configuration example. Legacy
configuration selection retains its earlier algorithm-reference requirement
without this capability. Target group/KEX capabilities and execution receipts
remain mandatory and independent of source facts.

The same gate admits exact portable OpenSSH transition editions such as `10.0p2`
only for `project.library.openssh`, with identical minimum/tested strings.
Numeric declarations and different portable patches remain unresolved rather
than being collapsed into `10.0`. Target support is still an exact capability
condition, not a version range. New packages require the capability so older
engines reject semantics they cannot interpret; existing schema/public structs
and legacy numeric transitions are unchanged.

### Admit, update and retire a reference recipe

1. Capture the exact primary edition and errata, URI/locator, retrieval date,
   publication status, license and raw SHA-256. Use the frozen
   [API matrix](../tasks/091/API-MATRIX.md) and
   [fixture protocol](../tasks/091/VERIFICATION-PROTOCOL.md) as prerequisites,
   not as admission of a working example.
2. Create draft EN/JA Message/Recommendation records, operation-specific
   Capabilities and a fixed repository-owned fixture. Map every displayed byte
   to its fixture region, including imports, initialization and key provisioning.
   Separate variants by stable action/recipe identity; do not reuse an external
   output ID for independently applicable variants.
3. Independently review source facts, operation/algorithm/purpose, API/library
   subject, full provider/backend/OS/build/version conditions, sources, locales
   and fixture correspondence. Acquire fixture dependencies explicitly with
   pinned publisher versions and hashes, separately from scan inputs.
4. Run only allowlisted commands against the reviewed fixed fixtures. Check the
   actual operation, meaningful negatives, unsupported environments and, for
   TLS/SSH, authenticated dedicated negotiation. Compilation or a verified flag
   alone is insufficient. Preserve commands/exits, raw results, environment and
   dependency hashes and code-region bindings. Keep test keys ephemeral and out
   of logs/reports; never execute commands or arbitrary code from KB fields.
5. Record independent admission identity/date, evidence and validity bounds.
   Missing or failing positive operations remain unadmitted. Update both locales,
   and bump the KB data edition (initial remediation edition: `0.6.1`). Guidance
   updates do not change assessment catalog/model versions or schema shape.
6. Refresh the manifest, validate structurally, compare retained old/new packages
   with both diff tools above, and run `pqc-scan kb validate <package> --publishable`.
   Check affected selection, receipt, compatibility and report behavior with one
   unchanged hashed executable and fixed inputs/rules. These commands do not
   approve or publish a package; publication requires a separate request.
7. Retain superseded records, review/fixture evidence and original measurements.
   End the old validity interval and use a new stable record ID with `supersedes`
   for a successor. Retire unsafe examples as concrete guidance; preserve their
   historical evidence. Review dependent references/locales and revalidate the
   complete package so active recipes cannot borrow retired/expired facts.

Within the supported expression/operation contract, these updates need only KB
and fixture changes. New syntax or an incompatible format/model needs a reviewed
implementation change. There is no automatic acquisition, approval or update.

## Source-preserving transitions (task095 revision)

`remediation-transition.v1` gates the new source implementation/provider mappings,
Node WebCrypto context, candidate roles and prospective migration semantics. The
record shape and schema version remain unchanged. Packages declaring it are
rejected by an older engine; new engines still read v1 packages without assigning
them a primary role or a completed upgrade.

Concrete Message records may use these bounded literal keys together:
`remediation.migration.role` (`primary` or `alternative`), `.stage`
(`after_upgrade`), `.version_field` (a scoped `project.runtime.*` or
`project.library.*` prefix), `.minimum_version`, and `.tested_version`.
The final four abbreviated keys share the `remediation.migration` prefix.
Code-free strategy records may carry only `.role`. EN/JA keys and machine values
must agree. A concrete minimum must agree with the required operation capabilities;
the tested version must satisfy their version bounds. These fields join the
literal execution digest. They cannot embed expressions, JSON objects or scanned
values in code. Existing 32-field/4,096-byte and finite condition limits remain.

A prospective recipe evaluates explicit `target.*` premises, separately from
current deployment premises. Known-false future conditions exclude it. Current
declarations retain exact, missing, constrained and conflicting states; only
bounded numeric values enter localized upgrade paragraphs. No declaration attests
installation. A future example always retains an unresolved upgrade/configuration
step, even when its target predicates are satisfied. This does not weaken the v1
rule that a current-environment false premise excludes a current-environment recipe.

The primary Java routes distinguish explicit standard JDK providers and BC;
provider-less/dynamic selection stays unknown. Recognized explicit imports and
inline BC provider objects can contribute context; lambda/declaration shadows,
unresolved inheritance and unsafe imports cannot. Provider object mode does not
attest Security registration. BC artifact version comes from the nearest scoped
package declaration; runtime declarations remain separate. Standard JDK provider
changes needed by different algorithms are explained within the primary route.

Node crypto and Node-owned WebCrypto are separate primary routes. WebCrypto
enriches an existing RSA-PSS key-generation/key-size occurrence, never adds a
detection or treats generation as a detected sign invocation. Browser/global
crypto, namespace mutation, ambiguous/spread/computed/duplicate algorithm keys
remain unknown. Source operations, APIs and purposes remain admitted KB data.
Alternative implementations are explicit code-free actions, not silently promoted
replacement code. Exact executed runtime/backend/distribution editions remain
receipt provenance; documented operation support keeps its admitted finite bounds.

The private ScanDocument guidance binding carries the role/plan with additive
accessors; existing public struct literals remain valid. Full localized action
payloads include the plan, so distinct declarations/roles cannot become the same
shared recommendation by action ID alone. Legacy caller-owned results are not
rematched or assigned a plan. See the [policy](../docs/user/roadmap/v6.1/MIGRATION-POLICY.md).

After the existing ordered/terminal collection, stable role groups put admitted
primary actions/preparations first and alternatives last. Legacy actions retain
their relative order; packages without role metadata retain their complete order.
This does not change terminal evaluation or let a conditional route stop later
guidance. Maven compiler source/release declarations are retained separately as
`project.build.java`, including Java source `1.8` normalized to feature level `8`.
Unsupported release spellings and arbitrary `java.version` properties do not
establish an effective compiler target or running JVM version.

## Recipe selection and execution-receipt admission

Concrete `remediation.kind` messages are candidates, not working-example proof.
Scanner selection requires a current, reviewed `implementation_evidence` Source whose document
is exactly `Remediation execution receipt v1`, describing an independently assessed
execution receipt. `synthetic_fixture` cannot establish execution admission and
remains rejected by publication validation. The Message evidence scope is
`remediation.execution.v1:<recipe_digest>`, with its locator pointing to the exact
receipt/fixture subcase. `recipe_digest` is SHA-256 of the compact JSON string array
containing action_id, remediation.kind, example.language, example.before,
example.after, then the sorted remediation.capability.* key/value pairs. The
existing Source hash binds the actual receipt bytes. Keep the receipt, complete
fixed displayed-code correspondence and positive/negative execution evidence;
never add the binding based on structural validation or a verified flag alone.
The loader/scanner does not execute or independently reproduce a receipt. Synthetic
selection tests use test-only receipt claims and admit no real cryptographic recipe.

Source routing requires explicit positive equalities for occurrence binding/kind,
algorithm, operation, purpose and library, plus API/language or configuration
format/directive/role. Missing identity, comments, names, dependency references and
unknown-purpose RSA cannot select code. Use the selected snapshot's exact message
and direct operation Capability references (maximum eight), with their complete
conditions. Unknown operations fail closed; key generation alone cannot justify
signing, TLS, certificate or JOSE support. Distinct concrete recipe action identities
must have distinct output_id values; EN/JA variants share the same identity.

Known false/conflicting target conditions exclude a concrete candidate. Unknown
target conditions produce conditional only after source match and execution
admission. Project declarations are not aliased to installed runtime/library facts;
project-only conditions still leave deployment unconfirmed. Global RuntimeProfile
hints are never concrete target evidence. Put independent upgrade/assessment
strategy candidates after recipes, with explicit order and disjoint source matches
where necessary. Strategy/conditional/duplicate new actions cannot terminate later
advice; legacy explicit safety stops retain their original semantics. Legacy KB
examples without admission retain strategy copy but lose scanner-selected code.
Caller-supplied legacy actions remain reference material; no bundled rematch occurs.

Task094 adds code-free checks for PHP and the named framework/configuration families
in the adopted v0.6.1 design. Terraform/Helm filename flags route assessment checks
only when there is already a TLS finding; they do not establish effective settings.
The private ScanDocument supplement binds finding/action IDs to the exact action
payload. Its enum/accessor does not change legacy Finding/ScanResult or report
schemas; document-aware report projection is separately owned work. No new working
example is admitted by this change.

The finite operation-purpose classification is shared by validation and selection.
`configure_ssh_kex` denotes SSH key agreement and remains distinct from TLS
`configure_groups`, certificate authentication and primitive signatures. The four
existing role-qualified OpenSSH KexAlgorithms source descriptors carry this
purpose explicitly. This is static configuration meaning, not an admitted OpenSSH
Capability, working C12 example or handshake result.

Active Java and Node/JWT version-routing records use scoped `project.runtime.*`
declarations. A lower declared target prompts review of the actual deployment and
upgrade requirements; it is not a detected installed version. Missing, unresolved
and conflicting declarations cannot borrow a sibling's global RuntimeProfile hint.


Task098 adds `native-tls-reference-context.v1` for the suffix-qualified C group
setter descriptor and Ruby's existing classical-group regex occurrence descriptor.
Legacy C descriptors remain readable without the new capability. The C enrichment
reuses the already resolved public configuration reference without another Names
lookup. Ruby uses a separate bounded syntax index (512 KiB, at most100000 nodes
and16 direct SSLContext bindings, further limited by the configured AST-node
budget), rejecting rebinding, dynamic method replacement and constructor-order
ambiguity. Neither path creates findings or infers deployed provider/backend
support. Exact target capabilities keep the Ruby gem edition separate from its
linked OpenSSL edition; `project.library.ruby:openssl` in a Gemfile scope denotes the
openssl gem declaration after mapping the raw package key `openssl`; a native
declaration is separately scoped.

The task098 exact Ruby operation capabilities use the configured subject
`implementation:ruby-openssl-4.0.0-openssl-3.5.4`, separately from generic
`library:ruby-openssl` wrapper-method queries. Narrow tested deployment conditions
must not make an existing generic method-availability query unknown. The setter
and getter capabilities each require their own canonical wrapper method field;
the complete recipe depends on both operations.
