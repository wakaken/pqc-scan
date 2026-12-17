---
name: verify-pqc-scan
description: Verify the real pqc-scan CLI, static detections, v0.7 PQC migration impact graphs, JSON/SARIF/CBOM exports, rendered HTML reports, use-level migration input, comparison, internal migration scenarios, source-bound corpus evidence, and structural quality comparisons. Use after affected changes or when proving pqc-scan behavior against the project requirements.
---

# Verify pqc-scan

Use this as the project verification driver. Read [AGENTS.md](../../../AGENTS.md), [verification requirements](../../../docs/agent/VERIFICATION.md), and [report requirements](../../../docs/agent/REPORTS.md). Those requirements and the original acceptance criteria accumulate. No mode waives them.

## Launch

Run from the repository root on a POSIX host with Python 3 and rustup. Cargo selects Rust 1.93.1 through `rust-toolchain.toml`. The CLI helpers use only the Python standard library. It builds the real default-feature executable with `cargo build --locked --bin pqc-scan`, then drives that exact binary. It needs no database, credentials, production inputs, server, or dependency installation in scanned projects.

```sh
.agents/skills/verify-pqc-scan/scripts/verify.py doctor
.agents/skills/verify-pqc-scan/scripts/verify.py smoke
# v0.6.1 static guidance and public v2 exports (builds the normal CLI):
.agents/skills/verify-pqc-scan/scripts/verify.py remediation
```

Success prints `Evidence retained at` with a fresh absolute run directory and exits 0. Read `manifest.json` and command logs before claiming success. A retained directory alone can belong to a failed attempt. Follow the storage policy in `docs/agent/STORAGE.md`. Reuse an applicable successful run before launching another smoke run. Guidance-only, script-only and CI-only edits do not automatically require a new CLI smoke run.

Without `CARGO_TARGET_DIR`, the helper creates `target/verification/smoke-*/cargo-default`. Set an explicitly compatible, idle `CARGO_TARGET_DIR` to reuse a sequential default-feature cache. CI uses the existing preflight cache and retains the small receipt/reports under `target/ci-evidence/cli-smoke`. Do not run the helper for every reviewer/retry. The tiny synthetic reports are intentional cross-format acceptance. After completion and evidence validation, retain the receipt/reports and any required identified binary, then remove only that run's newly created disposable compiler intermediates under the storage policy. Do not launch this helper merely to regenerate a missing historical report.

## Doctor

The read-only doctor checks the pinned Rust/Cargo tools and the default JWT rule file. Inspect a built executable with its version and SHA-256:

```sh
.agents/skills/verify-pqc-scan/scripts/verify.py doctor --binary "$VERIFY_BINARY"
```

Set `VERIFY_BINARY` to the absolute binary path in the selected manifest first. Compare the printed hash with that manifest. Doctor establishes readiness, not detection correctness. Missing dependencies, a changed binary, failed startup, or a rules mismatch must be resolved before driving.

## Drive

Choose the narrowest applicable mode, then add every check required by the change. Use the [feature map](features/README.md) to select user journeys.

| Mode | Required scope | Completion meaning |
| --- | --- | --- |
| Smoke | Run the helper. It drives help, version, rules list, positive and negative scans, English/Japanese reports, native inventory, SARIF, CBOM, CycloneDX headers, invalid language and invalid size. | A small real CLI/export proof. Browser, detector families beyond the fixture, official schemas, corpus accuracy, and optional features remain untested. |
| Remediation | Run `verify.py remediation`: all twenty-two source-role/language cases, EN/JA v2 guidance/knowledge receipts, comment negatives, publishable KB and current/retired policy controls. | Static selection/export proof only; dedicated cryptographic operations, same-binary KB A/B, rendered browser acceptance and performance remain separate. |
| Regression | Smoke plus Remediation when guidance changes, then affected feature-map commands, positive/negative/error/compatibility cases, and rendered browser observations when required. | Evidence covers the changed behavior and its callers. Add the workspace checks required by the change category. |
| Full | Regression plus all applicable workspace/tooling checks, optional-feature configurations, in-tree quality corpora, and required HTML journeys. Add actual OSS evaluation only when its frozen external inputs and coordinator are available. | Report every required result separately. A missing OSS population, browser check, CI job, or feature configuration remains unexecuted. |

