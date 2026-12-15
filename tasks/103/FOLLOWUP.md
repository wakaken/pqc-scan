# Task103 user-directed follow-up: report information architecture

Status: complete; independent implementation-correctness and test-adequacy assessment accepted the final v6follow-up. This is the user-authorized improvement requested after the original103technical acceptance; original RESULTS/REVIEW/status and their evidence remain historical and unchanged. Latest user instruction explicitly replaces group-level repeated common-plan presentation with one report-wide plan. No new queued task, branch, commit or publication is authorized.

## Intended outcome

Remove repeated common-plan links and blocks from occurrence cards. Keep concrete occurrence-specific checks and reference code at the location. Aggregate code-free generic/shared plans once report-wide using full existing private action/message/supplement identity, retain exact affected occurrences and states, and preserve historical anchors via focusable targets. Reorganize technical copy by labeled fact and table columns; render original ordered steps once, retain semantic labels even where text matches, and deduplicate citations without losing each scope's association. Do not invent advice from detection IDs, remove uncertainty or alter KB/detection/admission/schema/Markdown semantics.

## Copy ownership

Existing curated EN/JA advice is in knowledge/curated/messages/recommendations.yml; rule explanations in knowledge/curated/messages/rules-en.yml and rules-ja.yml; remediation messages/references and capability records elsewhere under knowledge/curated. The YAML files contain structured records (many use JSON-compatible syntax). Core projects selected KB records into actions and applicability. HTML UI labels and structural wording live in compact.rs/js and Japanese fallback copy in japanese.rs. Task103guarded compact constraints currently live in guidance_compact.rs, with frozen body digests in guidance-compact-bindings.json; those digests are not the copy itself. The saved report JSON is a generated export, not the authoring source. No runtime generative AI writes this report.

## Final implementation and evidence

Generic planning is rendered once report-wide. Literal body sharing requires complete equal EN+JA copy/paragraphs, raw priority and typed applicability/role/migration state, and absent typed condition details in both locales. Every exact private entry retains an independent stable binding and exact affected occurrences. The canonical report has10literal plan bodies and22private bindings. Source-specific code-free checks and all reference examples remain local. Repeated representative group introduction text is removed while its source-specific guidance and original evidence remain available.

Technical details use labeled facts and condition tables. Original ordered step multiplicity and semantic labels are preserved. Each condition row retains its exact numbered source associations; citation bodies appear once per action. Complete typed tables replace only the generated duplicate prerequisite projection, with meaningful custom/fallback text retained. Old shared/group/action/full-code anchors resolve to exact focusable destinations, including cold-load native-fragment focus without stealing reader-selected controls.

Pre-correction v5canonical output: `evidence/followup-compat-v5/reports/{en,ja,comments}`; final v6supersedes it as described below. The fixed original input root and same CLI flags are recorded in `followup-compat-v5/raw-comparison.json`. `assessed-comparison.json` explains every raw non-HTML delta: timestamps and run-bound observation IDs with exact bijections/reference paths; SARIF/CBOM/dependency output are byte-identical. Markdown differs only by those original run labels and timestamp. No exports are normalized or overwritten.

`evidence/followup-browser/v5-index.json` binds final page hashes, browser receipts and screenshots. EN/JA final pages reconstruct26reference comparisons across86occurrences each. Actual42browser journeys cover21distinct actions in both locales with exact full before/after text and hunk headers matched to final HTML/JSON. Eight EN/JA/light/dark/1280px/390px views show no global horizontal overflow. Python technical details show21condition rows,5unique citations and no repeated generated prerequisite field. Cold legacy code aliases focus the actual PRE; settled same-hash navigation retains the search and focuses the global plan. The earlier unawaited navigation observation remains recorded as an intermediate attempt.

The final-page no-script CSP control exposes all three sections with no nonfunctional tabs. The cross-origin trap has an actual positive1x1request and restricted0x0result. After only owned control servers stopped, the loaded final document retained locale/theme, filter/global/backlink navigation, independent keyboard tabs and modal Escape/focus behavior. These are scoped CSP/loaded-document observations, not a machine-wide offline or browser-global JavaScript-setting claim.

`copy-native.json` records actual native Chrome OS paste of the804character protected Python after reference including terminal LF on the v3candidate. The copier is unchanged in v5 and the example bytes match final JSON/HTML; this narrow proof is reused explicitly. The IAB clipboard probe did not match and is not a passing OS-copy observation. Original Task103 native permission-denied/unavailable/manual-LF observations retain their original source/browser scope; no new v5branch execution is claimed. Original bounded diff/privacy/edge proofs are reused only for unchanged implementation, supplemented by final full-workspace and static/rendered checks.

The pre-correction v5report was served at62223; final v6is served at `http://127.0.0.1:62224/ja/report.html?lang=ja&theme=light#finding-58-guidance`. User baseline62215and historical62212remain untouched. No signal was sent to historical62210; it was externally observed unavailable. Owned intermediate/control servers and superseded62223are stopped;62224is retained for review.

