# Generated Reports and Browser Verification

These are product requirements under [AGENTS.md](../../AGENTS.md). Read before changing
report content, presentation or interaction, or performing report browser
acceptance checks. Also read the affected report/user/design documentation.

# User-Facing Report Content

- Design generated HTML/Markdown reports for people investigating their project:
  prioritize what was found, where it was found and the next useful check.
- Keep the opening focused on results. Do not place internal aggregation rules,
  implementation terminology, generic guarantee disclaimers or obvious interface
  instructions ahead of the findings.
- Explain incomplete inspection in the inspection overview using concrete states,
  affected files and reasons. Do not repeat a generic warning above that overview.
- Keep technical definitions, counting conventions and detailed limitations in
  documentation, diagnostics or machine-readable exports as appropriate.
- Review changed report copy in the rendered report, including its first screen.
  Prefer short, natural wording that helps the reader make a decision.

## Information Ownership

Give each section a distinct purpose before adding content. In occurrence-based
HTML reports, use these boundaries; adapt the hierarchy to static formats without
changing their existing output contracts.

| Area | Purpose |
| --- | --- |
| Finding header | Identify the rule or group, summarize its severity/counts and provide the rule-explanation entry point. Distinguish group aggregates from individual records. |
| Overview | Show protected actual source, the location-specific meaning and the first useful check. Avoid repeating the rule definition or full guidance. |
| Guidance | Present applicable reference examples/diffs and the conditions needed to consider them. Keep material prerequisites and cautions near the relevant example. |
| Technical details | Preserve each original record's assessment, conditions, operations, evidence, sources and limitations in labeled fields or tables. |
| Rule explanation | Explain the rule, classification and observed metadata. Do not append migration plans or repeat the location's action guide. |

- Reusing a KB record does not require repeating its full text in every section.
  Use the existing presentation model to decide placement consistently rather
  than letting each renderer append the same advice independently.
- Retaining data and evidence does not require displaying every field everywhere.
  Preserve traceability and applicable machine/Markdown contracts when changing
  HTML placement. Keep source excerpts and reference examples distinguishable.
- Keep durable principles and acceptance criteria here, current operations and
  layout in the user guide, verification procedures in the verification skill,
  and historical decisions/evidence in their owning task. Update affected current
  guidance together; do not make readers reconstruct current requirements from
  chronological task notes.

## Removing Redundancy

Use this order when content makes a report difficult to read:

1. **Remove unnecessary content.** Ask whether it changes the reader's judgment
   or next action. Generic planning, repeated disclaimers and obvious navigation
   instructions do not earn a report section merely because data exists for them.
2. **Resolve overlapping responsibilities.** For the same subject, scope,
   operation and state, present the same explanation once for the same purpose.
   Prefer a short contextual reference when another section owns the detail.
3. **Structure necessary detail.** Use meaningful labels, steps and tables for
   conditions, alternatives, states and source associations. Moving an unchanged
   wall of text to Technical details is not sufficient improvement.
4. **Disclose genuinely secondary detail.** Use explicit expansion for necessary
   long content, such as complete reference code or original conditions. Folding
   duplicate or unnecessary paragraphs does not resolve their redundancy.

Sharing content is conditional, not the default remedy. First decide whether it
belongs in the report at all; collecting generic advice into one report-wide
plan can still leave the reader with unnecessary material.

Do not deduplicate by matching translated prose alone. Equal wording can describe
different versions, providers, purposes, operations or confirmation states. Use
the existing structured identities and associations; retain honest fallback for
unknown/custom content. Repetition can be justified when it makes a local action
self-contained or prevents a material misunderstanding. Preserve that context,
and do not hide interdependent key creation, provisioning, signing or verification
steps in a distant section.

Do not shorten a report by losing uncertainty, incomplete-inspection states,
distinct evidence or valid alternatives. Apply existing privacy boundaries while
preserving useful public source information; masking or clipping is not a remedy
for redundant presentation.

## Reviewing Presentation Changes

Before adding a field, paragraph, link, section or dialog, establish:

- What new judgment or action does it enable at this location?
- Where is equivalent information already shown, and which area should own it?
- Which existing content should this addition replace, combine or remove?
- Can necessary detail be understood through labels or structure, including after
  expansion, rather than another sequence of paragraphs?

Review the complete affected reading path, not only the new component. For
example, follow a finding from its header through Overview, Guidance, Technical
details and rule help. Distinguish an intentionally repeated local prerequisite
from an accidental copy of general advice. Keep HTML-specific exclusions separate
from decisions about standalone explanations or machine/static exports.

Acceptance requires both information preservation and readable presentation:

- Assert the presence of necessary facts and the absence of unwanted repeated
  blocks in their relevant sections. Text-presence checks alone do not establish
  usability; avoid brittle global duplicate counts that conflate distinct scopes.
- Exercise representative repetition-heavy cases: many findings with the same
  action, a dependency with no applicable code example, long/interdependent
  conditions, distinct same-worded records and unknown/custom guidance. Check
  affected locales, narrow layouts and interactions through the real report.
- Inspect default and expanded states. The reader should be able to find the
  source, understand what is uncertain and identify the next useful check without
  reading the same generic explanation repeatedly or traversing nested disclosures.
- Reconcile tests and current guidance when an authorized design change removes
  a display. Preserve the original semantic assertions in the appropriate data
  or detail view; do not keep obsolete display expectations or waive evidence
  preservation merely to make tests pass.
- Verify the final generated artifact. Required checks and independent assessment
  follow [verification and completion](VERIFICATION.md); a passing functional suite
  does not replace review of the rendered reading experience.

# Local Report Browser Verification

Apply the [storage policy](STORAGE.md) to generated reports
and captures. Use the smallest fixture that demonstrates the affected behavior;
do not scan a large OSS corpus merely to inspect layout. Generate each necessary
format/language once per applicable source, and reference that canonical output
for reviews and handoffs. Retain required screenshots/observations and final
reports; temporary serving copies, browser profiles and regenerable intermediates
are not permanent evidence. Do not duplicate whole report directories or retain
every retry's browser profile. Historical/catalog-bound evidence remains intact.

When report presentation, browser interaction or report acceptance requires
browser checks:

- Use a temporary HTTP server bound to `127.0.0.1`.
- Do not repeatedly attempt unsupported `file://` navigation.
- Serve a dedicated directory containing only the intended generated reports.
- Never serve the repository root, home directory or private production inputs.
- Record actual browser and viewport observations and captures.
- Verify relevant layout, keyboard behavior and loaded-offline behavior.
- Source or DOM unit tests do not substitute for required browser observations.
- Preserve the user's visible report tab and report the loopback URL.
- Keep or stop the dedicated server according to the requested viewing workflow.
- If required browser checks are unavailable, record them as unexecuted and
  keep the affected acceptance criteria unfinished.