For Rust changes, give logs/receipts a fresh run-owned directory and reuse a compatible configuration-specific build cache for sequential work. Record the exact command and exit result, preserve necessary stdout/stderr, and bind results to the final source. Keep concurrent writers and different feature sets isolated. `cargo fmt --all --check` is read-only; implementation work must also apply `cargo fmt --all` and inspect its changes as required by the verification guide.

```sh
mkdir -p "$PWD/target/verification"
VERIFY_CHECKS="$(mktemp -d "$PWD/target/verification/checks-XXXXXXXX")"
# Check toolchain/target/profile/flags compatibility before reusing this cache.
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
cargo fmt --all --check
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

Optional probes need separate directories for each selected combination. Derive the current features from `crates/pqc_scan_cli/Cargo.toml`. At minimum, affected `probe-tls`, `probe-ssh`, `probe-ssh-kex`, combined, and all-feature behavior must be checked when relevant. Bind both test executables and the CLI to hashes before running protocol evidence. Use existing local-peer tests; never contact Internet endpoints to prove static scanning. Default tests do not cover disabled features.

```sh
CARGO_TARGET_DIR="$PWD/target/verification-cache/all-features" cargo test --workspace --all-features --locked
CARGO_TARGET_DIR="$PWD/target/verification-cache/all-features" cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
node --test shell/compact-report.test.cjs
```

Run only applicable additional Node/Python/script suites and package checks from current CI. The original-root task-definition test now accepts only the documented evidence-only 089/090 layout; preserve its strict missing-definition, ID/dependency and symlink controls. Check [the quality map](features/oss-quality.md) for exact existing corpus commands. No default mode starts a performance benchmark. Measurement requests require the applicable existing measurement protocols.


## v0.7 PQC migration impact graph

Use Regression for changes to the [graph workflow](../../../docs/roadmap/v0.7/IMPLEMENTATION-PLAN.md). Smoke omits the opt-in graph. Follow the [CLI](features/cli.md), [detector](features/detection.md), [saved graph](features/exports.md) and [browser](features/html-report.md) checks. Run these targets with the project's pinned toolchain and applicable build cache settings.

```bash
cargo test --locked -p pqc_scan_detectors --test crypto_graph
cargo test --locked -p pqc_scan_cli --test migration_assess --test serve
node --test crates/pqc_scan_cli/tests/serve-feedback.test.cjs shell/compact-report.test.cjs
```

For the five-file payment example, compare 12 findings and 12 observations with and without graph output. Expect nine static relationships and two distinct scheme positions. Adding both use declarations gives eleven relationships, two registered uses and one confirmed in production. Remove confirmation records and expect two registered and zero confirmed. Remove the declarations and expect usage to be unknown. Preserve static evidence throughout. For accuracy work follow the [OSS checks](features/oss-quality.md) separately.

## Remediation journey

`verify.py remediation` builds a normal default-feature CLI and records its source,
binary, fixed input/rule/KB hashes, command exits and assertions in a fresh
`target/verification/remediation-*` directory. Use the same compatible idle cache
as Smoke; without `CARGO_TARGET_DIR` either mode creates a new compiler cache.
For example, set `CARGO_TARGET_DIR` to an existing verified default cache and keep
its original toolchain/profile/flags. On this checkout the known compatible
settings are `CARGO_NET_OFFLINE=true CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
CARGO_PROFILE_TEST_DEBUG=0 CARGO_BUILD_JOBS=2`.

The internal executable helper is `scripts/verify_remediation.py`; its HTML contract helper `scripts/verify_occurrence_html.py` checks occurrence tabs, exact full reference pairs and rendered diff reconstruction. These checks do not replace real-browser observations.

The internal executable helper is `scripts/verify_remediation.py`; the public
entry point is `scripts/verify.py remediation`. `--binary /absolute/pqc-scan`
can reuse an identified normal build. In that mode the receipt's source identity
is current checkout context, **not proof of the supplied binary's producer**;
check its build receipt and hash first. Do not substitute a test-profile binary.
Doctor runs before the journey and after a build, with its commands, tool/CLI
version output and exits captured in the remediation receipt. Cargo JSON artifact
metadata identifies the normal build executable/profile/features; supplied-binary
configuration remains explicitly unknown without its external producer receipt. After a failed drive, read its
retained receipt/logs and rerun Doctor before any further drive.

Owned static fixtures under `fixtures/remediation/positive` cover all 22 mandatory
subcases. `origins.json` fixes the complete file set and hashes (historical origin paths
are provenance, not runtime dependencies); links and unlisted/changed files fail before scanning. These programs are
only scanned. Generated comment-only controls retain declarations but cannot
select replacement code. Reference examples/conditions must remain advisory,
canonical English in machine formats, exact in both human locales, and free of
private recipe/message/capability identity fields. `scan.knowledge.v2.json` binds
actual output hashes; historical v1 schemas/readers remain supported separately.
This is not automatic source editing or execution of KB code.

Successful static selection is not execution admission or production support.
For recipe/data changes, use the existing owned operation fixtures and separately
assessed receipts; source/copy/condition changes require same-hashed-binary KB A/B
plus stale-admission controls (`cargo test -p pqc_scan_cli --test
knowledge_data_updates remediation --locked`). The current recipes remain
Conditional when deployment/upgrade premises are unknown. Browser checks and
finite resources are independent evidence; no mode restarts held research.

## Source quality and domain alignment

Run the [architecture procedure](quality.md#architecture-gates-and-measurements) with [architecture.py](scripts/architecture.py) for structural changes. It includes the [source inventory](scripts/quality.py), ArchUnitRust boundary rules and metrics, the core module graph and complexity measurements. Run [domain_boundaries.py](scripts/domain_boundaries.py) on the checked result in the same checkout. Inspect direct I/O, transitive paths and cycles. Confirm that the scope returned
by enumeration reaches the scan document unchanged. Check the exact size limit,
one byte above, secret paths, symlinks, an invalid root policy and binary opt-out.
For current and replayed use decisions, run the typed boundary controls in
[the domain tests](tests/test_domain_boundaries.py). Verify three-way disagreement,
a missing inventory, a renewed observation ID, a changed position and a zero
margin in both output languages. Compare registration, decision, history and
reporting together and inspect the call sites of methods omitted from static edges. Treat missing or mismatched evidence as an incomplete inspection. Use the [comparison procedure](quality.md) for decision changes. Compare product Rust thresholds separately from tests and tools. Check all new functions and the complete workflow for regressions. Use the [equal-span check](quality.md#equal-span-javascript-functions) for ambiguous JavaScript IDs. Record the dirty baseline, dependencies, model links, behavioral controls and final independent assessment. The optional parser packages are scoped to this inventory. Keep actual CLI verification and browser journeys separate.

## Phase 6 migration decisions

Use the [implementation roadmap](../../../docs/domain/to-be/phase-6-roadmap.md) and [scenario expectations](../../../docs/domain/to-be/scenarios.md) to select assertions. Keep the [rule-to-test mapping](../../../docs/domain/to-be/development-guide.md) in sync with agreed changes. Run these commands sequentially with the default feature set. Save command logs and require a nonzero number of matching tests in each selected group. A successful Cargo exit with all tests filtered out proves nothing.

```sh
cargo test --locked -p pqc_scan_core --lib -- migration::attribution:: migration::scenarios:: sc01_zero_findings typed_public_certificates exclusions_describe detailed_statuses_partition
cargo test --locked -p pqc_scan_core --test migration_source_binding --test migration073 --test migration067 --test migration068 --test migration069 --test migration_configuration
cargo test --locked -p pqc_scan_core --test migration_uses
cargo test --locked -p pqc_scan_report --lib use_report_distinguishes
cargo test --locked -p pqc_scan_core --lib staged_report
cargo test --locked -p pqc_scan_cli --test context_template --test migration_assess --test inventory_diff
node --check crates/pqc_scan_cli/src/serve-uses.js
node --test crates/pqc_scan_cli/tests/*.test.cjs shell/compact-report.test.cjs
```

| Unit | Evidence to inspect |
| --- | --- |
| 01 · SC04 | In `migration::attribution`, count explicit operations separately from sites and components. Check shared and independent links, ordering, missing callers, foreign digests and wrong-kind IDs. |
| 02 · SC01–02 | Follow the [inspection](features/detection.md) and [inventory](features/exports.md) checks. Compare two scans and both directions of the certificate-to-key relationship. |
| 03 · SC03, SC05 | In `migration::scenarios`, retain static evidence and check operational records by scope. Exercise active, retired, stale, planned, conflicting and unconfirmed cases. |
| 04–06 · SC06–08, SC11–13 | In `timing`, check both standard boundaries, usage exclusions, internal scope, preference independence, month ends, enterprise precedence and unknown duration. Hold confidentiality fixed across threat horizons and require missing inputs to remain visible. |
| 07–09 · SC03, SC09–10 | In `change`, separate local prerequisites from partner and verifier support. Inspect per-option blockers, untested conditions, failures, conditional applicability and archived verification. Check the inventory-only case in `history`. |
| 10 · SC07, SC14 | In `history`, replay with original evidence and context, then change policy alone. Exercise a missing old edition, missing key establishment, multiple changes, scope mismatch and a rules-only rescan. |
| 11a · SC01–05 | Use [CLI checks](features/cli.md) and the [export contract](features/exports.md). Exercise a real observation and finding pair, a shared site, independent confirmation and an observation without a finding. Compare default and opt-in results. Give one certificate conflicting subject keys. Exclude it from confirmed groups while preserving other certificates. Check both IDs for two observations of one finding and page through 11 diagnostics. |
| 11b · SC06–08, SC11–13 | In migration_uses, check both year boundaries, missing exchange, preference changes, calendar limits and three threat horizons. Check offset-local calendar boundaries separately from UTC freshness. Add a preference as a separate assertion, then conflict only the duration. Compare 9, 9.0 and 9e0, reject 9.5. Missing enterprise months must leave quantitative results unavailable. Duplicate a policy under another ID and preserve overdue status. Dispute only the deadline and retain the agreed standard. Dispute the algorithm and parameters separately and withhold archive permission. |
| 11c · SC03, SC09–10 | Check peer roles, option blockers, separately scoped trial success or failure and explicit equivalence. Verify archive permission needs a reason and applicable policy. Never infer key retirement. Require a follow-up for conflicting deployment declarations. Combine a successful local load test with a failed test in another scope and retain both the success and the investigation. Vary future_candidate support without changing present readiness. |
| 11d · SC07, SC14 | With the [approved contract](../../../docs/domain/to-be/phase-6-11.md), replay a reordered input, change only policy for a three-month shortfall, remove an edition, corrupt a reference and compare different scans with explicit one-to-one matches. Count new observations independently of operations. Remove a previous use and check its ID. Exclude unresolved assets from confirmed changes. Verify legacy certificate grouping only when validating earlier results. Run dt29_two_real_scans_preserve_linked_usage_across_rule_addition with regenerated observation IDs and a moved line as a negative control. |
| 11a–d · delivery | Check 1 MiB, 1,024 uses, 8,192 expanded references and each limit plus one. Exercise changed bytes, hard links, staging failure and unchanged prior output. Test Japanese relative paths with spaces, traversal and duplicate scopes. Keep other operations unchanged when editing one referenced site. Require [rendered evidence](features/html-report.md) for registration, preview, comparison, exports and offline use. |

The `migration::scenarios` module runs only in core unit tests with explicit synthetic inputs. Keep scenario evidence separate from production support, automated estimation, real deployment records and cross-run identity. Do not count a recommendation as a test result or infer retirement from fewer observations.

If `task_ids` reports a missing definition, inspect the failing checkout for ignored task directories. Preserve them. For a clean rerun, copy the tracked index and every applicable working change into a new isolated directory, verify the source hashes, use a separate Cargo target there and run the complete workspace suite. Record both outcomes and remove only that temporary copy after evidence is secure. Never skip the task test or invent task definitions.

## Evidence

`manifest.json` version 2 records the Git revision, scoped Git source identity, tool versions, feature/profile/thread settings, exact argv/cwd/exit codes, binary hash, assertions, artifact hashes, and cleanup status. Clean files use existing Git object IDs; changed/untracked inputs are checked without serializing a per-file hash inventory. Task history and unrelated evidence are outside this source scope. It captures source before and after the run and fails if it changes. Finalize edits before running. Preserve attributable outcomes and required raw evidence for failures/reruns; do not preserve every compiler cache or duplicate report body by default.

The retained `inputs/` contain only synthetic fixtures. `reports/en`, `reports/ja`, and `reports/negative` contain the real CLI outputs. Command stdout and stderr are separate files. The fixture proves one Rust RS256 reference with `JWT_RS256` at `app.rs:1` and one benign negative. It does not prove universal crypto detection, readiness, or absence of risk. Inventory legacy associations and SARIF rule/count correspondence are asserted. Official schema validity and broader reference integrity use existing contract tests in the feature map.

For additional commands, save source/input/configuration bindings, argv, cwd, environment settings that affect the result, start/end times, exit result, logs, binary hashes, and artifact hashes in a separate receipt under the run. Record selected tests and unsupported/unexecuted cases. Never dump the whole environment, source diffs, credentials, or private key data into evidence. Use synthetic fixtures and public test assets. Do not execute scanned source or resolve its dependencies.

Browser evidence must include actual browser/version, viewport, loopback URL, action and resulting state, screenshots, keyboard observations, and offline observations. Follow [the HTML journey](features/html-report.md), including the executable `scripts/report_server.py --reports "$VERIFY_REPORTS" --port 8765` restricted loopback helper when using Remediation outputs. DOM assertions and the helper's file existence checks do not satisfy rendered acceptance. Keep browser and corpus evidence distinct from Cargo tests and CI results.

Reassess evidence after changes using the verification guide. A source hash change requires an applicability explanation or affected reruns. Never relabel a historical pass as proof of changed source.

## Cleanup

The helper kills and reaps only each command's own process group and removes its temporary scan fixtures on success or failure. Without an explicit cache directory it retains the run directory including Cargo output; this is not a requirement to keep that cache forever. Apply the storage policy after checking the manifest and source/binary bindings. Keep required failure evidence and original measurements. Clean only new run-owned disposable intermediates after their processes exit; do not remove historical evidence, pre-existing caches or another task's output to gain space. Do not write a separate cleanup report when the existing receipt/chat can record it.

For HTML, stop only the dedicated server PID you started when viewing is complete unless the requested viewing workflow keeps it alive. Preserve the user's report tab and give its loopback URL. No scanner daemon exists to stop.

## Helpers

[`scripts/verify.py`](scripts/verify.py) is executable and implements `doctor`, `smoke` and `remediation` (the last delegates to the owned helper). Regression and Full compose existing repository checks. Driver implementation, fixture or executable journey behavior changes require end-to-end validation of affected journeys. Guidance-only changes require reference, command syntax and implementation-consistency checks; they do not alone require a fresh build/smoke run. Task-specific acceptance still applies. Validate frontmatter, links, executable mode, all five feature files, and their four H2 sections. Run `python3 -B -m unittest discover -s .agents/skills/verify-pqc-scan/tests -v` for owned fixture-set/hash/path/link rejection controls. An unrun mode must be reported as unrun.

Update affected feature-map entries when behavior changes so the map continues to describe actual entry points.
