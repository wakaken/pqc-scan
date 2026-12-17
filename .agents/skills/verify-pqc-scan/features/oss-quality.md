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

### Ten-project release comparison

This separate, explicitly requested regression run uses the frozen nine-language
snapshot and Hitch. It does not use the held catalog job. Preserve the input
manifest with all ten commit IDs, tree hashes, file counts and available license
hashes. Materialize regular blobs from those commits into a fresh local input
directory, verify identities and reject links. Never run project build tools in
the inputs. Fail if a project, revision or input is missing. Keep the performance
comparison and any accuracy claims separate.

1. Bind both dirty source identities and build each CLI with
   `cargo build --locked --release --bin pqc-scan`. Copy each to a distinct
   path and verify its SHA-256 before and after every drive. Keep the same host,
   defaults, knowledge and rules. Complete other CPU-heavy work first.
2. Run `scan` on each project with `--threads 2 --diagnostics --inventory-json
   --format all --lang ja` and a fresh output directory. Fix
   `RAYON_NUM_THREADS=2`. For paired `assess` runs use the same saved inventory
   bytes, explicit time, and a use context bound to that inventory. Register its
   observations as evidence only. Include a separate synthetic input with known
   operations and independently reassess both versions' own scan inventories.
3. Warm up each release binary once. Run five sequential paired rounds,
   alternating which version goes first. Record command, identity, exit,
   monotonic wall time, platform-specific peak RSS units and artifact hashes
   per process. Compare medians of per-round totals and the largest single
   process RSS per round. Keep per-project samples and dispersion. Avoid
   performance conclusions from a single run.
4. Require complete successful pairs, matching file sets and knowledge receipts,
   exact finding IDs and order, inspection states, coverage and valid references.
   Account for timestamps and run-bound identifiers explicitly. Rebind those
   identifiers by observation and reference position and inspect ties separately.
   Require byte equality for fixed-input assessments. Preserve mismatches for
   investigation. Apply the storage policy to raw evidence and intermediates.

For [v0.7 graph evaluation](../../../../docs/roadmap/v0.7/IMPLEMENTATION-PLAN.md#phase-6), keep the seven pinned OSS inputs, scopes, labels, rules, KB and two threads fixed. Compare all 19 API sites and 15 cross-file calls by owner, location, target and import or definition evidence. Check four decode controls, scheme sites, stops and unchanged findings separately. Report missed and incorrect connections. Keep these results separate from corpus-wide detector quality.

For multilingual comparisons, bind each split to OSS revisions and identical batches. Score default paths separately from candidate-inclusive references. Retain truncated inputs and report coverage. Give per-language TP, FP, FN, TN, precision, recall, F1, F2 and 95% intervals. Precision is undefined with no predicted positives. Record label provenance, sampling seed, actual output population and independently checked sample sizes. Disclose reused evaluation sets, missing inputs and shortfalls against targets.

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
