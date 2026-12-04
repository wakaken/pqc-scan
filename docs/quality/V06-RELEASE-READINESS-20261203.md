# v0.6 release readiness and KB loading improvements — 2026-12-03

**Release verdict: NOT READY for the full v0.6 roadmap.** The three requested
loading improvements are implemented. This does not complete the original
requirement to move every existing knowledge consumer to the KB. Active SSH
offer classifications and TLS group classifications still use Rust tables.
Do not publish v0.6 on the strength of the narrower remediation approval.

This is a new audit of the original acceptance criteria, not a rewrite of
task088's historical status or reviews. No commit, push or release is performed.
Pstack was not used, as requested. The worktree starts from
`f839cc796b0b347989ad7a0d7925d3ab8dfe6709` with preserved uncommitted remediation.
All new evidence is in
[/Users/waka/development/pqc/pqc-scan-evidence/kb-loader-release-20261203](/Users/waka/development/pqc/pqc-scan-evidence/kb-loader-release-20261203).

## Implemented improvements

1. **Select before initialization.** CLI scan and server setup load matchers into
   `UnboundRules`, whose private inner state cannot be used for scanning until
   `with_knowledge` binds the selected immutable snapshot. Existing public
   `RuleSet` loading functions retain their bundled behavior. Explicit KB runs
   avoid constructing an unused bundled snapshot during rule loading.
2. **Strict JSON optimization.** JSON-compatible curated documents use the strict
   bounded JSON parser only when scalar semantics agree with the old YAML
   decoder. The original YAML guards remain. Negative zero, unusual Unicode,
   numeric precision, duplicate keys, depth limits and YAML-only syntax retain
   legacy behavior or use the original decoder. This does not convert stored
   files or weaken package validation.
3. **Persistent private cache.** Separate CLI processes and local server startup
   can reuse authenticated typed records and upstream data. Original files and
   actual hashes are checked on every load. Engine/schema/codec or package changes
   invalidate reuse. Cache failures use full validation of the same package;
   source failures never select bundled knowledge. Results, scanned source,
   assessment context and scanned private-key material are not cached.

Cache authority is owner-private, bounded, nonblocking and outside selected KB
and scanned roots. Open-descriptor checks reject unsafe permissions, links and
extended macOS ACLs; writes use a lock and atomic rename. An HMAC key authenticates
local derivative bytes, not their publisher or a compromised local account.
Each hit still checks semantic references and builds indices. Capacity is bounded
without eviction; old engine entries may require manual cache-directory cleanup.
Linux/macOS enable the cache; other platforms retain normal loading.

External `--kb-dir` packages use the cache by default. **Bundled data uses normal
loading by default**, because measurement found disk caching slower for the seed.
An explicit `PQC_SCAN_KB_CACHE_DIR` opts bundled loading in. Any
`PQC_SCAN_NO_KB_CACHE` disables it. `kb info` and `kb validate` remain uncached.
The English/Japanese Knowledge guides document these choices.

## Measured effect and limits

`measurements.json` preserves 48 separate-process samples, three per condition,
using the same 57-file, 25,664-byte example input, formal KB, rules, one thread,
diagnostics, inventory and migration-review-v2. Both executables are preserved
with hashes. No build, test or OSS scan overlapped these measurements. Other host
services remained active; these are local warm-filesystem observations, not cold
storage, large-repository or CI guarantees. CPU is whole-process user+system;
RSS is macOS wait4 peak bytes, not a per-stage allocation measurement.

| Explicit KB, median of three | Before | New, cache disabled | New, miss | New, hit |
| --- | ---: | ---: | ---: | ---: |
| JSON wall time | 324.28 ms | 250.43 ms | 282.93 ms | 247.83 ms |
| SARIF wall time | 313.34 ms | 248.76 ms | 284.03 ms | 247.83 ms |
| All outputs wall time | 366.49 ms | 298.31 ms | 340.23 ms | 297.76 ms |
| JSON CPU | 284.76 ms | 215.26 ms | 235.67 ms | 204.30 ms |
| JSON peak RSS | 123.19 MiB | 121.69 MiB | 138.39 MiB | 136.27 MiB |

