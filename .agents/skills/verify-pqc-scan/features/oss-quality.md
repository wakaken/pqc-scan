# Corpus and OSS quality

## Sub-features

Reviewed truth, per-family confusion counts and denominators, inspection coverage,
repeatability, evidence/source bindings, rejected invalid evidence and separate
actual OSS populations. Tool availability is not permission to resume held work.

## How to get to it (user POV)

This checkout contains `tests/quality/{run,report}.py` and
`benchmark/{README.md,entry.py,registry.json}`. Read the current
`.github/workflows/pqc-scan.yml`: the baseline performance/resource job is held
with an explicit false condition. Do not assume a currently enabled population
or silently select a historical applicability overlay. The benchmark README and
its selected protocol describe actual OSS prerequisites; a separate worktree is
optional, not a portable hardcoded path or a required nonexistent WORKFLOW file.

## Driving it with the quality harness

For skill upkeep while resource observation is held, exercise the existing
quality aggregation, hand-derived metrics, evidence rejection and overwrite
controls without invoking a scanner or measurement runner:

```sh
PYTHONPATH="$PWD/tests/quality" python3 -B -m unittest -v \
  test_report.MetricsTests \
  test_report.EvidenceTests.test_raw_evidence_produces_stratified_report_without_claiming_whole_product_pass \
  test_report.EvidenceTests.test_missing_runtime_or_evaluator_bindings_cannot_be_source_bound \
  test_report.EvidenceTests.test_summary_score_raw_report_and_failed_samples_are_rejected \
  test_report.EvidenceTests.test_generated_markdown_matches_metrics_and_overwrite_is_refused
```

These eight tests drive the real quality report/evidence consumers using their
existing fixed test fixtures. They do not measure current scanner accuracy or
run an OSS population. Retain the command/log/source/exit; use `-B` to avoid new
Python caches. Reuse applicable source-bound corpus results under the verification
policy rather than regenerating them for a documentation-only change.

When explicitly authorized to run a population, freeze its binary/build receipt,
features/profile, input commits/manifests/truth/licenses, rules, evaluator,
applicability and protocol first. Keep the main 27 and comparison 8 separate. The
current registry catalogs 98 projects; only the selected population's prerequisites
need admission. Missing assets are unavailable, not an empty successful run.
`python3 -B benchmark/entry.py select --population comparison` is a read-only
catalog route, not a scan. Follow `benchmark/README.md` for the run interface;
set protocol `collectPerformance:false` while observation is held. Never fetch
or update scanned dependencies or replace frozen commits with latest clones.

## Gotchas

`tests/quality/run.py --skip-benchmarks` skips synthetic benchmark repetitions but
still records wall time/CPU/RSS for accuracy scans and environment probes. It is
**not** a no-performance-observation switch; do not use it to bypass the hold.
Likewise, raw report generation can be large: estimate retained/peak bytes before
any authorized population run and preserve the 5 GiB reserve. The smallest existing
lock-controls corpus has only two positive units; it cannot substitute for a
broader required population or yield a general precision/recall claim.

Keep TP/FP/FN, eligible denominators, unknown/unsupported/partial inspection and
independent truth explicit. Zero predictions are not 100% quality. Structural or
schema success does not prove correct cryptographic interpretation. Do not lower
thresholds, edit truth to fit output, overwrite historical measurements, copy
other tasks' outputs into a new final directory or claim CI success from a local
run. `examples/scripts/scan_oss_products.sh` is a clone-and-scan convenience, not
an admitted frozen accuracy evaluation.
