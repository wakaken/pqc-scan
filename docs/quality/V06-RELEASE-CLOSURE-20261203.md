# v0.6 release closure — 2026-12-03

**Verdict: READY for the original v0.6 scope.** All ten acceptance criteria and
roadmap phases 0–6 are satisfied with applicable evidence. Final implementation
and independent test reviews are approved. Publication remains a separate action.

This report supplements the preserved [readiness audit](V06-RELEASE-READINESS-20261203.md)
and [consumer audit](V06-CONSUMER-CLOSURE-20261203.md). Their earlier NOT READY
judgments describe earlier source and remain intact. The governing scope is the
original [roadmap](../roadmap/v0.6/ROADMAP.md),
[design](../roadmap/v0.6/KB-DESIGN.md),
[baseline inventory](../roadmap/v0.6/CURRENT-STATE.md) and all ten acceptance
criteria in [task088](../../tasks/088/task.yaml). No criterion, truth label,
quality threshold or historical task status was changed to obtain closure.

Evidence root: [kb-release-closure-20261203](/Users/waka/development/pqc/pqc-scan-evidence/kb-release-closure-20261203).
The complete earlier evidence state, including rejected probe receipts, is also
retained in the independent-inode APFS snapshot
[kb-release-closure-before-receipt-finalization-20261203](/Users/waka/development/pqc/pqc-scan-evidence/kb-release-closure-before-receipt-finalization-20261203).
No pstack, publication, tag, push or commit was performed.

## Closed implementation gaps

| Gap | Final behavior and proof |
| --- | --- |
| B1: active SSH/TLS classification tables | Active probes query the selected immutable snapshot. SSH uses the canonical saved-protocol binding and shared construction claim; extra descriptors supply origin/reference only. TLS uses the same exact numeric-ID/registry-name binding as saved input. Opaque registrations, unavailable/draft/conditional records, real loopback TLS and SSH, and 20 frozen legacy candidate cases are covered. Fixed supported handshake implementations and parser limits remain code. |
| B2: active RFC source table | Current saved TLS/SSH assessments obtain F07–F10 edition/clause/URI/scope through selected-KB source descriptors and trace their records/citations. The old public source API borrows frozen compatibility descriptions from bundled data. Its historical text is explicitly implementation evidence, not current scientific admission. Four local advisory-model descriptors remain code-owned. |
| B3: unintended bundled initialization | Selected saved-input assessment/validation and selected TLS certificate parsing no longer prepare the unrelated bundled snapshot. Fresh-process tests exercise all four saved formats and real TLS; an intentional bundled-initialization negative control proves the observer can fail. |
| B4: invalid new receipt coverage value | Final official-schema checks caught a probe receipt value outside the existing v1 enum. The writer now uses the existing observation-path coverage class. Rules/evaluation remain null, and actual consulted records and writer-captured output bytes remain exact. The schema was not expanded. A direct official-schema regression and a rejected unknown-coverage mutant were added. Both successful and refused-endpoint CLI outputs pass. |

F07's current TLS provenance was also corrected from the historical RFC9846
label to RFC8446, August 2018, with exact applicable clauses and pinned primary
bytes. [source-correction-ledger.json](/Users/waka/development/pqc/pqc-scan-evidence/kb-release-closure-20261203/source-correction-ledger.json)
separates that correction from the deliberately frozen public v1 description.

The initial 3,230 record objects are unchanged. Forty-one additions were admitted
only after independent review of their exact draft hashes: two implementation
source records, 17 frozen legacy descriptions, four current RFC descriptions,
16 SSH origin/reference descriptors and two construction facts. X448 and
sntrup761x25519 gain construction only; quantum exposure, purpose and parameter
knowledge are not invented. The package has **3,271 verified records, zero drafts
or rejected records, and 110 declared files**. Verified compatibility
transcription is not conflated with primary scientific evidence.

## Source and artifact identity

HEAD remains `f839cc796b0b347989ad7a0d7925d3ab8dfe6709`, with the existing and new
uncommitted changes. HEAD alone is not the tested source identity.
[final-source.json](/Users/waka/development/pqc/pqc-scan-evidence/kb-release-closure-20261203/final-source.json)
binds 514 product/build/test/data/schema inputs and the affected documentation.

| Artifact | SHA-256 |
| --- | --- |
| Selected KB | `46b6636b9c905f3879021ba5c70d28df906d01cc43d20e723ab0dbda98174954` |
| Static release executable | `1be32ff5a8f6b454938306e91e9d1fed3a02a113151ccfe900b969e8d11fa9cc` |
| Network release executable | `acc0071842fc1572e6ab50743339f0966e9c4427192cb0ec6ec96a8189e85982` |

