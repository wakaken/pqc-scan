# v0.6.1 comprehensive roadmap review

Date: 2026-12-08 JST. Scope: existing v0.6.1 implementation, all original RG01–RG30 and C01–C15/21 language-role subcases, acceptance evidence and paired user documentation. This review does not modify product sources, earlier task records or completion decisions, start another numbered task, or authorize release/publication.

## P2 resolution follow-up — 2026-12-08

The user subsequently authorized fixing the P2 below. [The scoped correction](TASK-DISCOVERY-FIX.md) now preserves the089/090historical-only layout while rejecting arbitrary missing definitions and validating every present definition. Fresh original-tree workspace testing passed1339/0with3existing ignored; targeted default/all-feature tests, Python and Clippy also pass. Original review findings and evidence below are preserved as the earlier assessment, not current unresolved status. Final source/command bindings and independent reassessment are recorded with the fix.

## Judgment

The recorded roadmap implementation is substantially complete and supported by applicable final-source evidence. No new blocking product defect or missing mandatory example was identified in this review. One existing repository validation issue was freshly reproduced and remains relevant when interpreting “all checks pass”: ordinary validation against the original task-history tree is not green. The approved selected-source workspace results must not be described as unrestricted original-tree test results.

This conclusion combines current source inspection, original requirement/design/policy correspondence, integrity/applicability checks of retained operation and browser evidence, and new real CLI controls. It is not a claim of exhaustive defect absence, deployed support or new execution of every cryptographic environment.

## Finding

### P2 — ordinary original-tree task-ID validation fails on historical directories

`crates/pqc_scan_core/tests/task_ids.rs:25–27` unconditionally opens `task.yaml` in every immediate task directory. Preserved `tasks/089` and `tasks/090` contain historical records without that definition. The fresh command `cargo test -p pqc_scan_core --test task_ids --locked`, run from the actual workspace with Rust1.93.1 and the existing compatible default cache, exits101 with `NotFound` at line27 (0passed/1failed).

This is pre-existing and was explicitly disclosed in102. It does not demonstrate that the migration guidance is incorrect, and does not invalidate tests whose approved selected-source boundary and frozen inputs are established. It does prevent claiming that the usual root `cargo test --workspace` is wholly green. Before relying on ordinary original-tree validation for integration/release, reconcile the test's definition-discovery boundary with the current historical-record preservation policy. Preserve history and the substantive ID/dependency checks; do not delete old evidence or mask the failure as a pass.

Reproduction: [command/configuration/exit](evidence/20261208-roadmap-review-01/original-root-task-ids.json), [raw log](evidence/20261208-roadmap-review-01/original-root-task-ids.log). No fix was applied and no task was automatically reopened.

## Requirement and implementation coverage

| Area | Original clauses | Review outcome |
| --- | --- | --- |
| Existing engine and KB contract | RG01–RG05, RG13–RG14, RG27 | Existing record kinds, immutable selected snapshot, capability guards, field/resource bounds, admission/diff/date/reference semantics and fixed fixture receipt binding remain present. Same-binary update and stale-binding rejection have applicable actual evidence. |
| Trusted occurrence/project/version routing | RG06–RG12 | Examined occurrence construction and joins, declaration scoping/cache/boundaries, Java provider routing, signature/TLS/configuration paths, future-target condition evaluation and rejection. Missing/conflict/source ambiguity do not become deployment support. Fresh positive/comment/ambiguous/conflict CLI cases agree. |
| Public formats and human guidance | RG15–RG20, RG24 | Public struct compatibility and private bound metadata are retained. JSON/SARIF use canonical machine data; common-help/grouping identity includes private conditions and selected locale data. Source is distinct from reference examples; copy fallback, Markdown and actual browser evidence remain applicable to unchanged renderer bytes. |
| Safety and stable semantics | RG21–RG22, RG29 | Final-source safety evidence covers exclusions, symlink/read/size boundaries, redaction, exports, hostile display and no execution. Existing100→101 compatibility and explicit HEAD→final approved privacy differences remain separate; no blanket normalization of IDs/risk/assurance is used. |
| Resources and checks | RG23, RG25–RG26 | Source-bound timing/RSS/package/report measurements and optional/default/all configuration receipts remain available. The original-tree test failure above is distinct from the approved selected-source passes. No held performance/corpus study is restarted. |
| Integration and documents | RG28, RG30 | All30clauses and15families/21subcases have final applicability mapping and independent technical/terminal assessment. Current bilingual notes distinguish completed work from historical planning and deployment/release claims. |

