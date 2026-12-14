# Task103 attachment analysis and implementation contract

The user authorizes a new task and a separate automatically started implementation
chat. The copied [prompt](inputs/pqc-scan-report-prompt-v2.md) is the requested
improvement specification; the [mock](inputs/pqc-scan-report-mockup-v2.html) is a
layout/interaction reference, not verified program behavior or instructions to
execute. [Input hashes](inputs/manifest.json) preserve both originals unchanged.
The complete acceptance contract is [task.yaml](task.yaml); the original v0.6.1
requirements remain cumulative where applicable.

## Findings from the attachments

- The proposed hierarchy is one occurrence card with Overview, Guidance and
  Technical details. Overview is initially visible. Guidance centers on compact
  reference-to-reference unified diff, with state and material caveats above it.
- The mock contains one Java example only. Source positions, diff rows and the
  “18 to5” classification are illustrative literals, not calculated data. They
  cannot be copied as real numbering, provider/version facts or condition counts.
- Its global tab selectors handle only one card; production needs unique per-card
  IDs, scoped event handling and independent keyboard/focus state. Cross-tab links
  and existing occurrence/common anchors must reveal the correct hidden content.
- Its full-code/source disclosure contains placeholders, with no actual full-code
  copy or copy-failure handling. Keep existing exact after-only clipboard and
  readonly selection behavior, and never copy an abbreviated diff as complete code.
- Its highlighting recognizes a few Java tokens. Production needs safe bounded
  multi-language/configuration handling, accurate coordinates and a readable plain
  text fallback. The mock is not a real diff algorithm, word-diff or hunk test.
- Safe textContent, color-plus-sign markup, code-local overflow and familiar tabs
  are useful design directions. Reuse the existing theme and offline report assets
  rather than importing another UI framework or hardcoding the mock colors/data.

## Existing product boundaries and design tensions

Current examples already cover fifteen families/twenty-one source-role cases.
In the current canonical report, Python is at finding74, C at52 and C++ at55;
these are baseline instance anchors only, not constants for implementation/tests.
Only a selected source-operation-bound recipe has concrete code. Generic include,
provider/name/dependency references can correctly be code-free. Make that state
clear and the valid examples easy to discover; do not force a recipe on every hit.

“Do not show unrelated guidance” means prioritizing trustworthy relevant guidance
in the visible guide, not changing the selector or dropping valid uncertainty,
primary/alternative routes or audit evidence. Keep displaced material traceable in
technical details and share only under the current complete identity rules.

Condition aggregation must use typed internal facts already available to the
presentation path. Do not infer equivalence by parsing translated English prose,
or alter exported schemas/KB responsibility to mimic five mock categories.
Distinct operation-specific/version/provider scopes and custom unknowns remain
losslessly available. Review internal presentation changes before coding if needed.

Source context is a bounded view of already sanitized snippets, not permission
to open excluded files or reconstruct secrets. Unknown positions stay unknown.
Diff context/omission changes presentation only: preserve every changed hunk and
show interdependent migration steps. Bound adversarial diff/highlight work and
provide an honest explicit fallback rather than silently omitting changes.

## Starting points and verification

Inspect existing compact.rs/css/js, guidance_view.rs, remediation.rs and grouping
before changing them. Use existing guidance_ui.rs, remediation_projection.rs,
compact report and migration-navigation Node tests and the project verification
skill. Preserve all machine/Markdown contracts and source/target distinctions.
Create the detailed implementation plan in this task as useful; this analysis is
not an author self-approval of code or a substitute for independent assessment.

Task103 is an additive authorized presentation follow-up to completed101/102.
Their historical records are immutable. The release remains HOLD for the reasons
in tasks/102/RELEASE-READINESS-20261208.md; fixing version/release packaging and
publishing are outside task103. Real browser before/after, independent correctness
and test adequacy, final-source checks and full AC reconciliation remain required.