## Storage and authorized cleanup

The user explicitly approved removal of only14regenerated test executables. `evidence/followup-01/approved-cache-cleanup.json` records exact proposed/verified hashes,420848624bytes removed and before/after reserve. No other cache, historical evidence, report, source or normal CLI was deleted. The initial pending-cleanup state and interrupted/source-changing development receipts are historical; they are not final passes.

The original100MiBretention budget was increased with an explanation before generation to110MiBand then125MiBto retain source-bound v3/v4and final v5correction evidence. Compatible default/all caches are reused sequentially within each configuration; no historical/shared cache cleanup beyond the14approved files is authorized. Final budget/reserve and complete verification matrix are recorded below after checks complete.

## Final acceptance

Final v5source-stable default/all workspace and Clippy passed. Independent correctness/test-adequacy assessment accepted final v6; metadata-only record synchronization is complete. Original Task103RESULTS/REVIEW/task.yaml completion and Task101/102history remain unchanged. Follow-up acceptance does not release v0.6.1; release remains HOLD. No commit/push/publication is authorized.

## Final verification matrix

Pinned Rust1.93.1, offline Cargo, incremental0, dev/test debug0, jobs2and test threads2. Receipts under `evidence/followup-01` retain exact argv/cwd/configuration/timestamps, unchanged before/after source and log SHA256. Final executable/test snapshot: `36c6d3202e6f9c5b0b037308e036d1bf2a0cb7fe6e70fde77b72c9fcecdfe2ec`.

| Receipt | Result |
| --- | --- |
| workspace-v5 |1351passed,0failed,3pre-existing ignored |
| all-workspace-v5 |1417passed,0failed,5pre-existing ignored |
| clippy-v5 / all-clippy-v5 | both exit0, all-target warnings denied |
| fmt-v5 | exit0 |
| node-v5 |99passed,0failed |
| skill-v5 |12passed,0failed |
| build-v5 / normal-build-final-v5 | normal workspace build exit0 |
| compat-v5 / compat-assess-v5 | fixed-input commands and exact delta assertions exit0 |

`normal-binary-final-v5.json` confirms the restored normal CLI SHA256 `b2bc9e2a809e86f3d0c44b7701bf7d39b28ca49bc6397b1e990e162314a5904b` exactly matches the canonical v5producer. Test-config CLI replacement was not relabeled normal. Later changes are documentation/record correspondence only, with final broader source/dirty/link/diff evidence recorded separately. No executable input changed after this matrix.

Follow-up retention measured120308058bytes (about114.74MiB), within explained125MiB; free5663129600bytes exceeds5GiBreserve. Exact unchanged input attachments and only final/baseline live servers are recorded in `storage-inputs-final.json`. No further cleanup was performed.

## Original acceptance preservation in this follow-up

The original17criteria and dispositions remain in `task.yaml`/`RESULTS.md`/`REVIEW.md`. The user's latest explicit instruction overrides only AC09's group-level placement with report-wide common planning, preserving private identities/scopes. This is the current correspondence, not a relabeling of original evidence as a fresh run.

| AC | Current disposition and applicability |
| --- | --- |
|01| Preserved: independent three-tab cards; final workspace/Node and actual final views/navigation. |
|02| Preserved: source capture/redaction/position logic unchanged; final workspace privacy/source tests. |
|03| Preserved: diff implementation unchanged; final default/all edge/reconstruction tests,26static reconstructions per locale and42actual case journeys. Original distant-edge rendered observations remain scoped historical proof. |
|04| Preserved: original applicability/alternatives/cautions remain; final condition rows and global priority/state tests. |
|05| Improved: typed scope/predicates/ranges and exact source associations remain in the table; private conditions never body-share. |
|06| Improved: reason/prerequisite/caution/validation labels and original step multiplicity retained; only generated duplicates represented fully by tables are omitted. |
|07| Preserved: unchanged explicit full-reference/copy path,99final Node cases; native OS copy reused only for identical copier/example bytes, original manual/denied/unavailable proof scoped separately. |
|08| Preserved: unchanged diff boundaries and honest missing/custom/no-example states; final workspace edge and local code-free negative tests. |
|09| User override implemented: common generic plans once report-wide; exact private/locale identity bindings, exact occurrence scope, specific checks/examples/alternatives retained locally. |
|10| Preserved: final actual cold/loaded legacy alias, same-hash, filtered global, backlink/page/back and locale journeys;99Node cases. |
|11| Preserved: final8views, actual keyboard/independent cards/modal focus, no-script CSP readable sections. |
|12| Preserved: protected inputs/safe rendering/bounds unchanged and final privacy/hostile-input tests; real cross-origin positive/negative control and server-stopped loaded actions, no broader restriction claim. |
|13| Preserved: all21distinct language-role examples in42final browser journeys, exact final reference text/hunks; code-free source-specific checks stay local. |
|14| Pass: final fixed-root raw exports and exact volatile/reference assessment, identical canonical normal CLI producer. No scanner/KB/schema/selection changes. |
|15| Pass: final source-stable matrix and v6affected reassessment accepted by the independent reviewer; see FOLLOWUP-REVIEW.md. |
|16| Final v5index binds real8views/42cases/navigation/restriction receipts and before/after captures. Original unchanged edge/copy branch evidence reused with explicit limits. |
|17| Paired guides and verification map updated; final report62223shown right-panel. Follow-up records, independent acceptance and paired metadata synchronized; release HOLD preserved. |

