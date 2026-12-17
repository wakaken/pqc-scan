# Architecture

`pqc-scan` is organized as a Rust workspace with clear module boundaries for CLI, core scanning, rule loading, detectors, and reporting.

## Modular monolith and hexagonal boundaries

The eight workspace crates ship as one executable. The CLI is the composition
root. CLI commands and the loopback UI drive the same application code. The
domain owns the facts, decisions and identities. An adapter supplies bounded
inputs or renders an already computed result. Arrows below show source
dependencies at the use-case boundary.

```mermaid
flowchart LR
  CLI[CLI and loopback UI] --> Scan[Scan application]
  CLI --> Review[Saved evidence review]
  CLI --> Diff[Inventory comparison]
  CLI --> Output[Report adapters]
  Scan --> Ports[Repository, Detector, clock and progress]
  Scan --> Facts[Findings, risk and inventory]
  Review --> Decisions[Migration policy, timing and history]
  Diff --> Facts
  Output --> Facts
  Output --> Decisions
  Disk[Bounded filesystem] --> Ports
  Detectors[Detector implementations] --> Ports
```

| Responsibility | Implementation and constraints |
| --- | --- |
| Scan entry and wiring | [pipeline](../crates/pqc_scan_core/src/pipeline.rs) retains the public entry points and supplies the filesystem and clock. [Application](../crates/pqc_scan_core/src/pipeline/application.rs) orders inspection, coverage, advice, inventory and redaction. |
| Input ports | [Repository and scan parameters](../crates/pqc_scan_core/src/pipeline/ports.rs) bind enumeration, relative names, safe reads, repository context, runtime signals, project premises and snippet supply to one scan. [Detector](../crates/pqc_scan_core/src/detector.rs) remains the public extension point through a crate re-export. |
| File inspection | [Inspection](../crates/pqc_scan_core/src/pipeline/inspection.rs) records each producer's status, merges privacy ranges and binds observations to the inspected snapshot. Coverage counts each file once. |
| Filesystem | [Filesystem](../crates/pqc_scan_core/src/pipeline/filesystem.rs) uses the original selection and size limit. [InspectionScope](../crates/pqc_scan_core/src/file_selection.rs) defines path eligibility, the size bound and content preflight. The walker owns bounded reads and root-local ignore matching. It passes the same scope through the repository port to the scan document. Diagnostics, occurrence keys, finding IDs and native bindings must use the same relative names. A single-file root retains its basename in [legacy associations](../crates/pqc_scan_core/src/compat.rs) and label restoration as well as in findings. A new adapter must preserve that rule across all projections, including native evidence. |
| Domain | [Findings](../crates/pqc_scan_core/src/domain/findings.rs) projects detections into stable IDs, severity, deduplicated findings, CBOM, dependency inventory and counts. It receives a path mapping. The [risk policy](../crates/pqc_scan_core/src/risk.rs) and [use decisions](../crates/pqc_scan_core/src/migration/uses/decisions.rs) have no adapter selection responsibilities. |
| Use assessment | [Saved facts](../crates/pqc_scan_core/src/migration/evidence.rs) and [input accessors](../crates/pqc_scan_core/src/migration/uses/input.rs) feed the [shared projection](../crates/pqc_scan_core/src/migration/uses/projection.rs). [Declarations](../crates/pqc_scan_core/src/migration/uses/declarations.rs) validate references and preserve provenance. The evaluator works on typed roles, identifiers, evidence and month quantities. Only projection combines the assessment with the original operation metadata. The current-input adapter owns file access. Replay passes prior bytes through the same digest check, normalization and operation assessment. [History](../crates/pqc_scan_core/src/migration/uses/history.rs) rebuilds prior declarations before comparing them and checks trial references even for older evaluators. |
| Saved evidence | [Review](../crates/pqc_scan_core/src/application.rs) pairs a validated assessment with the evidence that produced it. CLI and HTTP adapters supply optional use inputs after base validation. [File inputs](../crates/pqc_scan_core/src/migration/uses/files.rs) retain distinct byte limits. The existing lower-level assessment APIs remain available. |
| Output | Return values cross the output boundary. [Protection](../crates/pqc_scan_core/src/pipeline/protection.rs) captures safe labels before native construction and masks raw evidence before returning. Only the caller selects a report language, format and destination. [Diff](../crates/pqc_scan_cli/src/diff_command.rs) owns input and output around the core comparison. |

Knowledge lookup uses the snapshot indexes. [Resolution](../crates/pqc_scan_knowledge/src/model.rs) applies the precedence rules for conflicting scalar claims and incomplete candidate lists. [Use reports](../crates/pqc_scan_report/src/use_report.rs) localize existing results, including partial historical documents. They never re-evaluate a deadline or transfer a trial result.

The boundaries are internal to the existing crates. Core also hosts legacy
adapters, safe output and platform code. Native binding and project lookup
still assume the selected repository's path semantics. The in-memory test
covers inspection and a failed read. Full virtual filesystem support would also
require independent native reference and single-file tests.

The [domain boundary check](../.agents/skills/verify-pqc-scan/scripts/domain_boundaries.py)
follows module dependencies through facades. History and decisions must
stay independent of file adapters. The decision layer interprets validated
claims and saved protocol facts. It does not initiate a scan or a connection.

