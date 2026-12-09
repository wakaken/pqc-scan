# Rule header placement — independent review

Status: accepted; final independent technical acceptance and accepted-status
metadata synchronization are confirmed. Earlier provisional notes below are
historical and superseded by this final decision.

This small user-authorized follow-up moves the rule explanation link into each
rule-card Summary immediately before severity, and removes the Overview risk
row. Earlier accepted Task103/source-presentation records remain unchanged.
The reviewer owns this file only and does not edit product code.

Initial inspection finds existing delegated rule-help handling prevents default
navigation and restores focus to the original opener after dialog close. No JS
change should be needed solely for placement, but nested-link native activation
must be observed: mouse click and Enter on both open and closed cards must open
the explanation without toggling the card; Escape must return focus to that
exact header link. Summary activation outside the link must still toggle.

The existing Technical matched-rule presentation has rule ID, severity and hint,
but no risk field. Removing the Overview row therefore requires adding/moving
risk into Technical; preserve distinct original risks when occurrences combine
multiple matched rules. Keep risk data/filter, rule dialog, machine and Markdown
semantics unchanged. Verify EN/JA narrow layout, link-before-severity DOM order,
keyboard visibility/focus, preserved actual source/examples and direct rule URLs.

Final correctness/test-adequacy acceptance awaits the implementation diff,
source-bound applicable automated coverage, real rendered observations and final
artifact/documentation correspondence. Unchanged detection/privacy/clipboard
evidence may be reused only within established source/input/configuration scope.

## Interim source assessment

The candidate preserves the original help href/data attribute, moves its unique
link immediately before severity in the direct rule Summary, and renders each
original matched record's own risk in Technical. Overview risk is removed without
removing data-risk/filter/dialog/machine/Markdown facts. Narrow CSS moves the
previous severity indentation to the new link; JS is unchanged. Bilingual tests
cover header order/uniqueness, Overview absence and Technical/data-risk retention.
No concrete source blocker was found in this pass.

Actual closed/open-card click/Enter/Escape and ordinary Summary toggle, exact
narrow-width layout, updated guide screenshots and final source-bound automated/
artifact correspondence remain required. Previous accepted screenshots must
remain historical, with new guide screenshots reflecting the moved link/risk.

## Rendered candidate observations

The reviewer independently reconstructed `header-assess.browser()` core fields
and matched the saved browser index; every recorded file hash matches. Later
receipt files are outside that index's creation-time inventory, not evidence of
an altered saved observation. Actual open/closed × click/Enter × EN/JA records
preserve card state, open the correct modal and restore the header-link opener.
Eight exact CSS viewport/locale/theme combinations show link-before-severity
geometry and no document overflow. Original risks match every Technical record
by finding ID. No-script standalone links and loaded-after-server-stop behavior
are separately scoped, with unchanged JS/reference evidence reused honestly.

A small remaining browser observation was requested: ordinary Summary/title
activation outside the link must still toggle the card. Existing records prove
link non-interference but do not explicitly record the normal toggle. Final
workspace/lint/build receipts and final documentation/source correspondence are
also pending; this remains provisional assessment.

The added actual `summary-toggle.json` resolves that browser observation: both
locales retain normal title-click close and Summary-Enter reopen behavior
(true→false→true). Final assessment binds its SHA separately from the earlier
browser-index inventory. No browser interaction blocker remains; automated final
receipts and closeout correspondence are still pending.

## Final independent technical acceptance

The implementation and test adequacy are accepted for this header/Overview-only
scope. No implementation, browser or required automated-verification blocker
remains. The same help href/data attribute is in the Summary before severity;
native Summary interaction, header modal operation/focus restoration and no-script
standalone navigation work. Risk is absent from Overview and retained for every
original matched record in Technical, with risk filter/data/dialog and machine/
Markdown responsibility preserved. Both localized guide text and new guide
images describe the final layout; the reviewer viewed the actual Japanese image.

The reviewer independently reconstructed `header-assess.final()` and matched all
saved nonvolatile fields. All8receipts bind unchanged current source
`11efaf1966bb700f433247771a8a532c20bdf030821519fa9c6efaffaec31fc5`, successful
commands and raw log hashes. Both complete workspace commands, including all
doctest targets, succeed: default1360passed/0failed/3existingignored and
all-feature1426/0/5existingignored. Both all-target Clippy commands deny warnings;
formatting,99Node and12helper cases pass. This follow-up has successful complete
workspace runs and does not relabel partial failed commands as passing.

The restored normal workspace CLI is exactly the canonical producer
`793d850d2d18eff1fabe8b736f6876e6c6046b4bbe224a3883cda839fe99d5ac`.
Browser core reconstruction and every creation-time recorded file hash pass,
including33header links,86occurrences,26reference comparisons and complete
original-risk associations per locale. Additional Summary toggles and the final
right-panel capture are separately hash-bound by the final index. Actual8layout
combinations, both no-script native journeys and loaded-after-server-stop behavior
cover the affected interaction and CSS paths.

Unchanged exact JS/reference text, standalone guide content except header CSS,
and unchanged privacy/native/export writers support scoped reuse of prior
accepted privacy/copy/machine/Markdown evidence, supplemented by current complete
workspace compatibility cases. This is not a fresh OS clipboard, SARIF/Markdown
measurement or native-ID comparison. Recorded150.029MiB remains within the
170MiB cumulative budget, with recorded5.833GiB free above5GiBreserve.

Accepted-status result metadata and final local-link/hash/diff/source
correspondence are complete, as confirmed below. Earlier accepted records stay
historical; release remains HOLD and no commit, push or publication is authorized
by this review.

## Final synchronization confirmation

The reviewer independently verified `header-01/documentation-final.json`:
all10listed file hashes,31local link targets, exact current11efaf…source,
normal793d850d…producer, final-index SHA and every canonical manifest artifact
match. The attachment manifest, original17criteria, Task101/102/103done and all
four paired roadmap/task documents remain unchanged from their accepted history.
Ports62228/62225/62224 are live and `git diff --check` succeeds. HEADER result
status is accepted and obsolete candidate statements now refer to final results.
The reviewer-owned file is intentionally excluded from circular self-hash binding.
No implementation, verification or metadata synchronization gate remains.
