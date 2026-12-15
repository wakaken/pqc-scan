# Rendered HTML report

## Sub-features

Inspection overview, finding details and source evidence, candidate/inventory/all views, search and filters, reset, file tree, rule explanations, language selection, pagination, keyboard focus, offline reading, and mobile layout.

## How to get to it (user POV)

Generate `--format all`, then open `report.html`. The Smoke run produces English and Japanese directories. Serve only one generated reports directory through a temporary HTTP server bound to `127.0.0.1`. For example, after setting `VERIFY_REPORT_DIR` to the absolute `reports/en` path, run `python3 -m http.server 8765 --bind 127.0.0.1 --directory "$VERIFY_REPORT_DIR"`. Retain the process handle and open `http://127.0.0.1:8765/report.html`. Choose another loopback port if occupied; never stop its owner.

## Driving it with the browser

Use actual browser automation and visible interactions. Select the active visible `[data-compact-report]`; both language variants exist, so do not blindly use the first global match. Set `[data-mode]` to `all` before assertions that include inventory items. Open the search conditions `<details>` when needed.

1. Capture the first screen and inspection overview. Open a visible `[data-finding-id] > summary` and confirm `app.rs:1`, the `RS256` evidence, and suggested follow-up are visible. For a direct literal jsonwebtoken import/sign fixture, verify the public module/API/recognized algorithm remain readable while key, nonempty payload and other option values are masked; ambiguous or incomplete calls stay conservative.
2. Fill the controls' `input[data-search]` with `app.rs` and observe matching rows and `[data-report-status]`. Search for an impossible synthetic term and observe `[data-empty]`. Click `[data-reset]` and confirm rows return.
3. Exercise `[data-severity]`, `[data-risk]`, `[data-rule-filter]`, `[data-file-filter]`, and `[data-show-tests]` with a fixture containing their required populations. Select a file through `[data-tree-file]`, then clear it. The tiny Smoke fixture does not prove test-code filtering or pagination.
4. Follow `[data-rule-help]`. Confirm `[data-rule-dialog]` opens with the matched rule explanation. Use `[data-close-rule-dialog]` and Escape, and inspect focus return. Open `report.rules.html` and follow its return link.
5. Use the rendered language control or the Japanese report. Compare observed file locations, IDs, and counts. Exercise keyboard Tab, Enter, and Escape. Record visible focus and any trap.
6. Observe desktop and mobile viewports. Capture overflow, reading order, detail expansion, and controls. Block external network requests or disconnect networking while keeping loopback available, reload, and repeat a search/detail journey. Record the observed request behavior and successful local rendering.

Capture action and resulting state, screenshots, browser/version, viewport, and URL in a browser receipt under the run. Run `node --test shell/compact-report.test.cjs` as an additional automated behavior check. It does not replace these rendered observations.

For 11a–d start `serve --migration --no-open --port 0` on a dedicated synthetic root with the repository rules. Keep the session path private. Load the saved inventory, proceed to the overview, and open **Review cryptographic uses**. Delay the initial listing and verify the editor and file input stay disabled until it arrives. Register two operations with the same site and selected evidence. Add a usage check for just one. Preview and inspect both rows. Edit the instant and require stale results and downloads to disappear. Try duplicate JSON keys and a mismatched job header. Reload and import a saved v2 input plus a previous result. For the small fixture confirm one use-report bundle request per preview and no repeat request for export. When the combined response would exceed 16 MiB, check separate bounded downloads. Compare the four downloads against the exact input and three CLI artifacts for each language.

Serve the generated HTML alone on loopback. Record the URL, browser version and desktop/mobile captures. Reload, disconnect, use Tab and Enter to inspect the caller, site and next checks, then Space to collapse. Check for horizontal overflow. Preserve the session secret by recording just the origin for the editor. The existing preview body remains capped at 3 MiB. The separate use endpoint checks four part lengths against 1, 1, 16 and 32 MiB respectively.

In the use editor, target the usage check by its heading or the details element containing `#record`. Expand inspection details separately. Check the selected and excluded counts, size limit, Git and Markdown settings. At ten diagnostics or fewer the navigation must be hidden. With eleven, inspect the last failure and its Japanese relative path on page two, switch language and return to page one. Confirm that raw diagnostic messages stay hidden. For shared findings check the observation ID and finding ID together. Inspect both languages at desktop and mobile widths.

Compare the static HTML and Markdown for conflicting policy deadlines, timing inputs and operational follow-ups. Check that future capability is labelled separately from peer support and that previous-only IDs and confirmed asset differences are explained.

## Gotchas

Do not serve the repository, home directory, or private inputs. Do not repeatedly try unsupported `file://` navigation. Required unavailable browser checks remain unexecuted. Use fixtures with more than 20 groups or occurrences before claiming pagination. Preserve the visible report tab and report its loopback URL. Stop only the server you started, according to the requested viewing workflow. Keep screenshots and logs after teardown.

