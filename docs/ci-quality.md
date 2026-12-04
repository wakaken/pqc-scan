# CI quality checks

`.github/workflows/pqc-scan.yml` owns PR and manual quality validation. The
former `release-quality.yml` duplicate is removed. PRs, including prose-only
changes, run the same required configurations. Main/develop pushes retain the
product-scope self-scan and actionable SARIF upload.

The preflight first checks policy source pins and inventory, observer guards,
frozen catalog integrity, workflow controls and temporal artifact selection.
It then runs the Linux native temporal witness, builds the default scanner from
the current checkout and runs Node/report/self-scan and distribution controls.
Node's actual-scanner controls run only after that build, using the same target
directory. Native runtime libraries retain their explicit native target partition.

After preflight, default Rust tests/clippy, all-feature Rust tests/clippy and the
selected Python quality suite run in parallel. Each Rust configuration uses a
separate target directory. The Python suite uses synthetic fixtures or saved
evidence. Installing PyYAML enables the existing optional YAML cross-check;
the ordinary built-scanner skip remains explicit. All 467
quality test identities, 421 selected identities and 46 performance holds remain
unchanged. Preflight's `ListedOnly` receipt is inventory validation, not a suite
pass. The complete selected suite still runs under the original observer guards.

The `quality` aggregate runs even after dependency failure. It requires every
expected job and its exact event-specific result. Missing, failed, cancelled or
unexpectedly skipped work fails the gate. Only push-excluded quality stages and
PR-excluded self-scanning may be skipped. The performance/resource `baseline`
and hosted `protocols` jobs remain held. Offline historical aggregation is
separate from the current job-result gate and never certifies a release.

Concurrency cancels only earlier runs of the same workflow and PR. Non-PR runs
use their run ID, so protected-branch and manual evidence do not share a queue
that could discard pending runs. Stage logs, source/tool identities, inventory
and available failure evidence upload with `always()` and 30-day retention.
Cancellation before runner setup or a forced runner shutdown can prevent upload;
the cancelled run is never accepted by the gate.

The first cache change is deliberately limited to downloaded Cargo dependencies.
Keys separate OS, architecture, toolchain/native target, feature configuration,
profile/flags and manifest/lockfile identity, without broad restore keys. No
compiled executable, test result or historical report is cached. Publication
builds and provenance are unchanged. This reduces dependency downloads; it does
not establish a compilation or overall elapsed-time improvement.

Before pushing a batch of related fixes, run:

```sh
python3 -m pip install -r benchmark/audit-requirements.txt -r tests/ci/requirements.txt
bash scripts/ci-preflight.sh
cargo fmt --all --check
```

Use a fresh output directory/worktree for each preflight; the selector and
catalog intentionally refuse overwriting evidence. Run actionlint as well;
the existing literal-false hosted protocol hold is intentional. Preserve the
archived workflow-test snapshot and catalog references unchanged. New raw logs,
build outputs and timing evidence stay outside commits.

For a final-source Actions run, compare workflow creation-to-completion elapsed
time with the retained 2,371-second release-quality baseline. Report summed
parallel job durations separately. A cold dependency cache, runner changes and
test variability limit causal attribution. Record the exact SHA, run ID,
conclusions and timing outside Git; never claim a speedup from local preflight
or the dependency graph alone.
