---
name: verify-pqc-scan
description: Verify the real pqc-scan CLI, static detections, JSON/SARIF/CBOM exports, rendered HTML reports, and source-bound corpus evidence. Use after affected changes or when proving pqc-scan behavior against the project requirements.
---

# Verify pqc-scan

Use this as the project verification driver. Read [AGENTS.md](../../../AGENTS.md), [verification requirements](../../../docs/agent/VERIFICATION.md), and [report requirements](../../../docs/agent/REPORTS.md). Those requirements and the original acceptance criteria accumulate. No mode waives them.

## Launch

Run from the repository root on a POSIX host with Python 3 and rustup. Cargo selects Rust 1.93.1 through `rust-toolchain.toml`. The helpers use only the Python standard library. It builds the real default-feature executable with `cargo build --locked --bin pqc-scan`, then drives that exact binary. It needs no database, credentials, production inputs, server, or dependency installation in scanned projects.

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
| Remediation | Run `verify.py remediation`: all fifteen families/twenty-one source-role/language cases, EN/JA v2 guidance/knowledge receipts, comment negatives, publishable KB and current/retired policy controls. | Static selection/export proof only; dedicated cryptographic operations, same-binary KB A/B, rendered browser acceptance and performance remain separate. |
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

Owned static fixtures under `fixtures/remediation/positive` cover all 21 mandatory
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
