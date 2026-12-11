# Independent v0.6 Knowledge Base validation — 2026-12-03

**Release decision: hold.** The existing seed and regression tests provide substantial evidence for the migration, but two reproduced extension-path defects violate the required knowledge/logic separation and preservation of uncertainty. An active performance-study consumer also remains on the retired output contract. These are three P2 findings requiring correction and focused independent revalidation before v0.6 acceptance.

This assessment does not alter task 088's historical completion or review records. No production code or official KB data was changed. Audit changes comprise independent semantic tests and a golden-test correction that checks the reference date against the same run's timestamp; the original golden remains intact.

## Scope and decision criteria

The audit evaluates current source against the [original acceptance criteria](../../tasks/088/task.yaml), [roadmap](../roadmap/v0.6/ROADMAP.md), [design](../roadmap/v0.6/KB-DESIGN.md), KB schema and pinned primary evidence. The comparison baseline is develop `04719d48`; the audited HEAD is `f839cc79`. Product execution inputs match the previously tested `48665789` revision; later changes are documentation and review annotations. Exact revisions, dirty changes, executable hashes, commands, configuration and results are in the separate evidence index.

Work was split into three bounded phases: source/semantic and invariant checks; regression and output validation; isolated performance measurements and final reconciliation. Priority was given to false certainty, malformed/unverified knowledge, migration omissions and residual consumer tables. Structural acceptance, scientific truth, inspection coverage and release acceptance are separate judgments.

## Results by quality dimension

| Dimension | Result and limit |
| --- | --- |
| Knowledge accuracy | Independently checked 18 final ML-KEM/ML-DSA/SLH-DSA schemes, 33 public-key/signature lengths, operation roles and publication-date boundaries; checked Shor/generic-search exposure and DSA standards restrictions separately from classical weakness. All pass. All 262 source hashes match retained bytes or exact Git blobs. This establishes provenance consistency and sampled semantics, not a fresh scientific review of all 3,217 records. |
| Completeness | All 139 default rules, 20 source handlers and 7,170 references are accounted for; prior source-bound item dispositions cover normalization, certificate attributes, assessment, protocol/runtime guidance, migration and messages. No new current-seed omission was demonstrated. Conditional updates and RSA identifier additions expose incomplete consumer integration (F1/F2). |
| Consistency | 102 declared files and 3,217 verified records; no duplicate IDs, missing references or digest failures. Controlled conflicts, unsupported capabilities, draft references and invalid packages are rejected. Structural validation deliberately accepts a scientifically wrong but well-typed length; the independent semantic oracle rejects it. |
| Architecture conformance | Immutable offline snapshots and shared queries are implemented. F1 discards an unresolved query result; F2 retains a downstream RSA OID table. Therefore full separation is not established. |
| Data-driven extensibility | All 37 existing fixed-executable data-update tests pass across detection, normalization, assessment, presentation and traceability. Two additional structurally valid synthetic-data counterexamples fail the intended behavior (F1/F2); successful examples do not establish universal extensibility. |
| Regression | Controlled labeled scopes retain their baseline scores. All 35 fresh OSS pairs are comparable; material changes match the source-backed dispositions below. |
| Compatibility | CLI, public API, custom rules, identity, privacy and saved-input tests pass. Assessment v2 output was explicitly approved; saved v1 input remains supported. F3 is an overlooked active caller migration. Output schema, projection and reference checks: all 70 selected before/after output sets pass. |
| Determinism and offline behavior | Both versions repeat stable normalized semantics and finding order on the 57-unit and 12-interval scopes. Explicit local KB controls and generated reports work under network denial; modified bytes and same-byte symlinks fail closed. Collection clocks and run-scoped IDs are explicitly normalized, not claimed byte-identical. |
| Performance | All measurements succeed. Small/medium inputs exceed the existing 2× investigation signals for time and memory; see the measured costs below. Production-profile performance acceptance remains unestablished. |
| Maintainability | Version/provenance, validation, offline selection, authoring controls and reviewed admission procedures exist. Authoring tests pass. Source hashes do not validate a citation's scientific applicability; review remains necessary. F3 prevents the current optional performance study from exercising its intended path. |