The combined selection/parser changes reduce explicit JSON wall time about 23%
and all-output time about 19%. These measurements do not separately attribute
each millisecond to improvement 1 or 2. Cache hits add little wall-time benefit
on this seed and consume more memory; misses add write/round-trip cost.
Bundled JSON was 217.92 ms before, 184.16 ms with new normal loading, 269.56 ms on
cache miss and 238.98 ms on hit. This is why bundled disk caching is opt-in.
The final policy changes only default cache selection, not the measured explicit
override/disabled branches. Final-policy execution bindings are recorded separately.

The final binary adds 12 confirmation processes after all builds/tests finished:
all-output medians are 292.85 ms disabled, 330.05 ms miss and 289.38 ms hit;
bundled default JSON is 178.05 ms. They agree with the earlier direction and
confirm the selected default avoids the measured bundled-cache regression.
See `performance-final-policy-summary.json`. The two sample batches have their
own preserved binaries/source bindings; they are not merged into six repeats.

## Original roadmap phases

The controlling documents are [ROADMAP](../roadmap/v0.6/ROADMAP.md),
[KB-DESIGN](../roadmap/v0.6/KB-DESIGN.md),
[CURRENT-STATE](../roadmap/v0.6/CURRENT-STATE.md) and
[task088 acceptance](../../tasks/088/task.yaml). A later phase cannot waive an
earlier gate.

| Phase | Evidence and current assessment |
| --- | --- |
| 0 — independent baseline/design | Preserved task088 baseline, inventory and concrete compatibility decisions. This request does not recreate or modify the original worktree/history. |
| 1 — loader and immutable API | Implemented in `pqc_scan_knowledge`; bounded strict loading, immutable Arc ownership, invalid/conflicting/reference/schema cases and offline behavior tested. New cache preserves source capture before reuse. |
| 2 — complete verified seed | Substantial admitted data exists: 3,230 records, 106 declared files. **Not complete against every original consumer:** TLS/SSH facts remain separately authored and consumed in Rust. Counts and citations alone cannot close that requirement. |
| 3 — detection/normalization | Snapshot-backed bindings, generated rules and data-only demonstrations cover existing adapters; parser/privacy/identity behavior stays executable code. Prior fixes removed the RSA OID duplicate and other named residuals. This is substantial coverage, not a blanket assertion that every string literal must be data. |
| 4 — assessment/migration/messages | Shared parameter/concern/capability/migration/message queries and v2 output are implemented and tested. **The removal-of-old-knowledge-tables exit gate remains unmet** because active probe classification consumers are not fully migrated. |
| 5 — selection/package/maintenance | Offline explicit selection, captured snapshot, separate actual rule digest, receipts and paired user docs are implemented. Local package verification/install checks accompany the new binaries; no publication/authenticity claim. |
| 6 — integrated quality | Required local checks, same-binary demonstrations, strict output equivalence and independent reviews are assessed with explicit source applicability. Prior source-bound OSS and actual browser evidence are reused only for unchanged behavior. Successful checks do not waive phases 2/4. |

## Task088 acceptance reconciliation

| Original acceptance item | Disposition |
| --- | --- |
| 1. Immutable pinned upstream bytes/schemas | Retained; new loader/cache do not edit source data. Full new record fingerprints match the previous validated YAML loader. |
| 2. Usable seed covering every existing use | **Unmet in full:** active protocol classification mappings remain Rust authorities. |
| 3. Scoped primary-source verification/unknowns | Existing admission/source records retained; no new formal fact admitted by this optimization. Unknown/false/missing remain distinct. This audit does not independently reverify every scientific assertion. |
| 4. Independent API and immutable per-run snapshot | Implemented; no mutable global selection or runtime network update. Server retains the selected snapshot. |
| 5. Move tables out of individual consumers | **Unmet:** SSH `classify` and TLS numeric classification are concrete counterexamples. |
| 6. Compatibility/privacy/resource contracts | Preserved by wrappers and regression checks. The prior user-approved Ruby API restriction and v2 amendment remain recorded; no new rule/storage public contract change is introduced. Cache format is a private disposable derivative. |
| 7. Same executable, data-only demonstrations | Existing demonstrations rerun with the optimized CLI, including positive/negative registration, capability, migration and presentation cases. Cache tests add separate-process reuse and source-change rejection. |
| 8. Offline selection/validation/provenance/package/maintenance | Implemented with local artifact checks and paired documentation; no hosted distribution or automatic updates. |
| 9. Final checks plus independent reviews | See evidence/reuse section and final verification receipt. Approval of the new optimization is separate from full roadmap acceptance; the latter is refused. |
| 10. Excluded new analyses/distribution | No new syntax, protocol handshake, agility analysis, graph, hosted service or automatic update was added. |

