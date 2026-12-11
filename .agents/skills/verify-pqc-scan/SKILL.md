---
name: verify-pqc-scan
description: Verify the real pqc-scan CLI, static detections, JSON/SARIF/CBOM exports, rendered HTML reports, and source-bound corpus evidence. Use after affected changes or when proving pqc-scan behavior against the project requirements.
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
