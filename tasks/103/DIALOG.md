# Rule dialog dismissal and concise explanation follow-up

Status: independently accepted on 2026-12-09. User-authorized 2026-12-09 request: close the rule dialog when
its outside area is clicked, and remove the example-follow-up/action/location-link
block from the dialog. Keep standalone/no-script rule-page navigation, per-location
guidance, risk/evidence/privacy and machine/Markdown contracts. Preserve previous
Task103/101/102 records, header/selective acceptance and release HOLD.

Reuse compatible isolated default/all caches with offline/incremental0/debug0/jobs2
settings. Initial free5.831GiB; retain5GiBreserve. Reuse the previously explained
170MiB cumulative Task103 evidence budget (current150MiB); expected additional
canonical reports/logs/captures below10MiB. No historical/shared cleanup or commit,
push, merge, tag or publication. Evidence: evidence/dialog-01. Independent review:
[DIALOG-REVIEW.md](DIALOG-REVIEW.md).

## Implementation and accepted evidence

The dialog-only controller tracks a primary button0 pointer press outside its
actual native border rectangle and closes only on a matching outside click.
Every new press, canceled pointer, click and close resets the tracker; keyboard
(detail0), secondary/mismatched pointer, content/padding and cross-boundary drags
cannot consume a stale press. Existing close/Escape and opener focus behavior stay.
A private explicit RuleGuideMode separates embedded Dialog content from Standalone
content. Only the embedded per-rule h3/example/location-link footer is removed;
original description/hint/category/severities/risks/count and standalone navigation
remain. Footerless dialogs retain native modal behavior and only-Close focus cycle.

Canonical reports: evidence/dialog-01/reports/{en,ja}.
Final URL: http://127.0.0.1:62230/ja/report.html?lang=ja&theme=light#finding-58-overview.
Normal producer SHA256:
`fda4ec99aebf55be28d357baa506daa5fb31c2be0ec5bafb1b38d8576eeadaf5`.
Source snapshot:
`7ed7d9ff6eb1db26e3df8aed1cccf150c710b1a52ac1c1631c9d0d87106556e5`.
The final normal workspace build is byte-identical to this canonical real CLI
producer after all tests, establishing applicability of the driven reports.

`browser-index.json` binds generated artifact hashes and real CUA observations:
30stages cover EN/JA body/header/inner-edge clicks, native text selection from inside to outside and the reverse pointer
drag, backdrop/Close/Escape/reopen/focus, only-Close Tab/ShiftTab, all-rule
scroll and outside close. Both native selection-drag images show actual selected
text while the dialog remains open (both images visually inspected). The read-only
CUA selection getter is unavailable; it was not replaced or treated as a pass.
Pointercancel/secondary/mismatched/keyboard-detail and stale-state negatives are
unit evidence, not falsely described as actual pointercancel browser gestures.
Eight actualCSS1280/390×EN/JA×light/dark dialog captures retain metadata, no footer
headings/links and no document overflow; all close via an actual outside click.
Requested/actual viewport attempts are retained separately. Overrides are reset.

No-script EN/JA journeys retain readable sections and native standalone rule-page
navigation and return. After only the verified owned62230PID was stopped, native
connect_ex confirmed its port closed; six loaded EN/JA outside/Escape/Close checks
and local theme/locale/reopening succeed without an API replacement. That audit
also found older historical listeners absent, with cause unestablished; no signal
was sent to those ports. Their known owned canonical read-only report services on
62228/62225/62224 were restored without regenerating or altering historical pages.
`restored-services.json` records real HTTP200 and exact canonical page hashes for
all four ports, with a named healthcheck UA distinct from actual Chrome browser UA.
The new62230service is kept for user viewing and the final JA dialog is open.

Both locales retain byte-identical main result markup, all reference/copy DOM and
full references/diffs. Only the dialog controller block differs; every other
controller byte and translator script is identical. Static checks reconstruct all
26reference comparisons/86occurrences and compare each of34embedded explanations
to exactly the former pre-footer content. Standalone guide content is unchanged
apart from script and insignificant inter-tag whitespace. CBOM/dependency SBOM are
byte-equal. Prior copy/privacy/native/reference evidence remains scoped support
for unchanged code/inputs; no fresh OS clipboard grant, SARIF/Markdown CLI run or
machine-wide network isolation is claimed. Fresh workspace compatibility tests
supplement that applicability assessment.

## Definitive automated results — independently accepted

Both full workspace commands, including every doctest target, completed with
exit0 and stable final source. No failing whole command was converted to a partial
pass. The earlier targeted checks were development coverage; final receipts below
are definitive. Existing supervisor/isolated-probe ignored cases remain ignored.

- `workspace-final-01`: exit0, `default`, Rust passed/failed/ignored `[1361, 0, 3]`.
- `all-workspace-final-01`: exit0, `all`, Rust passed/failed/ignored `[1427, 0, 5]`.
- `clippy-final-01`: exit0, `default`.
- `all-clippy-final-01`: exit0, `all`.
- `restore-normal-final-01`: exit0, `default`.
- `node-final-01`: exit0, `default`.
- `helper-final-01`: exit0, `default`.
- `fmt-final-01`: exit0, `default`.

Node103cases and helper12cases pass. Final cumulative evidence measured157.483MiB/170MiB and free6.087GiB with5GiBreserve. Paired guides/new dialog images and verification guidance match the current behavior. Independent implementation-correctness and test-adequacy assessment accepted this final source and evidence in DIALOG-REVIEW.md. Final document/link/hash/diff/status correspondence is recorded separately; no product or test changes follow acceptance. Prior accepted records and release HOLD remain unchanged.