## Concrete release blockers

`CURRENT-STATE` explicitly places TLS/SSH reported-name and registry mappings
in shared role-specific identities. `ROADMAP` includes existing TLS/SSH mappings
in the seed floor and requires connecting every consumer and removing superseded
authoring tables. These are not excluded new protocol-analysis work.

- `crates/pqc_scan_probe_ssh/src/model.rs::classify` contains eight active groups
  mapping offered SSH names to classical/hybrid construction and RFC/vendor
  provenance. `OfferedAlgorithms` classification calls this function; it is not
  merely an archived table or handshake implementation.
- `crates/pqc_scan_probe_tls/src/runtime.rs` classifies groups `4587..=4589` as
  hybrid and `23 | 24 | 29` as classical with a numeric Rust match. This is active
  descriptive knowledge, distinct from provider-supported handshake mechanics.

Existing public types with static fields are compatibility constraints to solve,
not evidence of completed migration. Before v0.6 release, migrate these facts and
their active consumers through the selected KB, preserve advertised/negotiated
assurance and public API contracts, add same-binary data-only protocol mapping
tests and unknown/conflict cases, and obtain independent implementation/test
review. Reconcile the rest of the original inventory against actual callers as
part of that closure. Do not move transport code or weaken trust checks to satisfy
the migration count. No additional code changes for these blockers are claimed here.

## Key design-contract checks

| KB-DESIGN contract | Implementation/evidence and boundary |
| --- | --- |
| Sections 2–3: bounded capture, schemas, hashes, admission, references | `loader.rs`, `validation.rs` and knowledge tests retain original capture/identity/semantic validation. Cache acceptance requires the same source-byte digest and supported engine identity; corrupt cache cannot repair invalid source. No partial snapshot or external-to-bundled fallback. |
| Section 4: identity, parameters, ambiguous aliases | Shared `KnowledgeSnapshot` lookup/identity indices and existing normalization tests remain; full record fingerprints and strict native inventory/asset identity comparisons agree. This does not close the separate active protocol consumers listed above. |
| Section 5: supported finite detection adapters | Generated rules and same-executable data updates are retained. `UnboundRules` requires selected-snapshot binding before it becomes a usable `RuleSet`; missing adapters remain validation failures. |
| Sections 6–7: conditional facts, unknowns, purpose and prerequisites | Existing tri-state conditions and assessment/migration tests remain, including prior F1 uncertainty regression. Cache stores no evaluated answers or context. New record equality and full assessment semantic/ID comparison establish unchanged evaluated examples, not universal truth of all KB claims. |
| Section 8: public wrappers, selected Arc, saved inputs and v2 outputs | Existing bundled wrappers remain; explicit CLI/server paths bind selected knowledge. Saved v1 input and v2 output schema/recomputation tests are preserved. The closed context-v1 vocabulary is a compatibility contract, not an invitation to invent support for new families. |
| Section 9: paired messages and provenance | Report/migration machine outputs retain actual catalog/KB/rule identity and consulted trace. Sidecar artifact lengths/hashes are checked against actual published bytes. EN/JA cache guidance agrees; render/frontend code is unchanged. |
| Section 10: privacy and resource bounds | Existing static privacy/canary/resource tests remain. Cache is outside scan/KB authority, stores no findings or scanned text, and cannot authorize disclosure or execute source. |
| Section 11 and appendices: maintenance and finite contracts | No runtime download/admission, executable KB, new public storage schema, adapter vocabulary or context format was introduced. Cache format is disposable and bound to engine/codec. Existing source-adapter limits and original formal source records are retained. |

These are implementation and regression checks against the documented contracts.
They do not replace independent source admission for future KB updates or the
unmet original all-consumer migration gate.

