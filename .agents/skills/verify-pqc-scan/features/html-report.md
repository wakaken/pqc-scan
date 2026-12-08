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

Use the fresh `remediation-*` reports for all 21 references, not Smoke's single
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
embedded compact script and saved-evidence navigation; these 94 cases are not real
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