For task099, inspect all eight middleware configuration references in EN/JA.
Verify the detected source remains separate from the complete classical/hybrid
reference pair, current versions remain unconfirmed, and prerequisites retain
CA/DNS/host-key/user checks plus each proxy role. Exercise long Envoy JSON and
SSH/nginx/Apache/HAProxy text on mobile and desktop, manual copy and loaded-offline
operation. Rendered observations remain required; selection/unit tests alone do
not prove the report journey. The existing report UI is retained.

For the task100 public-naming follow-up, verify all eight middleware reference roles in both languages using the newly admitted display fixtures. No developer task aliases or execution-confirmation strings may appear in guidance. Preserve source evidence, ordinary public rule/Finding/asset IDs, and user-supplied names. Inspect saved-assessment Markdown source labels and the live knowledge download filename `scan.knowledge.v2.json`; validate its numbered source associations and hashes. Historical v1 files are retained, so use new output directories.

Task101 extends the existing compact report with occurrence-bound prerequisites,
cautions, validation and missing-condition display. Run
`cargo test -p pqc_scan_report --test guidance_ui --locked` and
`node --test shell/compact-report.test.cjs tests/report-ui/compact.test.cjs`.
Observe the rendered actual-source/reference separation, identical-English but
different-locale guidance, after-only complete clipboard contents, rejected and
unavailable clipboard manual selection, keyboard focus/live status, long code
scrolling, EN/JA, 390px/desktop, light/dark and external-network-restricted reload.
Keep task101's source-bound browser evidence distinct from DOM tests.

Use the fresh `remediation-*` reports for all 22 references, not Smoke's single
`app.rs:1` location. Locate a visible occurrence by its actual file/action content
rather than a hardcoded finding number or the first Node result (which may be a
strategy-only digest reference). Normal recipes are Conditional; a separately
reviewed synthetic Matched renderer harness proves that branch only, never
scanner admission, crypto operation or deployment.

Copy comparison must include the terminal newline and exclude before/source,
labels and line numbers. Permission denial must expose a focused readonly manual
field with the entire after text selected. `node --test
shell/compact-report.test.cjs tests/report-ui/compact.test.cjs
crates/pqc_scan_report/tests/migration-navigation.test.cjs` exercises the actual
embedded compact script and saved-evidence navigation (99 cases at this follow-up); these are not real
browser/OS clipboard proof. Real native copy/paste remains separate. Do not forge
browser APIs to claim a real permission failure. Preserve the active user report
tab; reset temporary viewport overrides and stop only the run's own server.

For the fresh Remediation run, the owned restricted server serves the EN/JA report
pages from its `reports` directory (no directory listings or other files):

```sh
.agents/skills/verify-pqc-scan/scripts/report_server.py --reports "$VERIFY_REPORTS" --port 8765
```

Set `VERIFY_REPORTS` to the absolute run's `reports` directory. Open
`/en/report.html` and `/ja/report.html`. `/denied/ja/report.html` sends a real
Permissions-Policy clipboard denial header; require observed rejection before
claiming that branch (browser permission/automation behavior can differ).
`/sandbox/ja/report.html` separately uses CSP `sandbox allow-scripts` as an
unavailable-API control without replacing browser APIs. Require an observed
manual fallback: if either control still copies successfully in the active browser
automation environment, preserve that attempt and mark its rejection/fallback
branch unexecuted. Record these
controls separately; an unavailable API is not permission rejection. `/clipboard-check.html` contains an owned
textarea for native paste comparison; do not paste unrelated clipboard contents.
The server sends CSP restrictions for external resources and connections while
loopback report navigation remains available. Verify that the active browser
enforces them before claiming restricted-resource loading; headers alone do not
prove enforcement or a machine-wide offline state. Retain server log/headers, exact page hashes and
screenshots; stop only this server's process after the journey.

### Task103 occurrence sections and reference diffs

The Remediation helper now checks all emitted complete reference pairs and
reconstructs after-text from every rendered diff row/coordinate. This static
check is not browser acceptance. Run the report crate tests and compact Node
suites, including independent per-card Arrow/Home/End navigation and hash reveal.
Inspect Overview first, then Guidance without another disclosure around the diff.
The tab labels are not repeated as panel headings. Guidance shows actionable
checks or reference prerequisites/diff/validation, with one Conditions and sources
link per action. Inspect the Rust reference and code-free .NET strategy in EN/JA;
assessment state, original API/version notes and source evidence belong in Technical
details. Original steps/validation already shown in Guidance are linked from
Technical rather than duplicated. Check changed/custom message fallback and
cross-tab condition, validation and step links, including same-hash navigation.
Check Python and C examples by actual file/action content, all22reference cases,
long/distant hunks, missing/partial/identical references and large-input fallback.
Open Full reference before and after / Copy explicitly. Verify both labeled
copy targets against exact complete protected code and terminal LF, with native
manual fallback where genuinely denied/unavailable. Inspect Technical details for
all captured source, exact conditions, operation scopes and citations. Compare
fixed-input non-HTML artifacts without hiding semantic differences. Repeat real
EN/JA, desktop/390px, light/dark, keyboard, deep-link-after-filter/page and loaded
external-resource-restricted journeys; retain actual captures and page hashes.

