# Task088 combined implementation review

- Stage: implementation review, first identity of the two-stage request budget.
- Assigned model: `gpt-6.1-sol`, medium effort, independent context; no delegation.
- Worktree: `/Users/waka/development/pqc/pqc-scan-v06-kb` only.
- Baseline: `04719d48d811e305d7ff37d8ae861515271bd2ad`.
- Reviewed checkpoint: `9343a0fca8971f37ece3d139b76417461befc99e`.
- Requirements: every original criterion in `tasks/088/task.yaml`; the adopted
  v2 assessment output decision and preserved v1 observation inputs in
  `docs/roadmap/v0.6-kb/KB-DESIGN.md`. This is the complete KB implementation
  request, not permission to accept a foundation-only release.
- Reading policy: AGENTS.md, docs/agent/REVIEWS.md, docs/agent/REVIEWER.md and
  applicable gates in docs/agent/VERIFICATION.md. Additional source as needed.
  The user prohibits skills and the original worktree's prior v0.6 materials.
  Do not use either. Task088 and its newly authored design are permitted.
- Change: the combined baseline-to-checkpoint diff. Product changes are in
  crates/, knowledge/, rules/, schemas/, scripts/ and paired user docs. Raw
  upstream and primary-source bytes are evidence; preserve their exact bytes.
  The preceding WIP checkpoints are part of the same request, not unrelated edits.
- Main-agent evidence: `tasks/088/evidence/builds/default-consumers25.source.json`
  binds product/test/data inputs; results JSON and three logs show29 CLI
  fixed-binary data-update cases,12 saved/display cases,42 KB cases and
  workspace/all-targets Clippy passing. Later edits before the reviewed checkpoint
  were user/developer prose only. These are development checks, not final gates.
- Initial knowledge:3,135 records, all DRAFT, in87 manifest files. No production
  admission has occurred. See CURRENT-STATE.md, RESULTS.md, source receipts and
  per-category cross-checks in tasks/088/evidence/primary-sources/, and
  evidence/baseline/admission-readiness03.json. Main-agent transcriptions and
  authoritative citations are not independent verification.
- Gaps: independently usable seed admission, full baseline item dispositions,
  final generated default rules, admitted positive default regressions, full
  workspace build/test/fmt, optional TLS/SSH/KEX feature checks, source-backed
  OSS27+8 comparisons, actual EN/JA browser checks and positive admitted packaging
  remain unexecuted or unfinished. Do not infer these from the supplied tests.
  Held performance jobs/disabled CI are not authorized to restart.
- Review scope: correctness, requirements, security/privacy, bounded offline
  loading, identity, conditions/unknown/conflict/time semantics, source adapter
  capability boundaries, runtime consumer/default migration, output compatibility,
  custom copy/locale integrity, packaging/provenance and initial-data validity.
  Separate frozen v1 input/wire/local-policy metadata from active cryptographic
  facts. Check whether retained code actually respects that boundary.
- Data review: distinguish primary scientific/API assertions, local advice policy,
  display copy and implementation evidence. Give exact scope/IDs for any records
  independently checked and eligible for admission; identify remaining unreviewed
  or unsupported data. Do not approve all records based on sampled metadata or
  automatically change verification status. Review acceptance is not completion.
- Instructions: read-only review; do not modify files, promote records, delegate,
  invoke skills, run broad suites again, or inspect the other worktree's v0.6
  materials. Reproduce a specific concern only when necessary. Return actionable
  findings with severity/file/line, material coverage gaps and acceptance decision.
  The main agent performs fixes, testing, documentation and admission changes.

Follow-ups must reuse this same reviewer identity and cover material changes to
the combined implementation and data; this request does not open extra slots.
