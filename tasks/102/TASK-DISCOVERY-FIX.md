# Original-tree task discovery P2 resolution

Date: 2026-12-08 JST. User-authorized follow-up to the existing P2 in [the comprehensive roadmap review](ROADMAP-REVIEW-20261208.md). No numbered task was created or reopened, and no historical definitions, measurements or evidence were removed.

## Change

Rust `crates/pqc_scan_core/tests/task_ids.rs` and the optional YAML1.1 cross-check `tests/quality/test_task_queue.py` now recognize the known evidence-only089/090layout documented in `tasks/README.md`. The exception applies only when no current definition exists and the real task directory contains exactly one real `evidence/` directory. Additional entries, directory/evidence symlinks and dangling definition links are rejected. If a definition is present, its contents are always validated.

All other missing definitions still fail. The original string-ID, directory-ID equality, uniqueness, mandatory001–062presence, dependency existence/self-dependency and Python preserved-decision checks remain. Nested historical YAML is not discovered as a current definition. New regressions exercise these observable boundaries. Test fixtures use PID/time plus an atomic process-local sequence to avoid parallel temporary-directory collisions.

## Final execution

All following commands ran against the original dirty workspace, with Rust1.93.1, offline locked dependencies, incremental0, dev/test debug0, jobs2/test threads2 and compatible sequential caches. The all-feature core test used the separate existing all-feature cache. Every final receipt records source before/after, unchanged status, actual exit, selected environment, log SHA256 and changed-file hashes.

| Check | Result | Receipt |
| --- | --- | --- |
| `cargo test -p pqc_scan_core --test task_ids --locked` | 10passed/0failed | `targeted-v2.json` |
| Same target with `--all-features` | 10passed/0failed | `all-task-ids-v2.json` |
| `cargo test --workspace --locked` | 1339passed/0failed/3pre-existing ignored,141suites | `workspace-v2.json` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit0 | `clippy-v2.json` |
| All-feature core task test Clippy | exit0 | `all-task-clippy-v2.json` |
| Python task queue tests, PyYAML6.0.2 | 3passed/0failed, no skips | `python-v2.json` |
| `cargo fmt --all` / `cargo fmt --all --check` | applied, diff inspected / exit0 | `fmt-v2.json` |
| `git diff --check` | exit0 | `diff-v2.json` |

Receipts and raw logs are under [the new evidence directory](evidence/20261208-task-discovery-fix-01/). Initial draft target passes, a parallel fixture-name collision failure and the superseded workspace interruption remain retained and are not counted as final passes. The collision was fixed with an atomic sequence; the interrupted draft was replaced by the complete final original-tree run.

## Applicability and preservation

Only one product-snapshot file changed: the Rust integration test. No runtime source, production KB, rules, schema, Cargo/dependency/toolchain or report renderer changed. Previous cryptographic fixture, normal CLI, privacy, feature and browser results remain applicable to their unchanged runtime inputs; no new crypto execution or browser observations are claimed. The changed test is freshly exercised in default/all-feature configurations and the full original workspace; unchanged unrelated optional configurations do not require a new runtime replay for this test-only correction.

This supersedes the earlier original-tree `task_ids` failure for the final test source. Earlier source-bound failures and selected-source passes remain historical facts. The successful1339test run is now an actual original-tree pass, not a selected-copy pass.

The [independent final assessment](evidence/20261208-task-discovery-fix-01/independent-review.json) binds implementation correctness, test adequacy and the actual final command/source/log correspondence. The final summary records source identity, file bindings, retained bytes and reserve capacity. Evidence stays well below100MiB and the5GiBfree-space reserve is preserved. Existing shared caches and historical directories are untouched. No commit, push, merge or publication was performed.