For OS clipboard evidence, navigate and click the report through native app
controls, then use native Command+C/Command+V into the owned paste page. Browser
automation may use a virtual clipboard; never relabel that as an OS paste or use
API replacement to manufacture a permission failure. Record actual policy denial
and readonly full selection separately. Full-code DOM text preserves CRLF; a
textarea manual field can normalize it to LF, which must be stated explicitly.
CSP-only no-script controls prove blocked page scripts/readable sections, not a
global browser JavaScript preference. A positive/negative cross-origin resource
control plus a stopped run-owned report server can prove scoped loaded operation;
it does not establish machine-wide Internet disconnection. Reset viewport overrides.

Task103 also observed native Chrome's unavailable-API fallback at
`http://0.0.0.0:8765/en/report.html` while the report-only server remained bound
to `127.0.0.1` (replace the port with the owned run's port). On this macOS host
the address reached that same server, but Chrome treated the HTTP origin as
untrustworthy. This is a scoped browser control, not permission denial or a
portable promise. Do not expand the server binding; first verify reachability
and the actual selected readonly fallback. Use native app copy/paste before
attaching browser automation, then compare the pasted value with the protected
final JSON reference including terminal LF. If the platform/browser cannot
reproduce it, keep that mandatory observation unfinished.

The2026-12-09 user override removes visible Project migration planning, its navigation and generic plan bodies, plus the occurrence summary digest and Overview Evidence row. Verify absence in actual EN/JA views; preserve source-specific checks/examples/no-reference states and underlying machine/Markdown actions. Historical per-occurrence aliases retain their location; old shared/global/binding links deterministically reveal the first exact scoped Technical panel. Exercise filtered/paged/cold/Back/keyboard navigation after the redirect.

For selective source presentation, verify actual manifest/config snippets across supported families (including Maven/Gemfile/requirements/Cargo/JSON and ordinary source languages). Dependency names, versions and normal settings must remain readable; credentials/private values never appear in exports/clipboard. Use synthetic positive/negative XML named values/attributes/CDATA/entities, escaped/non-UTF8 locator syntax, credential YAML blocks/sequences/anchors, malformed and bounded fallback, Unicode/CRLF and post-detector disk mutation. Filename-only snapshot tests do not prove native parser coverage. Keep typed dependency locator metadata omitted; compare native facts/IDs/risk/ordering independently of intentionally changed source/preview fields. Caller-provided multiline source must keep its privacy envelope and original row annotations.

Technical fields retain semantic labels, original step order/multiplicity and exact typed condition/source associations. Cold-load old full-code aliases must focus the real PRE without stealing reader-selected controls. Reuse historical copier/diff/restriction observations only when the invoked bytes/inputs remain applicable, recording that scope separately from fresh final-page observations.


Latest header/Overview presentation: the About this rule link is inside each
rule-card summary immediately before severity. Verify pointer/Enter activation
opens the embedded explanation without toggling a closed/open card, Escape returns
focus, and native no-script navigation reaches the standalone rule page. On narrow
screens title may occupy a preceding line, but the link stays immediately before
severity. Overview omits the Risk row; Technical retains each original matched
record's risk, and filter/data/rule-dialog/machine/Markdown risk stays unchanged.


Rule dialog light dismissal: a primary pointer press AND click outside the native
border rectangle closes and restores the opener. Inside content/padding/border,
inside-to-outside or outside-to-inside drag, canceled/secondary/mismatched presses
and keyboard-generated clicks must not dismiss. Verify actual mouse and Escape,
Close, repeated open/close and only-Close Tab/ShiftTab for both individual/all help.
Dialog explanations omit the example-follow-up heading/action and location link;
standalone/no-script explanations keep their navigation. Main report guidance,
reference code and machine/Markdown facts remain unchanged.

Verify real-OSS ECDH/raw-API guidance starts with its location check rather than only an optional protocol-library strategy. Reviewed optional library strategies belong in Technical; reviewed general environment cards also move there when that same location has a reference. Preserve custom/changed cards and every code alternative in Guidance. Exercise old action/summary/shared aliases to the moved Technical owner, including same-hash focus.