Primary semantic criteria include [FIPS 203](https://csrc.nist.gov/pubs/fips/203/final), [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final), [FIPS 205](https://csrc.nist.gov/pubs/fips/205/final), [FIPS 186-5](https://csrc.nist.gov/pubs/fips/186-5/final), [Shor's algorithm](https://arxiv.org/abs/quant-ph/9508027) and [RFC 6194](https://www.rfc-editor.org/rfc/rfc6194). Their scope is preserved: a standardized name, quantum exposure, standards restriction and classical weakness are distinct facts.

## Tests and before/after comparison

| Check | Outcome |
| --- | --- |
| Default workspace | 1,187 passing tests, 126 targets; 3 existing supervisor-only helper entrypoints ignored. Build, formatting and Clippy pass. |
| All features | 1,249 passing tests, 126 targets; 5 explicit ignores, including helper entrypoints and the installed OpenSSH isolation test. Clippy passes. These counts overlap the default suite. |
| Added independent semantic tests | 7 pass, including deliberate wrong-length/wrong-purpose controls and verified-status assertions. |
| Authoring / UI / harness controls | Authoring 6; selected report UI 3; no-performance 11; OSS summary 14; benchmark 27; bounded-process 3 pass. |
| Invalid-data boundaries | 13 controlled package cases produce the expected outcomes; additional exact-byte symlink and benign-byte-change controls fail closed. Synthetic packages remain test-only. |
| Fixed-executable extension | Existing 37 pass; F1/F2 independently reproduce failures without rebuilding Rust. |
| Controlled accuracy | Both versions run twice. All per-group confusion counts and labeled dispositions agree on the 57 existing units and 12 annotated intervals. Existing source-API false positives remain; this is nonregression, not perfect accuracy. |
| Existing 35 OSS repositories | 35 successful paired comparisons (27 primary, 8 comparison). Both versions: 4 Complete, 31 Partial; no inspection-state change. Node uses matched 3,600-second bounds, the other 34 use 600 seconds. Original Node timeouts are retained. |
| Output provenance / schemas | All 70 selected output sets pass official offline schemas and projection checks, with actual bytes rehashed. All 35 current KB sidecars pass trace/source closure and 385 bound-artifact hash checks. |
| Rendered reports | Fresh EN/JA desktop and 390-pixel mobile observations, keyboard/details controls and loaded-page offline operation pass. Prior candidate-dialog journeys are reused only after renderer/content applicability checks. |

The fresh outputs match each version’s previously source-dispositioned outputs after narrowly checked collection-clock and run-identity normalization. Stable asset IDs remain strict; run-derived dependency IDs are independently recomputed. The canonical 35 IDs × two versions are complete. Source bytes and the five material source spans also match. The resulting intentional changes are two real .NET ML-DSA import references added, three unsupported digest-to-RSA-key inferences removed, and three risk-classification corrections affecting 11 occurrences. Advice/limitation copy, stronger masking and collection clocks explain the other fields. There is no unexplained finding-ID churn or existing algorithm-asset removal/mutation in this scope.

The 35 repositories are the existing 27 primary and 8 comparison inputs, all exposed/tuning inputs. The nominal holdout names in older controlled fixtures do not make them new independent holdouts. The 12 external labels concern token intervals in two Rust files; neither those scores nor OSS finding counts establish project-wide precision/recall, actual cryptographic execution or safety. Complete/Partial describes inspection within selected input/configuration boundaries.

## Performance costs

Five alternating baseline/current samples were collected per workload, with the first reported separately in the evidence and four subsequent samples summarized below. Both binaries use debug builds, one scanner thread and the common output workflow. CPU measurements and full ranges are retained in the index.

| Existing workload | Wall median, baseline → current | Ratio | Peak RSS maximum, baseline → current |
| --- | ---: | ---: | ---: |
| Controlled corpus ×1 | 0.292 → 1.043 s | 3.58× | 32.8 → 113.5 MiB |
| Controlled corpus ×8 | 1.061 → 2.343 s | 2.21× | 49.2 → 128.4 MiB |
| Controlled corpus ×32 | 3.991 → 7.031 s | 1.76× | 89.2 → 166.0 MiB |
| 10,000 repeated tokens | 39.442 → 59.617 s | 1.51× | 691.9 → 782.7 MiB |

Small/medium exceed the existing 2× **warm-maximum investigation signals** for both time and RSS. This is observed overhead, not a performance pass. No new release budget is invented. The approximately 4.14 MB KB takes 0.62–0.69 s for repeated explicit loads; the first bundled initialization takes 0.61 s. Diagnostic sampling of the loader shows parsing/validation work. Reusing an initialized snapshot avoids reloading. These measurements support material startup cost; they do not partition all scanning/output cost or prove a memory leak. Output volume also increases. Release-build profiling and an agreed performance budget remain necessary for a broader performance decision.

The current v2 policy workflow also completes five small-input runs (warm median 1.100 s). It is descriptive current-version evidence, not a speed comparison with a different historical policy contract. No measurement overlaps this audit’s scans/tests. Host load is uncontrolled; the first measurement is not an OS cold-cache test, and RSS is child high-water memory rather than aggregate or retained allocation size.

## Findings and correction directions

### F1 — P2: unresolved parameter-rule applicability can become a policy pass

In [core knowledge consumption](../../crates/pqc_scan_core/src/knowledge.rs), the parameter-rule path processes only `Known`; it drops `Unknown(missing_condition_premise)` while independently retaining `parameters_known=true`. A synthetic KB adds a provider condition to the existing AES parameter rule. With the provider missing, the raw query is Unknown but a fully bounded primitive-policy evaluation returns Pass. With the provider present, the same contradictory parameters correctly produce Fail.

The 30 current seed parameter rules are unconditional, so this reproduction concerns an accepted future data-only update rather than an observed misclassification from the present seed. It nevertheless violates the required uncertainty contract. Propagate unresolved applicable parameter knowledge into uncertainty and prevent an unsupported Pass while retaining independently known failures. Cover missing, matching, nonmatching and conflicting premises and known-failure precedence.

### F2 — P2: a fixed RSA OID gate defeats a supported data-only addition

The [certificate detector](../../crates/pqc_scan_detectors/src/certificate_detector.rs) recognizes RSA modulus eligibility through a fixed two-OID list after KB-selected decoding has already parsed RSA attributes. A test-only KB registers `id-RSAES-OAEP` using the existing RSA-integer decoder. The immutable executable parses a 1,024-bit RSA modulus, yet drops `CERT_RSA_1024`; the original `rsaEncryption` control retains it. [RFC 4055 §§1.2 and 4.1](https://www.rfc-editor.org/rfc/rfc4055) supplies the independent public-key encoding criterion.

The fixture changes public SPKI metadata without recomputing the certificate signature; it proves static attribute handling, not certificate validity or trust. The official seed does not currently register OAEP. Replace the downstream OID table with validated descriptor/typed modulus eligibility; preserve invalid, unsupported and non-RSA behavior and existing finding identity.

### F3 — P2: the active performance study still requests retired v1 output

[The task-050 performance study](../../tests/quality/task050/study.py) invokes `migration-review-v1` and expects `scan.assessment.v1.json`. The current CLI correctly rejects this retired output profile. The study fails on its first invocation before collecting any successful performance sample, so existing unit tests do not establish that this study remains usable.

Migrate the current invocation and expected artifacts to v2 while retaining historical v1 readers/evidence. Add a real-CLI smoke test. This is an active tooling migration omission, not a reason to reverse the approved output amendment. The present audit's isolated measurements use the existing measurement helper and a common output contract instead.

## Original v0.6 completion conditions

| Original condition | Independent assessment |
| --- | --- |
| Immutable pinned upstream bytes and schemas | Verified within the retained-byte and loader scope. |
| Usable initial knowledge across existing consumers | Current inventory and regressions supported; update-path completeness limited by F1/F2. |
| Source-backed knowledge; exclude unverified assertions and preserve unknowns | Sampled semantic/provenance checks pass; preservation of unknowns fails F1. |
| Independent immutable offline Knowledge API | Supported by loader/query tests and implementation inspection. |
| Move knowledge tables out of consumers | Incomplete: F2. |
| Preserve contracts, subject to approved amendments | Product regression scope supported; active tooling incomplete: F3. |
| Demonstrate changes through one executable and changed data | 37 positive cases pass; counterexamples F1/F2 prevent general completion. |
| Offline selection, provenance, packaging and maintenance | Commands/provenance verified; prior actual package/install evidence remains source-applicable, with archive hashes rechecked. No fresh installation or publication performed. |
| Final-source tests, features, schemas, browser, OSS and independent reviews | Executed checks pass within their stated scopes; independent implementation and test-adequacy reviews confirm the evidence and the three P2 findings. Release acceptance remains on hold. |
| Exclude new analysis/platform/automation scope | Preserved. |

## Residual risks and release conditions

Hold release acceptance until F1–F3 are corrected and independently reviewed, with their positive and negative regressions and affected integration checks passing. No production or official-data fixes were made in this audit.

This audit does not newly run CI, whole-workspace Miri, a broad fuzz campaign or a dedicated symbolic KB model. Existing formal/bounded-fuzz assets were inspected for applicability; no dedicated KB proof was found, and Miri is not a proof of logical soundness. The focused unknown-propagation counterexample is direct evidence against the relevant invariant.

Browser checks use the Codex in-app browser; its exact build was unavailable, and other browser engines remain unverified. Performance is local debug-build evidence with no controlled host load or true cold-cache guarantee. Existing static/network package installation and richer browser journeys are explicitly scoped evidence reuse. Provenance integrity, tests and observed nonregression do not establish full scientific correctness, universal coverage or release safety.

Detailed reproducible evidence: [audit evidence index](/Users/waka/development/pqc/pqc-scan-evidence/kb-independent-20261203-084904/AUDIT-INDEX.json).
