# v0.6 secret-key scanning retirement

## Scope and acceptance

Implement the user-requested removal on `codex/v0.6-kb-roadmap` in this worktree.
Do not use poteto-mode. Known private-key paths/formats and keystores must be
excluded before opening, independent of scope expansion. Remove the private-key
and PKCS#12 detectors, rules, KB messages/recommendations and metadata. Preserve
public-key/certificate, API and configuration detection, legacy schemas and
redaction of unidentified/mixed/embedded secret syntax. Use synthetic secret data.
Update paired user documentation, architecture and security policy.

## Decisions

- Share one path-only exclusion predicate between selection and bounded reads.
  Apply it before walker binary preflight, and independently before safe-read open.
- Generic PEM/DER cannot be excluded wholesale while preserving public assets.
  Describe this limit and retain conservative privacy masking.
- Retain legacy serialized rule kind and observation values to read saved input;
  remove their active detector, rule/message bindings and incident recommendation.
- PKCS#12 public-certificate extraction is retired entirely. Users export public
  certificates separately. No password or key handling is added.
- Preserve all historical evidence. Tests specific to removed functionality are
  replaced by exclusion/non-detection checks; unrelated coverage remains active.
- Technical independent review: `codex:gpt-6.1-sol@high`, implementation correctness,
  security boundary, compatibility, documentation consistency and test adequacy.

## Validation record

Final command results are recorded below. The separate technical reviewer has
confirmed the final runtime evidence and source bindings: PASS.

The first debug build failed while linking with errno 28 (disk full). Only this
session's new `target/debug` directory was removed after checking its birth time
against the first build log. Existing evidence and other target directories were
preserved. Rebuild uses `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0`,
`CARGO_INCREMENTAL=0`, and two build jobs to limit local output size.

## Runtime and rendered acceptance (final source)

- `cli-default-final-03.json`: exit 0, source unchanged. Explicit KB is publishable,
  generated-default-rule digest matches, and all 13 exported YAML files are
  byte-identical to `rules/default`. 3256 admitted KB records remain (15 retired).
- Synthetic CLI inputs: eight known secret/keystore files excluded, five public/
  mixed/source/config files selected. All 13 report exports in each language have
  no secret canary or retired header/container rule/incident observation.
  Public certificate, public SSH, Python API and SSH configuration positives remain.
- Single-file `server.key`, expanded scope and `--require-complete`: zero selected,
  one explicit exclusion, exit 0 within that declared scope. Not a safety verdict.
- `browser-acceptance.json`: actual in-app browser, 1280x720, loopback-only report
  directory. Both languages show selected/analyzed/excluded states and the mandatory
  policy. Keyboard disclosures operate. While the server was suspended and HTTP
  timed out, loaded-document search narrowed seven findings to two public-certificate
  findings and clearing restored seven. Captures are retained; server resumed.
- `docs-check.json`: new local links and paired 135-rule counts pass. Paired prose
  was edited under pqc-user-docs and its embedded humanizer-jp guidance.

`cli-default-final-01` is a preserved failed evidence-helper attempt: the helper
initially compared the export parent rather than its `default/` child. The v02
helper corrects that path. Product source was unchanged, and byte parity passes.
Earlier development failures remain preserved; final build/test outcomes follow
below when their commands finish.

## Final verification commands

Source HEAD: `80a3a8272d89e8fd1cb7cff45d19170a00d15f36`, branch
`codex/v0.6-kb-roadmap`, with the direct source/test/KB/doc changes in this worktree.
Every check JSON records the full command, configuration, dirty status, start/end,
exit code, log hash and SHA-256 map for 580 affected source/test/fixture/schema/
KB/rule inputs. All successful final records have `source_unchanged: true`.
No commits, pushes or release publishing were performed.