The final receipt correction changed one feature-gated CLI string and its CLI
regression helper. The static executable is byte-identical before/after that
correction. The executable used by the final 185 CLI tests is byte-identical to
the retained network release executable. These are checked facts in
[receipt-fix-applicability.json](/Users/waka/development/pqc/pqc-scan-evidence/kb-release-closure-20261203/receipt-fix-applicability.json),
not assumptions based on HEAD or a nearby target directory.

## Original acceptance criteria

The criteria below retain the original task088 meaning. Evidence references
include preserved original construction work and the fresh closure checks.

| AC | Original requirement | Implementation and applicable evidence | State |
| --- | --- | --- | --- |
| 1 | Immutable pinned upstream bytes/schemas separate from curated knowledge | Original CycloneDX commit `5fee6af48d43c751dc6a5b31138f06af2b10bac5`, acquired bytes and schemas retained; upstream manifest entries unchanged; final offline publication validation and package checks pass. | PASS |
| 2 | Usable seed covering every existing knowledge use | Original 33-file/889-candidate ownership accounting and field-scoped admissions retained. All 139 rule descriptors and 20 original handler bindings are accounted for; the reviewed Ruby correction is binding 21. B1/B2 residual consumers now use canonical KB data. This is initial-use coverage, not complete library-history or universal algorithm support. | PASS |
| 3 | Independently verified formal knowledge, exact provenance, unknowns preserved | Original admissions preserved; 41 new exact-hash admissions independently accepted. Current and legacy provenance authorities are separated; draft/expired/missing/conditional records cannot restore bundled facts. Unknown quantum/purpose/parameters and independent classical concerns remain distinct. Publication validation and independent semantic oracles pass. | PASS |
| 4 | Independent immutable Rust API; no mutable global selection, online lookup or executable data | Per-run borrowed/Arc snapshots, strict bounded loader and pure queries remain. New APIs borrow/retain the selected snapshot without leaked strings; fresh-process saved/TLS isolation tests and a working negative control pass. | PASS |
| 5 | Move knowledge tables out of consumers; generated rules are derived | Original migrations plus B1/B2 closure remove the remaining active descriptive tables. Shared construction and protocol/source descriptors own facts; local model contracts, parsing, syntax/binding/privacy and concrete implemented crypto profiles remain code as specified. Thirteen exported rule files are byte-identical to the checked-in generated defaults. | PASS |
| 6 | Preserve parser/privacy/resource/assurance/identity/custom-rule/public-API/output contracts; review amendments | Original reviewed assessment-v2 and Ruby API narrowing remain the only relevant accepted amendments. Public static-returning APIs/types remain; old SSH candidate JSON and field order are frozen. Final schema, reference, stable-ID, privacy, custom-rule, feature and actual assurance checks pass. Default probes retain three outputs; only explicit new `--kb-dir` adds the receipt. | PASS |
| 7 | Same hashed executable with data-only changes across detection/normalization/assessment/presentation | Existing Java Ed448, AES mode/size, DER OID/shape, capability/version, migration and unsupported-adapter demonstrations remain in the final data-update suite. New opaque SSH and source-edition/draft/absence cases use the same hashed CLI without rebuilding between A/B runs. All 48 network data-update cases and the complete 185-test CLI suite pass. | PASS |
| 8 | Offline selection/validation/version/provenance/package/reviewed maintenance | Explicit KB selection and immutable web-session capture remain; CLI and probe selection use the reviewed local cache policy. Five actual static/export/cache workflows bind the exact KB digest and published bytes. Two deterministic package variants verify, install and run offline; paired guides and the reviewed maintenance/diff procedure remain. | PASS |
| 9 | Applicable final-source checks, CLI/schema/browser/OSS regression and independent reviews | Execution checks below pass; final implementation review accepts B1–B4. Browser records are complete. Final independent test review accepts this matrix and the final applicability record. | PASS |
| 10 | Exclude new agility assessment, dependency graphs, syntax/protocol analysis, hosted distribution and full automation | No such feature was implemented. Probe metadata reuses existing parsers/handshakes; no new wire algorithm is enabled by data. Held performance measurements and disabled CI were not activated. | PASS |

## Roadmap phase reconciliation