## Final v6no-reference preservation correction

Independent review identified that all-generic location cards retained their specific rule hint but lost the explicit no-reference state required by AC08. Latest user authorization overrides AC09placement only, so this omission was corrected. Such cards now show exactly one concise localized no-reference sentence beside the existing specific hint, without repeating common plans. No other rendering/selection behavior changed.

The first report-v6/all-report-v6 attempts failed because their test mistakenly expected the all-generic branch on an existing mixed-action fixture. Those receipts remain failures. The original mixed-action test was restored; a dedicated fixture truncates to the generic action and verifies both EN/JA, two cards, specific hint, exactly one no-reference sentence and no repeated shared-step text.

Final v6source: `9c6ceb5827c610b9b5d957b3c67dfb626c89fa30186e490a1086f8f6de5cab3d`. `v6-final-index.json` binds eight final source-stable exit0receipts: all17compiled report test artifacts in both compatible workspace feature graphs (126passed/0failed/1pre-existing ignored each), default/all-target Clippy with warnings denied, formatting, normal workspace build, fixed-root real CLI compatibility and exact raw-delta assessment. The helper does not execute report doctests; their previously0cases are unchanged. V5full-workspace/Node/helper cases remain explicitly scoped evidence for unchanged inputs; the final correction has fresh affected report/configuration coverage.

Final normal CLI SHA256 `faa646ca5782867ab92a8f0ffe0fbe353c87f2201abb083fb347f51114e0e5b7` matches the exact final producer in `followup-compat-v6/raw-comparison.json`. Final canonical reports are `evidence/followup-compat-v6/reports/{en,ja,comments}`. `v6-exact-html-delta.json` proves the entire EN/JA/comments HTML differs from v5only by the exact generated time elements and added no-reference paragraphs. Embedded scripts/styles/reference code/diffs/condition tables/IDs/anchors are byte-identical. The static verifier again reconstructs all26pairs across86occurrences per locale; comments retain25occurrences/no examples.

Actual final EN/JA changed-card observations and screenshots are `followup-browser/v6-observations.json` and `v6-dependency-{en,ja}.jpg`: each card shows one no-reference sentence, the specific hint, no repeated plan link, proper Guidance focus and no global width overflow. V5actual21case×2locale discovery,8views, navigation/keyboard/CSP/loaded-offline receipts remain applicable to the exact unchanged content/controls; they are not relabeled new v6executions. Native OS-copy reuse retains the earlier narrow applicability described above. The only final browser readout probe error was unavailable navigator in the read-only DOM scope; actual UA remains in real server delivery, not inferred from that failed probe.

The added canonical report required retaining prior source-bound correction reports. The140MiBbudget was explained before generation; final storage/reserve is recorded separately. Final right-panel report62224is retained; positively owned superseded62223is stopped, historical user reports remain untouched. Original Task103results/review/status and Task101/102history are preserved. Final independent assessment accepted v6; only the approved acceptance metadata was synchronized.

## Accepted delivery

Final independent correctness/test-adequacy acceptance is recorded in [FOLLOWUP-REVIEW.md](FOLLOWUP-REVIEW.md). All17original criteria are preserved with the explicit user-authorized AC09placement override; AC08no-reference preservation was corrected and reassessed. The final current source remains `9c6ceb5827c610b9b5d957b3c67dfb626c89fa30186e490a1086f8f6de5cab3d`. Final normal binary/page/browser/log bindings are in `v6-final-index.json`, `v6-exact-html-delta.json` and `v6-correspondence.json`. Post-acceptance edits are owning-task and paired roadmap/queue metadata only.

Final retained output measured132592034bytes (about126.45MiB), within140MiB; free5639671808bytes exceeds5GiB. Final user-facing report: http://127.0.0.1:62224/ja/report.html?lang=ja&theme=light#finding-58-guidance. Before/after: [user baseline](evidence/followup-browser/before-dependency.png), [final v6dependency card](evidence/followup-browser/v6-dependency-ja.jpg); technical table: [unchanged v5rendered table](evidence/followup-browser/v5-condition-table-ja.jpg), with exact v6byte applicability proven above.

Only the14explicitly approved regenerated test executables were removed. Original Task103RESULTS/REVIEW/task.yaml and Task101/102history remain unchanged; v0.6.1release remains HOLD. No commit, push, merge or publication occurred.
