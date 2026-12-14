---
name: verify-pqc-scan
description: Verify the real pqc-scan CLI, static detections, JSON/SARIF/CBOM exports, rendered HTML reports, use-level migration input, comparison, internal migration scenarios, and source-bound corpus evidence. Use after affected changes or when proving pqc-scan behavior against the project requirements.
---

# Verify pqc-scan

Use this as the project verification driver. Read [AGENTS.md](../../../AGENTS.md), [verification requirements](../../../docs/agent/VERIFICATION.md), and [report requirements](../../../docs/agent/REPORTS.md). Those requirements and the original acceptance criteria accumulate. No mode waives them.

## Launch

Run from the repository root on a POSIX host with Python 3 and rustup. Cargo selects Rust 1.93.1 through `rust-toolchain.toml`. The helper uses only the Python standard library. It builds the real default-feature executable with `cargo build --locked --bin pqc-scan`, then drives that exact binary. It needs no database, credentials, production inputs, server, or dependency installation in scanned projects.

```sh
.agents/skills/verify-pqc-scan/scripts/verify.py doctor
.agents/skills/verify-pqc-scan/scripts/verify.py smoke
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
| Regression | Smoke plus affected feature-map commands, positive/negative/error/compatibility cases, and rendered browser observations when required. | Evidence covers the changed behavior and its callers. Add the workspace checks required by the change category. |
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

Run only applicable additional Node/Python/script suites and package checks from current CI. Check [the quality map](features/oss-quality.md) for exact existing corpus commands. No default mode starts a performance benchmark. Measurement requests require the applicable existing measurement protocols.

## Phase 6 migration decisions

Use the [implementation roadmap](../../../docs/domain/to-be/phase-6-roadmap.md) and [scenario expectations](../../../docs/domain/to-be/scenarios.md) to select assertions. Keep the [rule-to-test mapping](../../../docs/domain/to-be/development-guide.md) in sync with agreed changes. Run these commands sequentially with the default feature set. Save command logs and require a nonzero number of matching tests in each selected group. A successful Cargo exit with all tests filtered out proves nothing.

```sh
cargo test --locked -p pqc_scan_core --lib -- migration::attribution:: migration::scenarios:: sc01_zero_findings typed_public_certificates exclusions_describe detailed_statuses_partition
cargo test --locked -p pqc_scan_core --test migration_source_binding --test migration073 --test migration067 --test migration068 --test migration069 --test migration_configuration
cargo test --locked -p pqc_scan_core --test migration_uses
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
| 11a · SC01–05 | Use [CLI checks](features/cli.md) and the [export contract](features/exports.md). Exercise a real observation and finding pair, a shared site, independent confirmation and an observation without a finding. Compare default and opt-in results. |
| 11b · SC06–08, SC11–13 | In migration_uses, check both year boundaries, missing exchange, preference changes, calendar limits and three threat horizons. Check offset-local calendar boundaries separately from UTC freshness. Add a preference as a separate assertion, then conflict only the duration. Compare 9, 9.0 and 9e0, reject 9.5. Missing enterprise months must leave quantitative results unavailable. |
| 11c · SC03, SC09–10 | Check peer roles, option blockers, separately scoped trial success or failure and explicit equivalence. Verify archive permission needs a reason and applicable policy. Never infer key retirement. |
| 11d · SC07, SC14 | With the [approved contract](../../../docs/domain/to-be/phase-6-11.md), replay a reordered input, change only policy for a three-month shortfall, remove an edition, corrupt a reference and compare different scans with explicit one-to-one matches. Count new observations independently of operations. |
| 11a–d · delivery | Check 1 MiB, 1,024 uses, 8,192 expanded references and each limit plus one. Exercise changed bytes, hard links, staging failure and unchanged prior output. Test Japanese relative paths with spaces, traversal and duplicate scopes. Keep other operations unchanged when editing one referenced site. Require [rendered evidence](features/html-report.md) for registration, preview, comparison, exports and offline use. |

The `migration::scenarios` module runs only in core unit tests with explicit synthetic inputs. Keep scenario evidence separate from production support, automated estimation, real deployment records and cross-run identity. Do not count a recommendation as a test result or infer retirement from fewer observations.

If `task_ids` reports a missing definition, inspect the failing checkout for ignored task directories. Preserve them. For a clean rerun, copy the tracked index and every applicable working change into a new isolated directory, verify the source hashes, use a separate Cargo target there and run the complete workspace suite. Record both outcomes and remove only that temporary copy after evidence is secure. Never skip the task test or invent task definitions.

## Evidence

`manifest.json` version 2 records the Git revision, scoped Git source identity, tool versions, feature/profile/thread settings, exact argv/cwd/exit codes, binary hash, assertions, artifact hashes, and cleanup status. Clean files use existing Git object IDs; changed/untracked inputs are checked without serializing a per-file hash inventory. Task history and unrelated evidence are outside this source scope. It captures source before and after the run and fails if it changes. Finalize edits before running. Preserve attributable outcomes and required raw evidence for failures/reruns; do not preserve every compiler cache or duplicate report body by default.

The retained `inputs/` contain only synthetic fixtures. `reports/en`, `reports/ja`, and `reports/negative` contain the real CLI outputs. Command stdout and stderr are separate files. The fixture proves one Rust RS256 reference with `JWT_RS256` at `app.rs:1` and one benign negative. It does not prove universal crypto detection, readiness, or absence of risk. Inventory legacy associations and SARIF rule/count correspondence are asserted. Official schema validity and broader reference integrity use existing contract tests in the feature map.

For additional commands, save source/input/configuration bindings, argv, cwd, environment settings that affect the result, start/end times, exit result, logs, binary hashes, and artifact hashes in a separate receipt under the run. Record selected tests and unsupported/unexecuted cases. Never dump the whole environment, source diffs, credentials, or private key data into evidence. Use synthetic fixtures and public test assets. Do not execute scanned source or resolve its dependencies.

Browser evidence must include actual browser/version, viewport, loopback URL, action and resulting state, screenshots, keyboard observations, and offline observations. Follow [the HTML journey](features/html-report.md). DOM assertions and the helper's file existence checks do not satisfy rendered acceptance. Keep browser and corpus evidence distinct from Cargo tests and CI results.

Reassess evidence after changes using the verification guide. A source hash change requires an applicability explanation or affected reruns. Never relabel a historical pass as proof of changed source.

## Cleanup

The helper kills and reaps only each command's own process group and removes its temporary scan fixtures on success or failure. Without an explicit cache directory it retains the run directory including Cargo output; this is not a requirement to keep that cache forever. Apply the storage policy after checking the manifest and source/binary bindings. Keep required failure evidence and original measurements. Clean only new run-owned disposable intermediates after their processes exit; do not remove historical evidence, pre-existing caches or another task's output to gain space. Do not write a separate cleanup report when the existing receipt/chat can record it.

For HTML, stop only the dedicated server PID you started when viewing is complete unless the requested viewing workflow keeps it alive. Preserve the user's report tab and give its loopback URL. No scanner daemon exists to stop.

## Helpers

[`scripts/verify.py`](scripts/verify.py) is executable and implements only `doctor` and `smoke`. Regression and Full compose existing repository checks. Driver implementation, fixture or executable journey behavior changes require end-to-end validation of affected journeys. Guidance-only changes require reference, command syntax and implementation-consistency checks; they do not alone require a fresh build/smoke run. Task-specific acceptance still applies. Validate frontmatter, links, executable mode, all five feature files, and their four H2 sections. An unrun mode must be reported as unrun.

Update affected feature-map entries when behavior changes so the map continues to describe actual entry points.
