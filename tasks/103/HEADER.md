# Header and concise Overview follow-up

Status: independently accepted on 2026-12-09. User-authorized 2026-12-09 change: move About this rule into
the rule-card header immediately before severity; remove the Risk row from
Overview. Preserve inspection/source/privacy, rules, identity and machine/Markdown
output. Risk stays visible per original matched record in Technical details and
in the rule explanation/filter data. Summary links retain native no-JS navigation
and the existing embedded modal handler; no new JS behavior is introduced.

Use existing compatible default/all caches sequentially per configuration, with
unchanged offline/no-incremental/debug0/jobs2 settings. Initial free5.895GiB;
keep5GiBreserve. Reuse the previously explained170MiB cumulative Task103 retention budget for
new canonical HTML-only EN/JA reports, bounded logs and captures; expected
additional retention below10MiB, still within the existing budget. No historical/shared cleanup, commit or publication.
Earlier task and follow-up acceptance remain historical; release stays HOLD.

Evidence: evidence/header-01. Independent assessment: [HEADER-REVIEW.md](HEADER-REVIEW.md).

## Implementation and current candidate

Only HTML/CSS presentation changes: the existing exact rule-help href and
`data-rule-help` move into the direct Summary before severity; mobile indent moves
from severity to that link. Existing JS and explanation content remain unchanged.
Overview loses its Risk paragraph; Technical displays each original matched
record's own risk, preserving distinct original records. Data-risk/filter and
machine/Markdown contracts stay unchanged. Existing bilingual contract assertions
cover location/order, absence in Overview, Technical value and data retention.

Canonical real CLI reports: `evidence/header-01/reports/{en,ja}`; live final URL
`http://127.0.0.1:62228/ja/report.html?lang=ja&theme=light#finding-58-overview`.
Normal producer SHA256:
`793d850d2d18eff1fabe8b736f6876e6c6046b4bbe224a3883cda839fe99d5ac`.
Build source snapshot:
`11efaf1966bb700f433247771a8a532c20bdf030821519fa9c6efaffaec31fc5`.
The final normal binary was restored after workspace tests and exactly matches
the canonical producer hash.
The first generation attempt failed CLI argument validation before report creation:
KB/repository-scope invocation requires `--inventory-json`; the corrected canonical
command retains that required flag. Human format is HTML only; required native
collection artifacts are accurately listed in reports-manifest. The failed receipt
and stderr remain failed, not a test pass.

## Rendered and compatibility observations

`browser-index.json` binds every generated artifact SHA, current pages and actual
CUA observations. Each locale has33header links,86occurrences,26exact reference
comparisons and complete original-finding risk associations in Technical. Full
references reconstruct against the unchanged prior canonical JSON, not newly
invented expected code. JS is byte-identical to the prior accepted report; CBOM
and dependency SBOM bytes are equal. The standalone guide is byte-identical after
removing only its changed inline stylesheet. No fresh SARIF/Markdown/OSclipboard
measurement is claimed: their writers/native/privacy/reference implementation is
unchanged and their existing accepted evidence remains scoped, supplemented by
fresh required workspace compatibility cases.

JA/EN each cover open/closed cards with click/Enter: modal opens without changing
card state and Escape returns to that exact header link. Supplemental actual
Summary/title click and SummaryEnter produce true→false→true in both locales.
Risk placement is observed in both locales. Eight screenshots and geometry records
cover actual CSS1280/390×EN/JA×light/dark, adjacent link-before-severity and no document
overflow. A later viewport reset changed request-to-CSS sizing; supplemental
view-controls records the actual HTML lang/theme and corrected requests1408/429 to
measured1280/390. Earlier screenshot measurements remain their own actual CSS
observations; no requested size is silently relabeled as measured. Overrides reset.

With actual CSP script-src none, each locale retains all three readable sections
and the closed-card header link follows native navigation to the correct standalone
rule page. After only the owned62228server was stopped and its closed port verified,
the already-loaded final HTML retained local locale/theme/tab and header Enter/Escape
behavior. The same canonical server was restarted for user viewing; previous user
servers62225/62224remain live. This is a loaded-document test, not machine-wide
network isolation or API replacement. Old screenshot assets/receipts remain intact;
paired guides use new `report-header-{en,ja}.jpg` actual captures.

The preliminary implementation/browser assessment found no blocker. Definitive
workspace/default+all, lints and normal-producer results below supersede that
interim stage and have independent technical acceptance.


## Final verification — independently accepted

`evidence/header-01/final-index.json` binds final source11efaf1966bb700f...,
all eight successful source-stable receipts/logs, normal producer793d850d2d18eff1...,
canonical browser index, supplemental Summary toggle and final right-panel capture.
Both full `cargo test --workspace --locked --no-fail-fast` commands (default and
all-features) completed successfully, including all workspace doctest targets.
This follow-up does not substitute a failed full command with partial coverage.
Clippy/all-targets with warnings denied passes in both graphs, formatting passes,
Node99cases and helper12cases pass. Existing ignored supervisor/isolated-probe
cases retain their original disposition, not silently counted as passes.

- `workspace-final-01`: exit0, config `default`, Rust passed/failed/ignored totals `[1360, 0, 3]`.
- `all-workspace-final-01`: exit0, config `all`, Rust passed/failed/ignored totals `[1426, 0, 5]`.
- `clippy-final-01`: exit0, config `default`.
- `all-clippy-final-01`: exit0, config `all`.
- `restore-normal-final-01`: exit0, config `default`.
- `node-final-01`: exit0, config `default`.
- `helper-final-01`: exit0, config `default`.
- `fmt-final-01`: exit0, config `default`.

Retained cumulative evidence measured150.029MiB/170MiB, free5.833GiB with5GiBreserve. No shared/historical cleanup or publication. Paired guides and their new image assets match the current report. Independent implementation-correctness and test-adequacy assessment accepted this final source and evidence in HEADER-REVIEW.md. Final local-link/hash/diff/status correspondence is recorded separately; no product or test changes follow acceptance.