Use the [architecture checks](../.agents/skills/verify-pqc-scan/quality.md#architecture-gates-and-measurements)
when moving a boundary. Exercise the workspace and enabled feature configurations
separately because the syntax inventory combines conditional source.

## Workspace Modules

- `pqc_scan_cli`
  - CLI parsing (`clap`)
  - command dispatch (`scan`, `diff`, `rules list`, `rules show`, optional `probe`)
  - fail-on threshold behavior (`high`, `critical`)
- `pqc_scan_core`
  - scan and saved-evidence application services
  - repository walking
  - pipeline orchestration
  - finding normalization and deduplication
  - risk/severity adjustment
  - runtime/dependency profiling
  - recommendation enrichment
  - source snippet extraction for findings
- `pqc_scan_rules`
  - YAML rule loading and validation
  - regex compilation at load time
  - rule indexing and filtering by kind
- `pqc_scan_detectors`
  - `tree_sitter_detector`
  - `regex_detector`
  - `dependency_detector`
  - `certificate_detector`
- `pqc_scan_report`
  - report writers for JSON / HTML / Markdown / SARIF
  - CBOM and dependency SBOM output

- `pqc_scan_knowledge` supplies the shared knowledge snapshot and catalog.
- `pqc_scan_probe_ssh` and `pqc_scan_probe_tls` provide optional protocol adapters.

## End-to-End Scan Flow

1. Load the selected knowledge snapshot (embedded by default); derive its built-in
   rules, or load an explicitly selected `--rules-dir` override.
2. Walk repository files with `.gitignore` awareness
3. Exclude known secret-key/keystore paths before content reads, default paths and large files (default `> 2 MiB`; CLI/UI expose an explicit integer 1–64 MiB selection limit)
4. Run detectors in parallel (file-level concurrency via `rayon`)
5. Convert detector output (`Detection`) into normalized findings (`Finding`)
6. Apply risk-aware severity adjustment
7. Deduplicate repeated hits
8. Build dependency inventory from detector metadata (`dependency-sbom.json`)
9. Build runtime/dependency profile from repo manifests + dependency signals
10. Enrich findings with recommended migration actions
11. Attach source snippets (line window + highlighted hit line)
12. Build CBOM from findings (`cbom.json`)
13. Emit selected report formats

## Optional cryptographic dependency graph

For the [v0.7 payment workflow](domain/to-be/object-models.md#v07), [scan](../crates/pqc_scan_cli/src/main.rs) registers a [scan-local observer](../crates/pqc_scan_detectors/src/source_facts/graph.rs) only with `--inventory-json --crypto-graph`. It reads the selected snapshots, contributes no findings or inspection status, and joins bounded source facts in path order. The [additional language handlers](../crates/pqc_scan_detectors/src/source_facts/graph/languages.rs) use the existing parsers, with exact sibling imports or a directory-scoped package and type index. Class qualifiers and package clauses provide evidence where there is no module import. The [API vocabulary](../crates/pqc_scan_core/src/crypto_graph.rs) distinguishes same-named libraries across ecosystems. A hash selection does not imply an asymmetric scheme. Relative imports are matched within those snapshots. When capacity is tight, the graph prioritizes candidate source files and recognized API calls within the existing limits. It traces direct callers backwards from supported APIs. Unresolved crypto candidates, computed dispatch and resource limits remain visible. Ordinary unresolved calls without a link to these components may be omitted. Graph limits and inspection coverage are independent.

The Java index also resolves explicit imports of unique public types within the selected snapshots. Static calls require matching arity. Explicit inheritance or implementation restricts method resolution to zero arguments to avoid inherited overloads. A one-parameter wrapper that directly returns a factory call can attach an approved algorithm literal to the individual caller. It preserves uncertainty at the shared API site. PHP recognizes explicitly global OpenSSL signing and verification calls inside namespaces.

Go receiver methods and nested JavaScript or TypeScript declarations can own direct calls without entering the package or module export index. Conditional Node loaders require a literal module and a null alternative. PHP indexes private static methods by declaring class and case-insensitive name for positional `self::` calls. Java method lookup distinguishes a local variable from a method. Qualified constant reads in explicitly imported SSHD factories use the existing type index, including from enum bodies.

The [API vocabulary](../crates/pqc_scan_core/src/crypto_graph.rs) maps each supported API to its library and supplies the accepted library names for saved graph validation. New names must survive a save and reload. The reader still rejects unknown names. A direct call may supply library evidence without a scheme. For example, a random buffer and a cipher payload carry no algorithm selection information.

C-family recovery keeps only direct calls from intact functions in damaged implementation files and masks the entire file. It publishes no exports or review excerpts. In-body feature checks retain a stop. Compatibility headers can establish an API reference without an OpenSSL import edge. Inert quoted forwarding headers are limited to four siblings, with cycles and repeated include guards rejected. PHP records method-level fallback candidates separately until the scan has indexed namespace overrides. Missing scope information, conflicts and incomplete PHP inputs prevent fallback. The graph preserves the syntax of a fallback or a conditional native call with a `dynamic` stop at its exact API call site. These candidates do not seed dependencies or participate in default walks. The graph checks relative ES module imports, re-exports and direct literal CommonJS imports among selected files for possible changes to a shared JWT namespace. This conservative check does not simulate load order, package resolution or runtime code. Line-only declarations are withheld at stops and the graph projects only usage records and their IDs.

The [direct API pass](../crates/pqc_scan_detectors/src/source_facts/graph/languages/direct.rs) checks qualified receivers, explicit imports and enclosing functions on the bounded syntax tree. If declaration analysis fails, the graph discards that file’s exports, retains its stop and can still show independent calls. The [C-family syntax checks](../crates/pqc_scan_detectors/src/source_facts/graph/c_syntax.rs) distinguish conventional include guards from other preprocessor conditions. A single pair of standalone C++ namespace markers can be reparsed as an anonymous namespace under the same total node budget. Recovery requires a clean tree and exact scope boundaries and publishes no exports. An independently verified EVP include in a quoted sibling header can support a call in the caller, even if unrelated declarations in the header failed. Such a damaged header supplies no declarations or call sites. The graph never reopens a header. Exhausted budgets stop analysis. The [JavaScript pass](../crates/pqc_scan_detectors/src/source_facts/graph/parse/crypto.rs) separates Node module bindings from source references to the Web Crypto interface. Neither proves runtime execution. At one position, a single API call can own its selector and library evidence for navigation. Unrelated positions and multiple call candidates remain separate.

For paired HTML output, the CLI stages the inventory first. The report writer checks the graph against the scan scope, inventory digest and evidence bindings before linking findings to unique edges. The PQC migration impact view groups change candidates by scheme. It pages through the incoming `specifies` edges independently of the diagram budget. For upstream checks it takes one `reads` or `calls` reference per source implementation on the displayed reverse paths. An implementation may belong to both groups. Declared uses and unlinked inventory observations cannot supply static paths. Libraries and calls with unknown schemes remain separate entry points. The view makes no migration decision and leaves the graph v1 document unchanged. A finding link selects an exact edge instead. The selected path filters stops by evidence position while keeping scan-wide limits visible. The pages exchange document-local positions, language and theme through relative URLs. The local web scan offers the same option per batch on supported platforms, off by default. It enables inventory export for those jobs and serves the graph HTML only for a completed job that generated it. Inventory and graph JSON remain on disk.

For OpenSSL, the graph uses the [C-family binding resolver](../crates/pqc_scan_detectors/src/source_facts/c_family.rs) with an independent budget. A direct registered ID in `EVP_PKEY_CTX_new_id` or a registered literal name in `EVP_PKEY_CTX_new_from_name` identifies a key algorithm when the resolved context agrees. Pointer returns preserve their function owner. A qualified C++ definition can own direct API evidence without publishing an unqualified declaration. The graph retains `EVP_PKEY_keygen_init`, `EVP_PKEY_keygen` and `EVP_PKEY_generate` as context consumers and reports a stop if the context cannot be resolved. A digest can be known while the verification key type is unknown. The detector preserves partial status in this case.

Graph extraction assigns calls to their closest supported lexical owner, including inline callbacks. Direct `jsonwebtoken` imports, conservative CommonJS bindings, simple destructuring and local settings retain their source positions. For a private options object with multiple allowed values, one read points to its declaration and the first literal. Each literal has its own specification. Explicit HS256, HS384 and HS512 labels in the graph do not change finding rules or KB classifications. The graph never substitutes a TypeScript file for an explicit JavaScript path.

[Core](../crates/pqc_scan_core/src/crypto_graph.rs) owns directional traversal and evidence. The [v1 graph document](../crates/pqc_scan_core/src/crypto_graph/document.rs) uses input-local node IDs. Each edge references two nodes and one or more positions. Matching observation and finding IDs use path, line and original byte offset. The document also carries scope, coverage, stops, truncation and the exact inventory digest. The [report adapter](../crates/pqc_scan_report/src/crypto_graph.rs) embeds the same data in offline HTML. On generation and reassessment, a separate HTML panel draws up to 1,000 unmatched observations for JS/TS JWT or JOSE and the nine additional languages from the bound inventory. These hints create no edges and are excluded from graph v1 serialization. The CLI stages the selected reports together for publication to a new directory on Linux or macOS.

After all producers report sensitive ranges, the [inspection pipeline](../crates/pqc_scan_core/src/pipeline/inspection.rs) offers the graph observer a protected view of the same decoded snapshot. For JS/TS, the conservative fallback for unknown key initializers preserves recognized module specifiers in the scan and graph reports. Explicit sensitive spans still take precedence. The graph separately restricts literal values and checks the surrounding syntax of module names on each saved line. Reassessment cannot reconstruct lexical scope from a saved excerpt. The optional [snippet windows](../crates/pqc_scan_core/src/crypto_graph/snippets.rs) in graph v1 are display data. They use the primary evidence or setting location and at most two lines on each side. Import checks include the location, window bounds, overlapping lines and protection rules. The inventory digest does not authenticate the text. If space is limited, graph facts and declarations take priority. Missing excerpts never trigger a source read.

The [HTML review](user/REPORTS.md#crypto-graph) groups scheme sites by family and file. Only the selected KB supplies dated exposure and verified migration candidates. A display group never implies a relationship. The scan-local observer may supply up to 1,000 supplemental positions of fixed public names in selected syntax roles after line-level privacy checks. These transient hints cannot create findings or saved edges. An unmatched Java `setAlgorithm` observation may offer a comparison with the only recognized `Signature.getInstance` call in the same method. This does not establish that the call reads the setting. Scan-only windows for unmatched inventory locations share the protected snippet budget with saved excerpts, which take priority. The browser exports filtered locations locally. Reassessment rebuilds guidance at the requested UTC date and omits source-only leads.

The HTML graph matches an unresolved scheme to a unique API call by file, line, column and recorded byte offset. File-level gaps and unbound declarations remain separate. A protected excerpt can narrow the suggested check for a supported argument pattern at the call token. A missing excerpt or a preceding mask falls back to API-specific guidance. The explanation never adds a scheme, relationship or observation to the saved graph.

[Reassessment](user/SAVED-EVIDENCE.md#crypto-graph) validates the static document against the saved inventory before adding declarations and existing use decisions to a separate output. Only an unambiguous caller location can connect a declaration. An edit-site annotation cannot create a call. Inventory v1 and default outputs are unchanged. See [commands and limits](user/REPORTS.md#crypto-graph).

## Rule validation and quality companion

Rule loading rejects blank IDs, invalid source confidence and every traversal
error before returning a RuleSet; valid custom scope semantics are unchanged.
See [loading contract](architecture/RULE-VALIDATION.md). The [source-bound rule quality
companion](quality/rules/RULE-QUALITY.md) is development-only and has no runtime/report
schema dependency. Existing matcher/Risk/severity remain authoritative.

## Rule System

Rules are YAML-defined and loaded dynamically.

Supported `kind` values:

- `regex`
- `tree_sitter`
- `dependency`
- `certificate`

The legacy serialized `key` kind remains readable but has no detector in v0.6.

Rule fields:

- `id`
- `kind`
- `category`
- `severity`
- `risk`
- `confidence`
- `migration_hint`
- `pattern`
- `scope`
- `description` (optional)

Compilation strategy:

- Regex patterns are compiled once during rule loading
- Invalid regex fails fast with rule id context
- Rule IDs are deduplicated and indexed for O(1) lookup

## Detector Layer

All detectors implement the shared `Detector` trait:

- `name() -> &'static str`
- `detect(file, rules) -> Result<Vec<Detection>>`
- Optional `detect_detailed(file, rules) -> Result<DetectorOutcome>`; the default
  calls `detect` once and reports `NotReported`, preserving existing implementations.

### Inspection diagnostics (task 018)

`scan_repository_detailed` returns a private-field `ScanDocument` with the legacy
`ScanResult`, diagnostics and coverage. `scan_repository` remains a wrapper over
the same execution and returns the existing result; detectors are not run twice.
Finding IDs use the shared length-prefixed identity encoder described below.
Severity, recommendations and existing report schemas are unchanged. Per-file read/detector failures retain other results. Root/setup
and report-write failures remain fatal. The detailed walker accounts for policy
exclusions, metadata failures and soft ignore-policy errors separately from selected files.
Iterator-level traversal failures, including root enumeration failures after
successful metadata access, remain fatal as in the legacy walker. Soft errors
attached to valid directory entries retain other results but prevent a complete
inspection verdict.

Coverage has disjoint file terminal states and reconciles selected = read-ok +
read-failed, and read-ok = analyzed + partial + analysis-failed + unsupported +
not-applicable + unknown. Enumeration failures are an additional entry count;
ignore-hidden populations are not enumerable. Complete means complete within the
declared scope, not absence of cryptography or product security. Dependency inspection now distinguishes structured success, malformed records,
partial results and unsupported versions. Explicitly parsed Go/POM/requirements/Ruby subsets can complete; unsupported/dynamic syntax and remaining lexical fallbacks stay incomplete;
nondependency inputs are `NotApplicable`. See [dependency provenance](architecture/DEPENDENCY-PROVENANCE.md).

CLI adds a stderr notice and opt-in `--diagnostics` (`diagnostics.json`, schema 1)
and `--require-complete` (code 3). Existing default output and codes remain; fatal
errors take priority, then requested completeness, then finding threshold. Report
writers expose a separate `write_diagnostics` function; existing writer calls do
not add the artifact. Diagnostic messages are fixed safe descriptions, never raw
error chains or scanned contents. This is a diagnostics schema, not the proposed
Phase 1 native inventory schema.

### Bounded detector outcomes (task 019 original baseline)

The numeric values in this historical baseline were superseded by the
[current inspection limits](user/COVERAGE.md#source-limits) during the14-OSS repairs.

Regex, tree-sitter and key detectors override `detect_detailed`; legacy `detect`
consumes that same outcome without rerunning detection. No serialized fields,
CLI switches, rule patterns, finding IDs or risk classification change. Accepted
hits remain capped per rule/file at 32 (regex/AST) or 8 (keys). Regex eligibility
uses the existing comment policy before consuming its accepted-hit budget. AST
keeps its existing duplicate/embedded-identifier filters and traversal order.

Exactly reaching an accepted-hit cap can still Complete if bounded look-ahead
exhausts remaining candidates without another eligible unique hit. Regex/AST
allow 4096 examined regex matches per rule/file plus one iterator look-ahead;
key matching uses its ninth match as look-ahead. AST collection additionally
retains at most 4096 semantic candidates and schedules at most 100000 tree nodes.
Its existing 2000-character clipped candidate text stays compatible, with
Unicode-safe bounded clipping and a Truncated outcome. Work-limit truncation
means inspection stopped, not proof that a particular number of hits was omitted.
The existing `detector_truncated` reason and partial coverage communicate both
proven extra hits and conservative resource stops without adding a new schema.

Valid supported inspection can Complete with zero hits; no applicable rules,
nontext input or unsupported source language are NotApplicable. Error-containing
ASTs keep hits and report Partial; parser setup/no-tree errors propagate through
the existing safe DetectorFailed path. Complete is about the supported pattern
strategy, not full semantic analysis. Private-key scanning is outside the product scope.

### Tree-sitter detector

- Parses source code and inspects semantic node types
- Applies tree-sitter scoped rules per language
- Current language support:
  - Java
  - Go
  - JavaScript
  - TypeScript
  - Python
  - Rust
  - Ruby
  - PHP (bounded built-in OpenSSL/Sodium/ParagonIE requests and qualified references)
  - C# (bounded .NET/BC types, selectors and local operations)
- The v0.5 foundation additionally routes PHP/PHTML/tagged INC (`php`), C# CS
  (`csharp`), C (`c`) and C++ (`cpp`) for custom AST rules. Built-in C/C++ coverage
  uses the finite source-fact handlers described below. Uppercase `.C` is selected before
  extension case folding; `.h` uses two candidate views sharing all five work
  caps, consolidating equal original spans and opaque typed references once.
  Candidate syntax/binding disagreement remains Partial. CPP-only node kinds
  also retain ambiguity when C's permissive grammar accepts a different shape.
- New source facts use the finite `AlgorithmSpec::source_api` vocabulary and
  `with_source_api_references` to replace argument-token guesses. The older
  `recognized` vocabulary and `with_algorithm_references` path remain unchanged.
  New routes report code-point columns and retain original file-byte remapping
  for encoded inputs. No source project, preprocessor or dependency manager runs.
- PHP/C#/C/C++ source presentation uses recognized secret spans from the inspected
  snapshot before clipping. Ordinary arguments and up to two surrounding lines
  remain visible; unresolved/uninspected regions retain conservative protection.
  Presentation privacy is separate from typed-source suppression. A private
  ephemeral typed-source bit preserves
  finite explicit API identities while opaque token-derived algorithm guesses are
  omitted on these PHP/C#/C/C++ paths. Finite opaque project references retain a fixed
  public label in legacy findings/CBOM and a `library_ref_*` code in the existing
  open-string `evidence.marker_kind`. The unchanged anchor formula includes that
  marker, distinguishing projects without versions or runtime claims. Only exact
  typed draft-to-finding bindings permit fixed label restoration; arbitrary match
  text cannot restore a typed identity. Core validates display-only call identities,
  then uses span-bound, redacted source excerpts without promoting call text into
  CBOM algorithms. Secret-valued metadata retains its existing protection. See
  [evidence privacy](architecture/EVIDENCE-PRIVACY.md). No serialized field/schema
  or held-input meaning changes.

PHP and C# local binding saturation retain the fixed limit of 64 records per variable and
invalidates later values of that variable. It does not abort independent API
inspection after the name index has completed. The local cap is reported as
Truncated after retaining those references; structural/name/candidate limits
still fail closed before unproven identities can be emitted.

### AST occurrence identity (task 024)

Private candidates retain their parsed-source byte start and the real prefix
length before any clipping ellipsis. Deduplication is per rule on absolute byte
intervals, trimming only edge whitespace/quote wrappers so parent/child versions
of one token share identity. Different same-line spans survive. It does not use
line/text identity, change rule patterns or export a new span model. Legacy
native line/column/evidence choice and the general finding-ID algorithm remain;
AST columns still mix byte-based node starts and code-point relative offsets.
SARIF retains its task022 conservative handling. Traversal/candidate/work/hit caps
are unchanged; the dedup set now lives within each rule. Matches extending into
a synthetic clipped suffix are rejected while Truncated stays visible.

TypeScript and TSX use dedicated pinned grammars. Syntax recovery and
nominal API matching do not resolve aliases, local namesakes, actual execution
or all comments inside ancestor text. Frozen corpus and grammar-subset tests
record these limitations rather than silently expanding dependency support.
See [the task024 evidence](../tasks/024/TASK-024-AST-OCCURRENCES.md).

### Regex detector

- Fast lexical matching over text files
- Produces line/column offsets and masked evidence previews

### Dependency detector

Ruby version variables can retain literal/selected plain-file constraints through a bounded syntax-only reader. The shared selected-file/no-follow context is reused; no Ruby code, `require` or package manager is executed. Values remain declarations rather than lock resolutions. See [dependency provenance](architecture/DEPENDENCY-PROVENANCE.md) and [coverage](architecture/STATIC-ANALYSIS.md#static-context-and-conditional-declarations).

- Parses common manifests and lock files
- Parses CycloneDX/SPDX JSON files as dependency input
- Emits both:
  - dependency inventory entries
  - rule-based dependency findings

### Certificate detector

- Existing extension candidacy is preserved; PEM/DER is selected by content for
  `.pem/.crt/.cer/.der`. Known secret-key paths and keystores (including PKCS#12/PFX) are excluded before reading; no keystore extraction remains.
- `certificate_detector/attributes.rs` owns public, path/rule-independent
  `parse_certificate_der` / `parse_public_key_der` helpers. They return owned
  attributes and fixed safe errors, require one fully consumed DER object and do
  not perform signature/chain/point validation. The second helper accepts SPKI,
  not standalone private/raw-PKCS#1 keys; standalone key file scanning is not added.
- Signature OID and SPKI OID/parameters are separate. RSA length is the positive
  modulus bit length, with sign padding and non-byte-aligned values handled.
  Known named EC curves supply field bits (including P-521 = 521). Ed/X encoded
  lengths are distinct from semantic size; unknown/PQC keys never inherit RSA size.
  Parameter kind/OID/content digest is retained without arbitrary raw bytes;
  RSA-PSS parameter constraints are not interpreted as a migration/security assessment.
- SHA-256 identifies exact public certificate DER and SPKI DER. Explicit encoded
  byte counts, optional semantic size/curve and parsed validity timestamps live
  inside the existing evidence string map, without new report fields/schema versions.
- PEM framing recovers valid neighbors around bad/unsupported blocks. Real PEM
  line/column, 1-based block index and 0-based byte offset retain object provenance
  through existing dedup/ID generation. DER keeps the legacy 1:1 location and offset
  zero; trailing data prevents complete inspection. DER bundles are not parsed.
- Detailed outcomes distinguish Complete/NotApplicable/Partial/Unsupported. Known
  malformed key structures, unknown key semantics and mixed bundles cannot Complete.
  Container fallback is retained as a finding signal, never successful parsing.
- Built-in signature rules use exact parsed OIDs; new `rsa_modulus_bits` requires
  a measured RSA/PSS subject modulus. ECDSA/DSA risk tags are quantum-vulnerable;
  existing PKI severity promotion remains unchanged. Classical weak-digest/key
  findings and legacy DSA verification guidance remain separate concerns.
- New `certificate_validity` targets expired/not_yet_valid/valid using explicit
  Unix seconds with inclusive endpoints. `legacy_not_after_2026` retains the old
  date-named rule's fixed cutoff before 2027-01-01 UTC. Reversed intervals or an
  unavailable required clock retain static hits and prevent complete assessment.
- `CertificateDetector::at(i64)` supplies a fixed detector. Default registry creation
  captures its instant once; CLI creates a registry per scan. A reused library
  registry reuses its instant; rebuild it for fresh-time analysis. Direct legacy
  unit-detector calls capture per-call time. No ScanConfig/Detector trait change.
- Legacy custom composite scopes remain compatible except the three newly reserved
  opt-in names above. Typed time findings add only assessment time/status to the
  existing evidence map. Signature/subject/time evidence is separated; affected
  certificate IDs and legacy CBOM values intentionally change, not the ID algorithm
  or report structure. Unrelated findings and the task 020 parser remain unchanged.
  Full simultaneous assessment modeling and broad accuracy studies remain tasks
  026/023, and PSS digest-parameter interpretation remains limited.
- Source snippets from files carrying EC/DSA/encrypted private PEM markers are
  masked file-wide, extending the existing RSA/PKCS#8/OpenSSH protection. Bodies of
  unsupported blocks are never decoded/exported by certificate parsing.

See [task 021 specification/evidence](../tasks/021/TASK-021-IMPLEMENTATION.md),
[task 020 specification/evidence](../tasks/020/TASK-020-IMPLEMENTATION.md) and
[public fixture provenance](../crates/pqc_scan_detectors/tests/fixtures/certificates/README.md).

### Data minimization boundary (v0.6)

pqc-scan collects only information needed for cryptographic asset investigation and PQC migration.
It provides no feature that intentionally acquires, analyzes, stores or outputs secret values such as private keys, symmetric keys or credentials.

The private-key detector and its header rules, incident recommendations, messages,
and KB bindings have been removed. The public certificate parser no longer has a
PKCS#12 implementation. `file_selection::is_secret_key_path` defines the path-only
policy shared by the walker, bounded reader, snippet reader and certificate detector.
The walker checks it before binary preflight and content reads; the safe reader
checks it before `open`. It applies to single-file roots and every scan entry point,
independent of `include_non_scannable`, custom rules/KB and ignore negation.
Diagnostics retain excluded paths/counts and the always-active policy within the
existing schema, without presenting them as completed inspections.

Public `.pem/.crt/.cer/.der`, SSH public-key references, crypto APIs and configuration
remain supported. Ambiguous names, mixed PEM bundles and embedded secret values can
still enter bounded static inspection. Public PEM parsing decodes certificate bodies
only; privacy marker matching remains solely for masking. No key material is acquired
by following source/config references. Legacy serialized `key` rule kinds and
`private_key_marker` observation strings remain readable for saved-input/schema
compatibility, but no built-in detector emits them. Existing historical evidence
and redaction of legacy reports remain intact.
See [the complete path policy](user/SCANNING.md#secret-files).

## Core Data Model

- `Location`
  - `file`, `line`, `column`
- `Evidence`
  - `type`, `match`, `snippet_preview`, `metadata`
- `Finding`
  - rule/risk/severity/confidence metadata
  - `migration_hint`
  - `recommended_actions[]`
  - `source_snippet` (optional)
- `RecommendedAction`
  - `action_id`, `title`, `priority`, `rationale`
  - `steps[]`, `references[]`, `code_examples[]`
- `SourceSnippet`
  - 4-5 line context window (default: hit line ±2 lines)
  - explicit highlighted line flag
- `CbomEntry`
  - component/algorithm/usage/location/quantum_risk/migration_hint
- `DependencySbomEntry`
  - name/version/ecosystem/source_file/source_type/purl

## Risk and Severity Engine

Risk categories:

- `quantum-vulnerable`
- `quantum-uncertain`
- `quantum-safe`
- `non-quantum-risk`

Severity levels:

- `info`
- `low`
- `medium`
- `high`
- `critical`

Adjustment strategy:

- Sensitive categories (`TLS`, `PKI`, `JWT`, `auth`) can be severity-boosted
- Only high-confidence vulnerable findings are promoted
- Private key evidence is forced to highest severity path

## Recommendation Engine

The recommendation engine enriches each finding with concrete next actions.

Inputs:

- finding attributes (rule/category/risk/evidence/location)
- language signal (from AST metadata and file extension)
- runtime profile (Java/Node/Go/Python/Rust/Ruby hints)
- dependency signals (for example BouncyCastle presence)

Behavior:

- adds generic migration planning actions for quantum-vulnerable findings
- adds category-specific actions (JWT/TLS/PKI/CryptoAPI)
- adds language/runtime-specific migration suggestions
- includes references and optional before/after code examples

Occurrence context is carried separately through the detector outcome and pipeline.
Exact parser bindings and admitted KB descriptors supply finite `occurrence.*`
premises; source text, confidence and caller metadata cannot mint these facts.
Nearest-project `project.*` declarations retain exact/constraint/missing/conflict
states and use bounded no-follow scope discovery. They do not change Finding or
observation identities, assurance, runtime installation claims or legacy outputs.
See [the descriptor and scope contract](../knowledge/README.md#occurrence-descriptors-and-scoped-declarations).

## Source Snippet Enrichment

For each finding:

- read source text once per file (cache-backed)
- extract local line window around the matched line
- mark the hit line for highlight rendering in reports
- sanitize output:
  - private key lines are masked
  - overly long lines are clipped
  - binary files are skipped

## Reporting Layer

The internal grouping model retains every occurrence and its own action list,
including missing-snippet findings. Shared guidance is the intersection of full serialized action payloads, private
selected supplements (including unresolved conditions and migration role/plan),
and both selected locale identities. Coincident projection preserves distinct
source snippet content and unavailable states. Exact occurrence bindings supply
localized conditions; legacy custom copy keeps its unconfirmed fallback. A common compact renderer serves both
languages, with native expandable details and an offline script for filters,
20-item pagination and deep links. Machine serialization does not depend on this
presentation model. Script behavior has dependency-free Node test-double coverage;
this is distinct from actual browser/visual acceptance.

Human-facing HTML and Markdown support `--lang en|ja` (default `en`). The reporting
crate keeps the original `write_reports` entrypoint as an English wrapper and adds
`write_reports_with_language`. Japanese presentation uses a built-in rule/action
catalog, after sanitization, and never rewrites source evidence. Unknown custom
text is retained with an untranslated notice. JSON, SARIF and both inventories
remain language-independent. No runtime translation service is used.

### JSON (`report.json`)

- full machine-readable scan result
- includes findings, recommendations, source snippets, summary
- document-aware writers add optional action.remediation v2; legacy-only writers
  retain their original JSON contract. The focused schema is
  `schemas/remediation-v2.schema.json`; the historical v1 schema is retained and inventory/assessment schemas stay unchanged.
- private bound guidance retains the selected message identity, alongside the
  existing recipe and sanitized action payload, so occurrence-specific locale
  projection never resolves an ambiguous English payload to a different recipe.
  Canonical machine metadata is English and sanitized before serialization.

### HTML (`report.html`)

- analyst-friendly report UI
- severity badges, finding metadata, recommendation blocks
- line-numbered redacted actual source snippets with highlighted hit line
- separate responsive reference before/after comparison, after-only clipboard
  copying, localized live status and focused selection for manual-copy fallback

### Markdown (`report.md`)

- human-readable text report
- suitable for artifact archives and PR comments

### SARIF (`report.sarif`)

- GitHub code scanning compatible output
- maps severity to SARIF levels (`error`/`warning`/`note`)
- retains migration hint, existing message and recommended action title summary
- document-aware result properties.guidance contains all occurrence actions and
  optional remediation metadata. Rule help contains an advisory explanation plus
  the full-payload intersection shared by every occurrence of that rule.
- reference before/after code is never emitted as fixes or artifactChanges;
  native observations, CBOM and dependency SBOM are unchanged.

### CBOM / Dependency SBOM

- `cbom.json`: cryptographic bill of materials from findings
- `dependency-sbom.json`: normalized dependency inventory from manifests/SBOMs

Legacy CBOM grouping uses the structured tuple of rule ID, source path, line and
original evidence match. Columns remain outside that grouping, and the first
occurrence supplies the row and its order. Delimiters in paths or evidence cannot
merge distinct tuples. This grouping does not change finding IDs or native
associations; export redaction still runs after the original identity is built.

## Performance Characteristics

- file-level parallel detector execution (`rayon`)
- precompiled rule regex for repeated scans
- bounded scan scope:
  - `.gitignore` respected
  - default directory exclusions
  - max file size guard
- low-overhead deduplication to reduce report noise

## Security Considerations

- recognized private-key markers and credential syntax are masked in evidence/snippets
- bounded export protection and its unsupported cases are specified in [EVIDENCE-PRIVACY.md](architecture/EVIDENCE-PRIVACY.md)
- detector output is normalized before reporting
- scan is read-only against repository contents

## Extensibility Guidelines

- Add a new detector:
  1. implement `Detector` trait
  2. register in `pqc_scan_detectors::default_detectors()`
  3. add matching rule kind/patterns
- Add new rule packs:
  - place YAML files under a rules directory
  - load with `--rules-dir`
- Extend recommendations:
  - add templates in core recommendation module
  - bind by category/language/runtime/dependency signals
- Add a new report format:
  1. implement writer module in `pqc_scan_report`
  2. register enum variant and output path mapping

Task 025 adds the opt-in Cryptographic Inventory and Evidence Report beside the
legacy pipeline. `--inventory-json` writes `scan.inventory.v1.json` and is the only
CLI switch for that report; `--native-json` has been removed. See [INVENTORY-REPORT-V1.md](architecture/INVENTORY-REPORT-V1.md)
for identity, assurance and export losses.

Task 026 adds pure `assessment` and `policy` modules and a separate, explicitly
selected local advisory assessment report. Existing Risk/severity/recommendation
output and inventory-v1 semantics remain unchanged. See
[LOCAL-ASSESSMENT-V1.md](architecture/LOCAL-ASSESSMENT-V1.md).

Evidence export boundaries and bounded redaction are documented in [EVIDENCE-PRIVACY.md](architecture/EVIDENCE-PRIVACY.md).

Task067 adds provider-independent saved-evidence technical readers under the
separate `migration-facts-v1` dispatch. See
[reader boundaries](architecture/SAVED-EVIDENCE-READERS.md).

### Repository read boundary (Cursor audit follow-up)

Only regular files are selected. In-tree symlinks and special files are skipped
with ReadFailed diagnostics and enumeration-failure accounting. Reads are bounded
at the opened file (limit + one byte), including snippet/runtime hint rereads.
Unix uses held parent descriptors with openat/O_NOFOLLOW/O_NONBLOCK for every
relative component, preventing parent-link replacement and FIFO blocking.
The explicitly selected root may itself be a symlink. Windows validates the opened
handle's final path against the canonical root; Windows execution remains unverified
in this macOS-only follow-up. Hard links and concurrent modification of regular
file contents are not immutable-snapshot guarantees.
Scope completeness and the unenumerated population remain separate; CLI notes do
not turn ignored files into a new strict-exit failure.

### Finding identity

All generated `finding_id` values use `identity::native_id("finding", parts)`:
`finding-v1-` followed by the full SHA-256 digest. The shared encoder frames
`pqc-scan-native`, version `1`, domain `finding`, component count and each UTF-8
component length. Parts are rule ID, repository-relative file path, decimal line,
decimal column and the original evidence match. IDs are computed before evidence
redaction; downstream references reuse the same value. The same ID is used for
exact finding deduplication, so field delimiters cannot discard distinct tuples.
Assets and observations retain their own identity domains and meanings.

### Inspection repairs following the 14-OSS coverage investigation

The current AST adapter borrows full source slices rather than clipping matching text at 2,000 characters. `DetectorBudget` configures finite repository-sized hit/candidate/node/byte-work limits, and exhaustion retains partial results and diagnostics. Narrow top-level module compatibility preserves byte offsets and matches original text. A shared strict wide-text decoder is used for detection, snippets and runtime manifest reads. `FileSelection` and the additive `scan_repository_with_selection` entry point expose default known-binary pre-exclusions with an opt-out; `ScanConfig` and serialized field shapes are unchanged. Human diagnostics aggregate counts/examples while diagnostic JSON retains exact records. See the current user coverage guide for numeric limits; task 019 above describes its original baseline.

## Selected-file repository context

The pipeline supplies an optional `RepositoryContext` to detectors through a backwards-compatible default trait adapter. References are restricted to the walker-selected file set, normalized inside the root and read via `safe_read`, retaining size and no-link protections. Context does not widen the scan scope. Maven uses validated local parents for properties only; gemspec delegation retains observations at their actual source files. Conditional assertions use existing metadata/capture-status/uncertainty fields, without changing inventory schemas or claiming effective dependency resolution. Detector explanations use fixed reason text and bounded numeric counters in the existing diagnostic message field, never arbitrary parser or I/O error text. Relative JS/TS ESM source facts reuse the selected-file context for string constants and pure JWT forwarding wrappers under explicit depth/read/byte/node limits. Discovery has its own bounded cache/probe/file/byte budget; impossible jsonwebtoken wrappers are excluded before consuming cryptographic-validation budgets. Imported constants and unused initialization dependencies retain full validation. Display-string ranges are ephemeral annotations; exact source matches gain informational metadata without changing finding identity or persisted object shapes.


## Report destination boundary

All static, inventory, assessment, diagnostics, CycloneDX, probe and diff writers
use `pqc_scan_core::safe_output`. On Unix it walks/creates output directories with
`openat`/`mkdirat` and `O_NOFOLLOW`, then writes an exclusively created private
staging file and publishes it with descriptor-relative `renameat`. A pre-existing
non-regular destination is rejected; a final symlink inserted after validation is
replaced as a directory entry without writing its target. A renamed parent remains
the held directory object, not the symlink substituted at its former pathname.
Replacing a hard link does not modify the other inode reference.

Rendering, schemas, file names and callable writer signatures are unchanged. Files
are individually atomic replacements, not a report-set transaction, and have mode
0600 subject to umask. Other inode metadata is not retained. The only directory
link aliases resolved are the fixed root-controlled macOS `/tmp`, `/var`, `/etc`
aliases when their targets match the expected physical system locations. Other
links are rejected. Non-Unix output fails Unsupported rather than using an unsafe
fallback; this does not add a new official platform. See the paired user guide
for operational compatibility and destination-tampering limits.

### Local scan web UI

`pqc_scan_cli::serve` adds a loopback-only folder picker and job coordinator around the existing `scan_cmd` entrypoint. It does not implement a second detector pipeline. A per-session random path, exact Host and same-origin POST checks protect the local interface. Folder traversal is constrained to an explicit canonical root; linked folders are excluded. Only allowlisted artifacts from completed jobs can be served, never source files. One background scan runs at a time; session jobs and folder lists are bounded. HTML and machine report schemas remain owned by the existing reporting crate. HTTP parsing uses tiny_http rather than a custom protocol parser.

The explicit saved-evidence decision path is described in
[offline migration decisions](architecture/OFFLINE-MIGRATION-DECISIONS.md).


Task074 adds opt-in serve --migration using the existing session coordinator, exact
Host/origin guards and ready-job artifact allowlist. Selected scans request Inventory
v1; explicit bounded imports retain exact bytes. Job/digest-bound previews use073's
shared generator/full canonical import and typed bind. Confirmation calls069's pure
evaluator and070's real report writers; no JS policy or rescan. Context/selection/time
changes require a new token. Concrete routes, bounds and cancellation/output behavior
are recorded in tasks/074/TASK-074-PLAN.md and paired user scanning guides. Default
serve options and output behavior are retained when the extension is not selected.


The approved2026-11-19 local UI uses staged input/results/context views and grouped
editing with per-target snapshots. Bundled assets remain session protected. Filtered
20-row target queries preserve original target numbers; grouped transport feeds the
shared typed generator. The unpublished context adds a provenanced migration_target
configuration with same-scope support binding. Existing generic contexts retain their
meaning. See [local scan workflow](product/LOCAL-SCAN-UI.md) for the exact amendment,
compatibility, state model, acceptance and verification evidence.


The approved grouped migration workflow adds a data-only overview/scope projection
and the report crate's shared work-item renderer. Purpose, exact role and path hints
propose input scopes; the operator submits exact bindable membership with the input
digest. Different uses serialize distinct systems; exceptions retain scoped full
snapshots. No product-specific name or fixed work-item count is used. Read
[production grouping](product/MIGRATION-REVIEW-GROUPING.md#approved-production-implementation-2026-11-19)
for the equality key and lossless shared HTML representation.

Session-protected overview/scope routes reuse typed saved evidence. Compact previews
retain the canonical context and confirmation token without a large review payload.
The new start/progress routes bind background generation to session/job/token and
share the existing one-active-job coordinator with scanning. Actual evaluator,
serialization and write phases are polled; ready is published only after every
report and supplied context is saved. Failure clears the pending preview and hides
unfinished artifacts. The synchronous assess route remains compatible. The served
report mounts the same renderer as standalone HTML; return-to-input retains edits,
and HTML export seeds current language/theme without changing machine contracts.

## Decision-oriented migration presentation (2026-11-23)

The reporting projection and `migration.js` preserve the canonical assessment
while presenting conditional use-specific workflows, urgent investigations and
reassessment conditions. Scope derives only from applied active claims and
compatible decisions; additional inputs alone do not guarantee three phases.
Known-location records share a path/line row and equivalent details retain
method/rule sets. The schedule distinguishes start-by and migration deadlines;
goal month stays planning metadata. Work-list filters and trailing human ledgers
are removed; embedded assessment JSON and CLI Markdown remain complete.
`serve` links each folder result/history entry to its own scan and optional
migration workflow. Original-scan links require that same completed local job.
See [current presentation](product/MIGRATION-REVIEW-GROUPING.md#current-decision-presentation-2026-11-23)
and [folder navigation](product/LOCAL-SCAN-UI.md#current-per-folder-result-navigation-2026-11-23).

## Developer references

- [Static analysis implementation and limits](architecture/STATIC-ANALYSIS.md)
- [Repository CI](quality/REPOSITORY-CI.md)
### Bounded C-family source facts (task080)

The default-only three-rule registry routes C/C++ into the same Facts pipeline.
Lexical compound/function scopes are C-family gated; other language scope rules
are unchanged. Ordered bindings use a64-record per-name cap, depth8 aliases and
bounded ancestor/declarator traversal. Unknown calls/indirect writes use ordered
mutation barriers; an incomplete name index cannot expose a hidden built-in.
Explicit EVP contexts, keys from generation or raw imports, OQS C objects and C++ local
objects retain distinct roles. No graph/include/preprocessor/compiler evaluation
occurs. Qualified C++ local lists/multiple declarations use precise ranges and
normal shared budgets; pointer flow from new remains unresolved.

Finite source-library and source-configuration constructors retain only allowlisted
public labels and existing open-string evidence markers. Provider/properties and
TLS group lists do not create algorithm assets or active-use assertions. The
unchanged anchor formula distinguishes exact markers; the existing readers retain
unknown configuration semantics. Private ephemeral fields and exact legacy binding
keys allow only these labels to survive final redaction. C-family source context
protection applies even when parsing/indexing stops; header consolidation carries
both candidates' sensitive annotations under the original shared work allocation.
Legacy lexical OpenSSL IDs/occurrences remain; masking their raw evidence does
not delete them. No serialized fields, schema, asset kinds, identity formula or
technical evaluator policy changes.

Task080 review corrections keep EVP output updates source-ordered. Direct
generated-key/context outputs have separate roles; opaque output pointers
invalidate prior local facts. Known output buffers invalidate mutable scalar
selectors while immutable object-family selections remain source references.
Selector dialects distinguish EVP numeric IDs, OpenSSL algorithm strings and
exact OQS mechanism/constant spellings. C++ template frames and an owner-scoped
symbol index handle type/non-type/default/template-template parameters and
using-declaration shadows without instantiation/import resolution.

## Bounded OSS follow-up references (task085)

The existing source-fact registry also binds two additive implementation/construction rules to the installed YAML fingerprints. Definitions, conditional guards and canonical composite components remain syntactic references with no execution or conformance claim. Explicit C/C++ fragment suffixes are parsed without preprocessing. The narrow C++ declarator repair requires nullptr to rule out a parameter declaration; C# identical-name handling requires identical canonical declared types. Opaque XML/chain declared classes can survive settings mutations without retaining an algorithm or claiming policy success.

Display-only classification covers comments and literal Received headers, including bounded TLS tokens whose preview is masked. Original source coordinates and the exact masking function must corroborate reconstruction. Only human projections explain the reference kind, use state and coincident records; public JSON/native schema and policy inputs are unchanged.

## Remediation selection (task094)

The selected-snapshot recommendation path separates trusted occurrence matching
from directly referenced target Capability conditions. Execution-receipt evidence
binds the literal example and operation references before matched/conditional can
be selected; neither a verified flag nor a manifest declaration proves execution
or installed support. Unsupported, conflicting, false or source-unknown concrete
candidates are excluded, leaving explicit code-free strategy candidates available.
Legacy scanner-selected examples without admission are suppressed; supplied legacy
results are not rematched. A private ScanDocument map binds finding/action IDs and
normalized action payloads to recipe identity, applicability, explanation paragraphs,
unresolved conditions and capability references. Public existing construction,
identity, risk/assurance and serialized formats remain unchanged. See the authoring
[admission contract](../knowledge/README.md#recipe-selection-and-execution-receipt-admission).

The task095 revision adds `remediation-transition.v1`: source-preserving primary
routes, explicit code-free alternatives, and an after-upgrade reference evaluated
against separate `target.*` conditions. Current scoped declarations supply only
bounded numeric upgrade/check explanations and never installed support. A private
bound plan and role extend ScanDocument through additive accessors, preserving
existing public struct construction and v1 recipe semantics. KnowledgePresentation
binds the full selected action payload to the same plan in each admitted locale.
Java context resolves supported imports and provider selectors; Node WebCrypto
context enriches only an existing RSA-PSS key-generation finding. No new finding,
classification, risk/assurance or observation identity is introduced. Unknown,
shadowed, mutated or ambiguous ownership keeps code-free advice. Exact fixture
editions are execution provenance rather than required JDK distribution changes.

Task096 uses that same transition contract for authenticated Go crypto/tls and
rustls/aws-lc-rs references. Context attaches only to an existing suite finding
whose same bounded config/provider construction has a recognized classical group
override. File-level preparation and disjoint top-level function indices avoid
whole-AST collection per finding. Known effective FIPS/provider/feature/version
incompatibility excludes code; missing target premises remain conditional only
for independently executed recipes. Detection, source masking, identities and
public construction remain unchanged. See [task096](../tasks/096/RESULTS.md).


## Public guidance and knowledge citations (task100 naming follow-up)

Private selection/admission identities remain in the immutable KB and ScanDocument.
Remediation v2 exports readable condition descriptions, capabilities and primary
citations instead of graph keys, matcher paths and local evidence locations.
SARIF common-help intersection still compares private recipe/message identity as
well as the full public payload; identity is not serialized into help text.

The versioned scan.knowledge.v2.json receipt describes consulted records, binds
canonical record bytes by SHA-256 and links to numbered public source entries.
Source numbers are receipt-local and checked for closure; duplicate descriptions
cannot conflate distinct records or sources. Consultation is not applicability.
Historical v1 schemas/receipts are retained. Current saved-evidence machine IDs,
Finding/asset IDs and user-supplied names remain reference-integrity contracts;
human Markdown uses source editions/numbered links instead of displaying raw IDs.
Owned display examples use public aliases and confirmation text with fresh exact
execution/admission receipts; no renderer rewrites executable example bytes.