| Phase | Exit evidence |
| --- | --- |
| 0 | Original independent develop baseline/setup and explicit compatibility decisions remain in task088; no other worktree's v0.6 implementation was imported. |
| 1 | Strict loader/API/cache regressions, immutable snapshots, positive/negative authoring cases and 66 final knowledge tests. |
| 2 | Original pinned seed/admissions plus 41 exact-hash additions; all old record objects unchanged; 3,271-record publishable package. |
| 3 | Original detection/normalization migrations, all rule/handler ownership and generated-byte checks; original data-only demonstrations and approved Ruby correction retained. |
| 4 | B1/B2 close protocol/source consumers; shared facts, unknowns, source authorities, migration and bilingual messages remain tested. |
| 5 | Explicit selection, actual receipts, fresh cache miss/hit correctness, same-byte repeat packages and offline installation. |
| 6 | Applicable Rust/feature/CLI/schema/quality/browser checks pass; final implementation and independent test reviews both accepted. |

The detailed prior ownership matrices remain in
[kb-consumer-closure-20261203](/Users/waka/development/pqc/pqc-scan-evidence/kb-consumer-closure-20261203).
Ownership of 889 lexical candidates is not represented as 889 independent new
scientific admissions. Existing primary-source construction and current consumer
closure are separate, complementary evidence.

## Executed checks and evidence reuse

- Final default workspace: **1,226 passed, three ignored supervisor workers**.
  Final default code/executable remains applicable after the feature-gated receipt
  correction; no failed retry is counted as success.
- Full all-feature workspace: **1,290 passed**, with four supervisor workers and
  one installed-OpenSSH integration marked ignored in that run. The supervisor
  workers run through their bounded parent harnesses. The installed OpenSSH test
  was separately executed successfully for classical and hybrid offers, with
  only message type 20 and zero authentication requests.
- Later deltas to that full feature checkpoint were a private constructor's
  runtime cfg, test changes and the CLI receipt correction. The cfg is active in
  all-feature builds, so the implementation path is unchanged. **66 knowledge
  tests and all 185 CLI tests** pass on the final affected inputs; real selected
  TLS/saved isolation behavior and unchanged non-CLI component results remain
  source-applicable. This is explicit scoped reuse, not a claimed fresh 1,290-test
  run after every later edit.
- Final fmt, default/all-feature all-target Clippy (`-D warnings`) and both release
  builds pass with Rust1.93.1, locked/offline dependencies and isolated target
  directories. Authoring/independent semantic checks pass 13 tests; affected JS
  checks pass. No third-party dependency version changed.
- **56 actual documents** pass official schemas with network retrieval disabled.
  All selected assessment/sidecar digests directly match the actual validated
  snapshot. Writer-captured artifact byte lengths/hashes are checked, including
  normal and refused-endpoint probes. Five legacy CBOM/dependency projections
  and the complete CycloneDX1.7 projection preserve meaning and references.
- Source catalog metadata correctly grows from 265 to 267 editions, exactly the
  two independently admitted implementation sources. Every old edition is
  unchanged, exact arrays are independently reconstructed from each KB, and the
  actual static consulted trace remains identical. The field is not discarded
  to force equality. Stable assets/relationships and assessment ID derivations
  are checked; only documented clocks, valid run-local IDs and actual KB metadata
  changes are normalized.
- Two package variants, all archive member checksums, repeated archive bytes,
  installed binary hashes, publication validation, offline scanning and actual
  feature help pass. These are unsigned local macOS/aarch64 artifacts; publication
  and signing were not part of this work.

Commands, configurations, source receipts and exits are in
[final-check-commands.json](/Users/waka/development/pqc/pqc-scan-evidence/kb-release-closure-20261203/final-check-commands.json),
[receipt-final-check-commands.json](/Users/waka/development/pqc/pqc-scan-evidence/kb-release-closure-20261203/receipt-final-check-commands.json),
[output-verification.json](/Users/waka/development/pqc/pqc-scan-evidence/kb-release-closure-20261203/output-verification.json)
and [package-install-verification.json](/Users/waka/development/pqc/pqc-scan-evidence/kb-release-closure-20261203/package-install-verification.json).

## OSS and accuracy scope

The original **27 primary and eight comparison** repositories retain their exact
population/pins, historical input/output bindings, original labels and inspection
states: **31 Partial, four Complete**. They are reused historical executions,
not 35 new scans or complete ground truth for every finding. The authoritative
35-entry cache registry and separate 98-entry repository catalog retain separate
raw hashes and are not confused.