## Verification, reuse and honest scope

Detailed command logs, exact final product hashes, binary bindings, performance
samples, cache artifacts and reviews are retained in the evidence directory.
`output-equivalence-final.json` checks all 60 measured output sets (48 initial
plus 12 final-policy confirmations): strict native
identities, correctly derived assessment/run-local IDs, machine schemas, SARIF
projection, diagnostics, consulted trace and exact sidecar artifact hashes.
Only documented clocks and correctly derived run-local identities are normalized.
All 3,230 record values are identical across the old YAML loader and new
uncached/miss/hit snapshots. Upstream values agree across the new paths.
Other emitted files receive their applicable schema/projection and actual-byte
artifact-hash checks; this is not a claim that HTML, Markdown or CBOM bodies were
each compared byte-for-byte to old output. The original upstream JSON decoding
and the report/detector/frontend consumers are unchanged by this optimization.

The prior remediation's 35 selected OSS results remain 27 primary plus eight
comparison inputs: nine final Ruby-sensitive reruns and 26 scoped historical
executions. All succeeded; inspection remains 31 Partial and four Complete.
These are source-bound comparison evidence, not independently admitted truth for
every finding, not newly executed OSS scans for the cache change, and not proof
of complete source coverage or cryptographic safety. Formal data, consumer
semantics and report/frontend code are unchanged by these optimizations; full
record/trace/output equality supports this scoped reuse. Previously observed
EN/JA desktop/mobile/keyboard/offline browser behavior is reused on the same basis;
the actual server cache/snapshot path is separately tested through HTTP.

Preserved failures include a fixture using an unregistered detection, a Clippy
test-module placement warning, a new opt-in test missing an explicit rule path,
and a full debug build stopped by disk exhaustion. They are not counted as passes.
Losslessly compressed build outputs retain their verified decompressed hashes;
historical binaries and evidence were preserved. Final relevant reruns and their
applicability are recorded separately. No production CI runner was invoked and
held benchmark/disabled CI policy was not changed.

### Final verification status

| Check | Result / evidence |
| --- | --- |
| Final default workspace tests | Passed: 1,215 tests, three expected ignored worker entries invoked by their bounded supervisors. Includes all 46 data-update/cache CLI cases. `workspace-policy-corrected-final.log`, `default-final-test-binding.json`. |
| Formatting and Clippy | Passed final format check, default workspace all-targets Clippy and release all-features all-targets Clippy, with warnings denied. `verification-receipt.json`. |
| Optional feature regression | Earlier full all-feature workspace run passed; final bind-only refinement compiled and 45 then-existing CLI cases passed. The later cache policy is feature-independent; new policy process case passes in the final default suite, and final all-feature compilation/Clippy plus network release/install scan pass. Exact reuse limits are in `reuse-applicability.json`. A fresh final full all-feature test run is not claimed. |
| Release build and packages | Final static/network release workspace builds passed. Both local archives have complete selected dependency notices, verified member checksums, byte-identical repeated preparation and successful isolated publishable-KB validation/all-output scan. Binary hashes match final build bindings. Network command exists only in the network variant. `package-install-verification.json`. |
| Full records and output checks | Old/new 3,230-record fingerprint agreement; new uncached/miss/hit upstream agreement; 60 output sets pass their recorded strict machine-semantic, schema/projection, trace and artifact-hash checks. |
| Implementation review | Approved optimizations 1–3 by independent `/root/remediation_review`, assigned `codex:gpt-6.1-sol@high`; `implementation-review-final.md` plus policy source receipt. Full original-v0.6 judgment remains NO. |
| Independent test review | Separate `/root/kb_cache_test_review`, assigned `codex:gpt-6.1-sol@high`; its final evidence record is `test-review-final.md`. This approval concerns optimization coverage and evidence applicability, and does not waive the original migration blockers. |

Archive-install harness mistakes (initial invalid `kb validate --kb-dir` syntax,
then an incorrect expectation that a static build exposes `probe` and a guessed
exit code) are retained separately. The corrected harness uses the actual
positional command and checks unsupported-command failure for the static build.
Those attempts are not product failures or successful checks. No live network
probe or release publication was performed.