| Evidence name | Command/scope | Result |
|---|---|---|
| `format-final-01` | `cargo fmt --all -- --check` | Exit 0 |
| `default-final-01` | `cargo test --workspace -j 2 --no-fail-fast` | Exit 0; 128 suites, 1212 passed, 0 failed |
| `clippy-final-01` | `cargo clippy --workspace --all-targets -j 2 -- -D warnings` | Exit 0 |
| `build-final-01` | `cargo build --workspace -j 2` | Exit 0 |
| `optional-final-01` | CLI all features; retirement, evidence privacy, native JSON, output contracts and probe command tests; isolated `target/secret-key-retirement-network` | Exit 0; 18 passed, 0 failed |
| `optional-build-final-01` | `cargo build --workspace --all-features --target-dir target/secret-key-retirement-network -j 2` | Exit 0 |
| `cli-default-final-03` | Real default CLI, explicit KB/rules, all exports in EN/JA, expanded scope and single-file exclusion | Exit 0 |
| `cli-optional-final-02` | Same acceptance against actual all-features CLI; separately hashed binary | Exit 0 |

The three ignored default-suite entries are existing `quality047_worker` process
entrypoints intended for their bounded supervisor, not skipped retirement tests.
No quality thresholds or historical evidence were weakened. Format was applied
before the frozen-source run; `git diff --check` is also clean.

Evidence directory: [source-bound logs and artifacts](evidence/v06-secret-key-retirement-20261204/).
Rendered report: [Japanese loopback preview](http://127.0.0.1:62497/ja/report.html).
The dedicated server serves only generated reports and is retained for inspection.

Preexisting `AGENTS.md`, `.codex/`, `RTK.md`, prior untracked quality records, and
concurrent `docs/user/PROBING*` / `KNOWLEDGE*` edits were preserved. The final dirty
patch/status records include that complete worktree state without claiming those
changes as part of this implementation. Prior report/review identities remain intact.

## Final executable-artifact correction

The independent reviewer found that post-test workspace builds relinked both CLI
artifacts after earlier acceptance hashes were captured; the first optional CLI
acceptance also overlapped that build. Those earlier runs remain preserved and
are not used to bind the final executable artifacts. The author reran acceptance
only after both builds exited, with fresh immutable labels:

- `cli-default-final-03` / `cli-acceptance-default-final.json`
- `cli-optional-final-02` / `cli-acceptance-optional-final.json`

Both pass with the same unchanged 580-file source map; captured binary hashes now
match both current executables. No subsequent build was run. The browser server
was restarted with only `reports/default-final` as its document root, the final
Japanese report was reloaded and observed, and its exact HTML/binary binding and
1241x1498 screenshot are in `browser-final-artifact.json`. The earlier 1280x720
bilingual/offline observations remain applicable to unchanged renderer source.

## Completion

All original retirement acceptance criteria are implemented and verified against
unchanged integrated source and finalized executable artifacts. The independent
technical reviewer `/root/retirement_review`, assigned `codex:gpt-6.1-sol@high`,
records final PASS for correctness, data minimization/security, compatibility,
documentation consistency and test adequacy, with no unresolved finding or
mandatory test gap. See [the complete independent review](V06-SECRET-KEY-INDEPENDENT-REVIEW-20261204.md).

Unidentified/mixed/embedded secret contents remain a documented bounded-read and
masking limitation; this work does not promise universal prevention of reads or
universal secret detection. Public asset/API/configuration controls remain active.

## Release-documentation follow-up (2026-12-04)

At the user's follow-up request, strengthened both v0.6 release notes with the
data-minimization rationale, residual reads and retained masking, public-certificate
export guidance, exact four retired rule IDs and the changed CI-count semantics.
Updated paired README scan-scope prose, scanning option guidance/navigation and
report-reading guidance. Corrected remaining active developer-document claims
about PKCS#12 extraction, the private-header detector and its retired hit limit;
clarified the pre-read boundary in the privacy contract and removed the rule
reference's obsolete sensitive-material-exposure severity example.

This follow-up changes prose and links only. Prior independent review identities
and evidence remain preserved; they are not relabeled as a new independent review.
`evidence/v06-secret-key-retirement-20261204/docs-release-followup-20261204.json`
records local-link, bilingual rule-ID/count and obsolete-claim checks. The prior
580-file execution/test input map remains byte-identical, so no additional Rust,
CLI or browser run is required for these documentation-only corrections.