Critical source paths inspected include `recommendation/{context,project,knowledge,guidance}.rs`, `diagnostic.rs`, knowledge `{migration,selection,loader,remediation}.rs`, Java source routing, bounded configuration/middleware extraction, no-follow project boundary discovery, and report `{guidance_view,grouping,deduplicated,remediation,json_report,sarif_report,compact}` paths. This is a focused critical-path review, not a claim that every line of every detector was individually reread.

All fifteen families retain actual operation evidence for21subcases: Java JCA/BC; Node crypto JS/TS; WebCrypto JS/TS; Go; rustls; Python; .NET; C/C++; Ruby; nginx; OpenSSH client/server; Apache; HAProxy frontend/backend; Envoy downstream/upstream. The [component audit](independent-component-audit.md) identifies exact current operation receipts, fixture/source hashes and positive/negative outcomes. Source-preserving095v3 and renamed middleware100executions are used rather than obsolete earlier variants. Exact executed environments remain provenance, not recommendations to downgrade or proof of arbitrary platform support.

## Fresh execution and evidence integrity

Current product/test snapshot is `0bf94e8ed6efb96e8524d7b3f0a9f98034a826500f2ed4cef2b8247a4a811106`, HEAD `1b97b179c39f4e4409e7799c5dc321e0da249717`, dirty154/585files: exactly the102approved source. All1892indexed102evidence files were freshly rehashed with0missing/mismatched files. The earlier terminal assessment's full-acceptance decision remains present; new findings are assessed above rather than inferred away from that decision.

The fresh normal production CLI binary SHA256 is `b34794c44638fbe07c193b3b54c738e0e8157633fd7e045161356e9da9d8b7de`, guarded before/after. Two actual all-format EN/JA scans inspect77owned static files containing positive counterparts and comment-only versions of all21subcases, explicit include/Host ambiguity controls for nginx/Apache/SSH, and conflicting Python cryptography declarations. Results contain124findings and all21expected `reference.*` action IDs on positive inputs. Negative cases select0concrete actions. EN/JA machine reports match after generated time only. Inputs are never executed and no scanned dependencies are acquired.

See [fresh summary](evidence/20261208-roadmap-review-01/summary.json), [EN command/output bindings](evidence/20261208-roadmap-review-01/cli-en.json), [JA bindings](evidence/20261208-roadmap-review-01/cli-ja.json) and [review integrity binding](evidence/20261208-roadmap-review-01/review-binding.json). New retained artifacts are below20MiB, and the5GiBreserve remains available. Prior reports, metadata, task states and generated evidence were not rewritten.

The unchanged final-source default1330/all-features1396passing tests, optional configurations,94Nodecases, fixed cryptographic operation executions and actual browser/clipboard matrix are reused within their explicitly recorded boundaries. They were not all rerun in this review. No fresh browser session or new renderer change is claimed. The failing original-root task-ID check was actually rerun because it is a relevant unresolved validation concern.

## Material limits and follow-up

Resource growth is real, with no invented post-hoc numeric gate: at200repeated occurrences, JSON-only median process time1.1723→1.8617s and RSS132,087,808→151,199,744bytes; all-format artifacts1,769,224→5,054,835bytes. The single observed all-format serialization phase is approximately10s at200. Complete per-occurrence JSON/SARIF guidance explains substantial growth; shared HTML guidance grows less. These local dev-profile observations do not establish production latency, arbitrary-scale memory behavior or a release benchmark.

All current normal reference recipes remain Conditional because actual user deployments/upgrades are unconfirmed. Recognized syntax/API coverage is deliberately bounded; unsupported aliases, configurations, providers and versions may yield strategy only. Synthetic Matched renderer proof is not actual deployed support. Neither key-exchange examples nor primitive signing imply PQC certificate/host-key/JWT protocol support.

No implementation fix, task status change, commit, push, merge or publication was performed. Recommended next action is to resolve the existing task-discovery validation issue before treating ordinary original-tree validation as a clean integration/release gate. Release preparation and unselected held research remain separate work.