Reuse is justified by all 3,230 old objects and upstream/rules remaining exact,
new probe/saved-source paths being unreachable in default static scanning,
the DER change only avoiding unused bundled initialization, and zero matching
assets for either new construction subject among 133,757 historical assets.
The test reviewer independently checked these conditions. Fresh final-executable
static/trace/schema checks and relevant DER regressions corroborate the unchanged
paths. See [oss-evidence-reuse.json](/Users/waka/development/pqc/pqc-scan-evidence/kb-release-closure-20261203/oss-evidence-reuse.json).

The original 57 nominal units and 12 annotated token intervals were freshly
rescored twice using the final static executable. Scores and detailed dispositions
are exactly equal to the preserved earlier result. Raw source-API tuning remains
TP14/FP1/FN0/TN6; the exposed holdout remains TP3/FP0/FN0/TN2; external12 remains
TP6/FP0/FN0/TN6. The Python import at alias.py:1 retains the original raw-score FP:
its real static import reference lies outside the line-2-only annotation. Labels
were not changed and a real import was not suppressed to improve the score.
Out-of-scope predictions, ambiguous and unsupported units remain explicit. These
are scoped observations, not population precision or fresh independent holdout
claims. [accuracy-comparison.json](/Users/waka/development/pqc/pqc-scan-evidence/kb-release-closure-20261203/accuracy-comparison.json)
binds the unchanged truth and actual outcomes.

The earlier loading optimizations 1–3 remain implemented and covered. Their
historical timing/memory results remain in the previous reports; no new timing
claim is made for the expanded seed, and held performance runs remain held.

## Actual browser acceptance

Actual Chrome observations cover six source-bound reports: Japanese saved TLS,
English saved TLS, real TLS/SSH probe results, failed TLS and static inventory
assessment. Eight JPEGs and AX excerpts retain desktop 1484×1129 and narrow
390×844 observations. Page width fits; unknown urgency remains unknown, SSH
advertisements remain unauthenticated, failed TLS does not invent verification,
and expanded field tables show classical/hybrid classifications correctly.

Keyboard Enter/Space opens disclosures; Escape closes the evidence dialog and
returns focus to its trigger. After stopping only the own loopback HTTP server,
the already loaded report still switches language/theme and opens details with
Enter. The server was then resumed, viewport overrides reset, Japanese/light
restored and the visible tab retained. The first quoted-JSON text predicates were
inapplicable because technical details render as table cells; corrected actual
AX cell excerpts are preserved rather than claiming absent values were present.
No application console errors were observed.

The changed F07 edition is verified in actual JSON/trace/schema output; it is not
claimed to be a newly visible paragraph in the HTML. Evidence:
[browser-evidence-index.json](/Users/waka/development/pqc/pqc-scan-evidence/kb-release-closure-20261203/browser-evidence-index.json),
[browser-observations.json](/Users/waka/development/pqc/pqc-scan-evidence/kb-release-closure-20261203/browser-observations.json).
Visible report: [local inventory assessment](http://127.0.0.1:49492/inventory-ja/migration.assessment.html?theme=light&lang=ja).

## Independent review and retained unsuccessful attempts

Implementation correctness/data admission: `/root/remediation_review`, assigned
`codex:gpt-6.1-sol@high`, accepts B1–B4 in
[implementation-review-final.md](/Users/waka/development/pqc/pqc-scan-evidence/kb-release-closure-20261203/implementation-review-final.md).
Its earlier receipt-schema oversight is explicitly corrected in the preserved
addendum. Test adequacy and evidence applicability: `/root/kb_cache_test_review`,
assigned the same model/effort, accepts this final matrix in
[test-review-final.md](/Users/waka/development/pqc/pqc-scan-evidence/kb-release-closure-20261203/test-review-final.md).
Neither reviewer authored the product changes or delegated their review.

Unsuccessful attempts remain separate: an initial source-channel validation
omission, SSH fixture banner/serialization issues, a count assertion requiring the
41 admitted additions, and the real probe receipt schema mismatch were resolved.
Disk-full link attempts, one premature retry before archiving completed, and
partial non-executable linker remnants were excluded from success evidence;
finished build outputs were losslessly archived with decompressed SHA checks.
The authority test's first fixture incorrectly changed unrelated algorithm-source
authority; a dedicated descriptor source now isolates the intended boundary and
passes. Verification-helper source-catalog/order and CycloneDX option mistakes
were corrected without changing product schemas, labels or thresholds. Logs,
prior source receipts, rejected outputs and earlier reviews are retained.
