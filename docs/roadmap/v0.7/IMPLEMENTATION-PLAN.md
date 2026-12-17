# v0.7 Cryptographic Dependency Graph implementation plan

[日本語](IMPLEMENTATION-PLAN.ja.md) · [Roadmap](ROADMAP.md) · [Agreements](../../domain/to-be/domain-rules.md#v07) · [Payment example](../../domain/to-be/object-models.md#v07)

**R1–R3 agreed. Begin at stage 0 and proceed in order.** The baseline is `develop` at `d63129d54f831861808dbf0c6194f645de2e799c` plus the v0.7 agreements on the working branch. Stage 1 uses the R1 `jsonwebtoken` payment example. Under R3, follow only supported relationships by default and stop at inferred or unresolved references with reasons. In stages 2–4, R2 requires explicit opt-in for separate JSON and offline HTML.

## 0 · Check available evidence and gaps

Start with [current capabilities](../../domain/to-be/system-context.md#v07) and [component responsibilities](../../architecture.md). Check the revision and changes at implementation time. Hold rules, KB, scope, language and execution conditions constant. Record findings, observations, IDs, order, inspection status, outputs, elapsed time and peak memory without the graph as a baseline.

| Existing component | Reuse | Investigate |
|---|---|---|
| [JS/TS references](../../../crates/pqc_scan_detectors/src/source_facts/cross_file.rs) and [JWT](../../../crates/pqc_scan_detectors/src/source_facts/jwt.rs) | Bindings, relative imports, constants and restricted signer analysis | Can we pair calls with definitions and scheme arguments with settings? Can we locate the explicit verification `algorithms` value? |
| [Inspection](../../../crates/pqc_scan_core/src/pipeline/inspection.rs) and [inventory](../../../crates/pqc_scan_core/src/inventory.rs) | Selection, inspection status, assets and observation-to-finding links | Can we join locations from the same inspected snapshot, distinguish calls on one line and retain references without findings? |
| [Use assessment](../../../crates/pqc_scan_core/src/migration/uses/mod.rs) and [projection](../../../crates/pqc_scan_core/src/migration/uses/projection.rs) | Input binding, declared links, confirmations and counts | Can we map a declaration uniquely while distinguishing a function declaration from the edit site inside its body? |

**Exit criterion.** Classify each relationship in the five files by available evidence, additional analysis needed or unresolved status. Keep signing rule finding counts separate from scheme specification counts.

## 1 · Demonstrate the smallest example without declarations

1. **Analysis.** Within [selected files](../../../crates/pqc_scan_core/src/repository_context.rs), collect calls and unique definitions, APIs and import sources, scheme arguments and settings, public scheme values and their locations. Include explicit `jwt.verify` scheme options and exclude unrelated strings. If current findings are insufficient, add graph relationships only. Never fabricate observations or findings.
2. **Relationships.** Follow the [domain model](../../domain/to-be/domain-model.md#v07). Distinguish locations, spans, definitions and relationship kinds within one input. Store relationships in one direction and use the same records for reverse lookup. Preserve distinct evidence and converging paths when deduplicating. Separate declarations, observations, inference and KB guidance.
3. **Traversal.** The [core traversal](../../../crates/pqc_scan_core/src/crypto_graph.rs) accepts a starting point and direction and returns paths, cycles and cutoffs. The graph retains evidence and unresolved sites. Stop cycles on revisits within each path. Omit unknown targets and omit relationships lacking evidence. Include unresolved sites that cannot be linked to the starting point in reverse coverage notes.
4. **Limits.** Preserve [analysis limits](../../architecture/STATIC-ANALYSIS.md) and [redaction](../../architecture/EVIDENCE-PRIVACY.md). Bound collection, relationships, traversal depth, expansions and output size. Retain known steps and reasons at each cutoff. Never mix evidence from different versions of a file changed during inspection.

**Exit criterion.** Demonstrate DT30–DT32 in memory. Both callers lead to the shared function and on to both the API and library and the setting and scheme. Reverse traversal excludes independent verification. Explain evidence even when there is no finding.

## 2 · Export the static graph

**Storage and limits approved.** `scan --inventory-json --crypto-graph` emits [inventory v1](../../architecture/INVENTORY-REPORT-V1.md), `crypto-graph.v1.json` and `crypto-graph.html`. Limit JSON to 16 MiB, nodes and relationships to 10,000 each and traversal depth to 32. Keep the inventory SHA-256, version, input-local IDs, nodes, relationships, evidence and stop reasons. Disclose truncation and reject invalid references, mismatched inputs and failed output.

- Resolve relationships from selected snapshots in the [scan-local collector](../../../crates/pqc_scan_detectors/src/source_facts/graph.rs). Validate display names, positions and references in the [graph document](../../../crates/pqc_scan_core/src/crypto_graph/document.rs) before [report output](../../../crates/pqc_scan_report/src/crypto_graph.rs). The [CLI](../../../crates/pqc_scan_cli/src/main.rs) owns opt-in and destinations. Keep defaults and existing `--format all` behavior unchanged.
- Include the digest of the inventory generated alongside the graph, scope, versions, points, relationships, evidence and inspection status. Validate destinations and evidence references. Reuse observation and finding IDs where available. Keep ordering independent of input enumeration and parallelism.
- Persist the traversable graph. The [JSON example](../../domain/to-be/object-models.md#v07) shows a selected path excerpt. Exclude full source and secrets. Distinguish partial analysis from write failure and withhold failed output sets.

**Exit criterion.** Verify DT30–DT32 using the JSON from each corresponding input. Safely handle duplicate IDs, invalid references, incompatible versions and oversized input. Enabling graphs preserves existing finding and inventory semantics.

## 3 · Inspect paths and evidence in HTML

Review existing [HTML presentation](../../../crates/pqc_scan_report/src/html_report.rs) and protection. Build an offline view using the same relationships as JSON. Initially show the neighborhood of the selected point and expand in either direction on demand. Traverse only exported relationships in the browser and check results against the core traversal.

- Search by scheme → select ALG → trace backwards → open evidence for `signToken → ALG`. Exclude unrelated `verify.ts`. Show `sign.ts:4`, the import at `sign.ts:2` and `config.ts:1`.
- Follow callers forward to the API and setting. Keep arrows in dependency direction. Make the same paths available in a list and distinguish exclusion, unsupported inputs, read failure, partial inspection and unresolved references.

**Exit criterion.** Check English and Japanese, narrow screens, keyboard access and offline use in a real browser. Paths, evidence and stop reasons agree with JSON. Without declarations the business use count stays unknown.

## 4 · Add business declarations and use assessments

Use the [existing declaration workflow](../../user/SAVED-EVIDENCE.md). Allow the [assessment command](../../../crates/pqc_scan_cli/src/assess_command.rs) to load an optional graph matching the inventory. Preserve the static graph and write the enriched result separately. Older inventories alone still support existing assessments. Explain when a new scan is necessary to obtain missing paths.

- Validate inventory digest, scope, versions and reference integrity. Matching digests alone cannot authenticate declarations. Reject input mismatches and invalid references. Defer ambiguous site attribution even for valid declarations. Never recollect source during saved-input assessment.
- Show declared callers and edit sites from `links` alongside static paths. Keep intermediate calls visible even with direct site declarations. Use existing assessment counts and confirmations without reevaluating them in the view. Distinguish a partner contact from a verification use.

**Exit criterion.** Check [SC04 and SC05 variations](../../domain/to-be/scenarios.md#v07) in HTML and JSON. Trace forward from USE1. Only initial send is confirmed in production. Removing confirmation alone leaves two registrations and zero confirmations. Removing all declarations leaves the actual count unknown. Preserve both sides of conflicts. A declaration alone cannot establish a direct call for dynamic retry.

## 5 · Integration and completion

| Area | Planned verification |
|---|---|
| Analysis | Extend [cross-file coverage](../../../crates/pqc_scan_detectors/tests/cross_file_signing.rs) in JS and TS with aliases, reassignment, shadowing, multiple calls per line, cycles, convergence, dynamic choice and cases below, at and above limits. |
| Safety | Check paths outside scope, exclusions, symlinks, failed reads, mid-scan changes, oversized input, display escaping and absence of secrets. No target execution, package resolution or network access. |
| Compatibility | Run regressions for [use assessment](../../../crates/pqc_scan_core/tests/migration_uses.rs), [inventory diff](../../../crates/pqc_scan_core/tests/inventory_diff.rs) and [CLI](../../../crates/pqc_scan_cli/tests/migration_assess.rs). Compare existing schemas, IDs, order, references, defaults, exit codes and public APIs to baseline. |
| Load | Compare time, peak memory and output size with and without graph generation for the five files, many callers and over-limit input. Check for unintended truncation against the stage 0 baseline and approved size and count limits. Time and memory are observations only. |
| Workflows | Exercise opted-in scan, exploration without declarations, export and reload, then forward tracing with declarations. Apply [browser requirements](../../agent/REPORTS.md) and synchronize both README and user guide languages. |

Follow [verification requirements](../../agent/VERIFICATION.md) on final source with the pinned toolchain. Run targeted tests, `cargo fmt --all`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --workspace` and affected optional configurations. Record revision, changes, configuration, commands, exit results, measurements and browser evidence. Obtain independent assessment of implementation correctness and test adequacy. Outstanding required checks keep work unfinished.

**Stage 0 measurement.** Baseline with default KB, one thread and the five files yielded 12 findings and 12 observations across two scheme specification sites. Initial send, retry and the shared signer already have reference findings. Add evidence linking calls and settings to definitions and identifying the verification specification.

**Implementation boundaries.** [Export and exploration](../../user/REPORTS.md#crypto-graph) use a new output directory on Linux or macOS. Inspect up to 512 files, each with limits of 64 KiB, 100,000 syntax nodes and 128 calls and stop sites combined. The view allows 200 expansions. [Reassess declarations](../../user/SAVED-EVIDENCE.md#crypto-graph) with the same inventory and static graph. The payment fixture has 12 findings and 9 static relationships. Two declarations bring the total to 11 relationships, with 1 of 2 registered uses confirmed in production.

<a id="phase-6"></a>

## Phase 6 · Practical OSS coverage

| Frozen input | Commit | Scope | API before → after | Cross-file before → after |
|---|---|---|---:|---:|
| [TryGhost/Ghost](https://github.com/TryGhost/Ghost/tree/7b3f73c0e7150bdd0356c9c8fc58e351ecd0902e) | 7b3f73c0e715 | scheduling, token-service (3) | 1/4 → 4/4 | 1/1 → 1/1 |
| [GetStream/stream-js](https://github.com/GetStream/stream-js/tree/574a79ae15c6d35087a501b8e33b92109c45181b) | 574a79ae15c6 | src (17) | 2/2 → 2/2 | 1/12 → 12/12 |
| [freeCodeCamp/freeCodeCamp](https://github.com/freeCodeCamp/freeCodeCamp/tree/dd51e1b48481a016bacfa367f84e33241cf63a83) | dd51e1b48481 | tokens.ts, user.ts | 3/3 → 3/3 | 0/2 → 0/2 |
| [nestjs/jwt](https://github.com/nestjs/jwt/tree/a934461511e5370464760698cf813ec6b8743289) | a934461511e5 | lib (8, excluding specs) | 0/4 → 4/4 | — |
| [strapi/strapi](https://github.com/strapi/strapi/tree/384e51578c1bbdaecb128a4281f4ba044b330101) | 384e51578c1b | jwt.js, verify-jwt-with-jwks.js | 0/3 → 3/3 | — |
| [firebase/firebase-admin-node](https://github.com/firebase/firebase-admin-node/tree/797da363c185ede494363fe9f10cc010b6ff8ea7) | 797da363c185 | jwt.ts | 0/1 → 1/1 | — |
| [Vonage/vonage-node-sdk](https://github.com/Vonage/vonage-node-sdk/tree/4436bd546818899a3c5b366bc931b8c9f8eca074) | 4436bd546818 | tokenGenerate.ts, verifySignature.ts | 0/2 → 2/2 | — |

1. **P0** Match findings to graph evidence using original positions and IDs. Show unmatched evidence separately in HTML and disable empty starting points. Never create relationships solely from observations.
2. **P1** Cover local constants, option objects and shorthand, then class methods and callbacks, then CommonJS, destructuring and verification. Include negative cases for overrides, shadowing, dynamic references and ambiguous targets.
3. **P2** Filter stops by file and reason. Separate the visible paths from the overall scope and distinguish API imports from call sites.

**Reassessment.** Hold input files, labels, default KB, rules, two threads and repository scopes fixed. Match 19 API calls and 15 direct cross-file calls by site, target and evidence. Compare correct, incorrect and missing links. Check four decode controls, scheme specifications, stops, legacy findings and rendered English and Japanese HTML. Distinguish file coverage from path coverage. Conclusions apply to this sample.

### Reassessment results

We applied P0, P1 and P2 in order and checked the same 35 unmodified files against the original labels. Each denominator counts call expressions. We checked the nearest enclosing function, method or callback, the location and API name, and the import and definition sites for direct calls across files. A dash means there were no labelled calls in that category.

| Category | Traced | Missed | Incorrect links |
|---|---:|---:|---:|
| Sign | 6/12 → 12/12 | 6 → 0 | 0 → 0 |
| Verify | 0/7 → 7/7 | 7 → 0 | 0 → 0 |
| Cross-file | 2/15 → 13/15 | 13 → 2 | 0 → 0 |

- Relationships increased from 12 to 56, comprising 32 calls, 14 imports, nine scheme specifications and one setting read. The number of API sites linked to explicit schemes rose from 0/19 to 8/19. One verification list contains two schemes. The other eleven calls have unresolved settings. All four `decode` controls stayed separate. All 51 findings and the inventory matched after mapping run-specific IDs. Stops fell from 54 to 36. A resolved API with unknown settings can still produce a stop.
- Ghost's `HS256` led back through `opts` to `getSignedAdminToken` and `buildSignedJob`. Eleven of GetStream’s twelve calls share a callee. A later spread can override a value, so that setting remained unresolved. Scheme name occurrences were not a recall denominator.
- At lines 249 and 901 in freeCodeCamp's `user.ts`, the import names `tokens.js` and the sample contains `tokens.ts`. We kept those definitions unresolved. A future extension should require evidence for substitution and test conflicting files.
- We checked search, reverse traversal, evidence, stop filters and unmatched observations in rendered Japanese and English reports. The payment example retained two registered uses and one confirmed use. The OSS cases had no declarations. Results are limited to this sample.

## Additional source languages (16 December 2026)

Phase 0–6 measurements retain their original JS/TS scope. The [language-specific coverage](../../user/REPORTS.md#crypto-graph) now includes Java, Go, Python, Rust, Ruby, PHP, C#, C and C++. Use the [multi-file cases](../../../crates/pqc_scan_detectors/tests/fixtures/graph-languages.json) to check generic detections, direct and reverse paths and reassessment separately. Preserve DT30–DT32 for independent specifications, unresolved dispatch and undeclared use counts.
