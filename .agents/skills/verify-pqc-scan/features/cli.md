# CLI and rule discovery

## Sub-features

Help, version, `scan`, `rules list`, `rules show`, argument validation, severity failure policy, strict inspection exits, explicit KB selection/validation/export, and v2 policy evaluation.

## How to get to it (user POV)

Run `pqc-scan --help`, `pqc-scan scan --help`, `pqc-scan rules list --rules-dir rules`, and `pqc-scan rules show JWT_RS256 --rules-dir rules` from the checkout. Use absolute rule paths outside it.

## Driving it with the CLI

Run the Smoke helper. Inspect the captured help/version/rules output and invalid-input logs. Invalid `--lang fr` and `--max-file-size-mib 0` currently exit 1 before creating the requested output directory.

For Regression, run `cargo test -p pqc_scan_cli --test cli_information --test rule_validation --test output_safety --test file_size_limit --test test_selection --locked` with a run-owned `CARGO_TARGET_DIR`. Exercise a positive high-severity fixture with `--fail-on high` and require exit 2 with reports retained. Exercise incomplete inspection with `--require-complete` and require exit 3. Existing tests in `crates/pqc_scan_cli/src/main.rs` cover these exit distinctions.

Run `verify.py remediation` for publishable KB validation, explicit
`--kb-dir` scanning, successful `--inventory-json --policy-profile
migration-review-v2` output and rejection of retired v1 new evaluation. For
additional KB/query maintenance use `cargo test -p pqc_scan_cli --test knowledge
--test knowledge_data_updates --locked`; `kb info`, `kb diff BEFORE AFTER` and
`kb export-rules --kb-dir PATH --out-dir NEW_PATH` are offline local operations.
Use `context_template`, `migration_assess`, `inventory_diff` and `serve` integration
tests for the respective saved-input/local-UI routes. The static helper does not
perform network probes or select arbitrary user contexts automatically.

## Gotchas

`rules list/show` accept `--rules-dir`, not `--kb-dir`. To inspect rules from a
selected KB, export them to a fresh directory using `kb export-rules`, then use
that directory. Some older user-guide examples may still show the unsupported
flag; trust the actual command help and report that guide drift separately.


Argument errors use the product's top-level exit mapping, not clap's usual exit code. Successful scan execution does not mean no findings. Missing rules and unwritable or unsafe output paths are failures. Use existing `context_template`, `inventory_diff`, `migration_assess`, and `serve` integration tests when those separate commands change. Do not use a static-scan smoke pass as probe/network verification.
