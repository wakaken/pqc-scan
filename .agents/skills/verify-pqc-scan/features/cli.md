# CLI and rule discovery

## Sub-features

Help, version, `scan`, `rules list`, `rules show`, argument validation, severity failure policy, and strict inspection exits.

## How to get to it (user POV)

Run `pqc-scan --help`, `pqc-scan scan --help`, `pqc-scan rules list --rules-dir rules`, and `pqc-scan rules show JWT_RS256 --rules-dir rules` from the checkout. Use absolute rule paths outside it.

## Driving it with the CLI

Run the Smoke helper. Inspect the captured help/version/rules output and invalid-input logs. Invalid `--lang fr` and `--max-file-size-mib 0` currently exit 1 before creating the requested output directory.

For Regression, run `cargo test -p pqc_scan_cli --test cli_information --test rule_validation --test output_safety --test file_size_limit --test test_selection --locked` with a run-owned `CARGO_TARGET_DIR`. Exercise a positive high-severity fixture with `--fail-on high` and require exit 2 with reports retained. Exercise incomplete inspection with `--require-complete` and require exit 3. Existing tests in `crates/pqc_scan_cli/src/main.rs` cover these exit distinctions.

The [migration checks](../SKILL.md#phase-6-migration-decisions) exercise existing context selection, saved assessment and inventory comparison. For 11a–d use the [saved evidence guide](../../../../docs/user/SAVED-EVIDENCE.md) with a fresh synthetic inventory. Run `context-template INPUT --input-format inventory-v1 --list-use-evidence --use-page 0` and check the digest against the exact bytes. Page numbering starts at zero. Reject combinations with `--list-targets` or generation arguments. Use reviewed v1 and v2 files from the browser with `assess INPUT --input-format inventory-v1 --as-of TIME --use-context USES --out-dir FRESH`. Compare the ordinary assessment with a control run without the new options.

Repeat with `--compare-use-result OLD`. For changed inventories add `--previous-inventory PREVIOUS` and reviewed matches. Reject foreign digests, malformed or duplicate fields, comparison alone, old inventory alone and existing output directories. Confirm unchanged old bytes, exit 1 and no partial final directory. Unconfirmed usage and unmatched scope are valid outcomes with exit 0. When checking optional probe builds use a separate target and run `cargo test --locked -p pqc_scan_cli --all-features --test migration_assess` without contacting endpoints.

## Gotchas

Argument errors use the product's top-level exit mapping, not clap's usual exit code. Successful scan execution does not mean no findings. Missing rules and unwritable or unsafe output paths are failures. Use existing `context_template`, `inventory_diff`, `migration_assess`, and `serve` integration tests when those separate commands change. Do not use a static-scan smoke pass as probe/network verification.
