# CLI and rule discovery

## Sub-features

Help, version, `scan`, `rules list`, `rules show`, argument validation, severity failure policy, strict inspection exits, explicit KB selection/validation/export, and v2 policy evaluation.

## How to get to it (user POV)

Run `pqc-scan --help`, `pqc-scan scan --help`, `pqc-scan rules list`, and
`pqc-scan rules show JWT_RS256` from any directory. The executable uses
embedded rules and knowledge; explicit `--rules-dir PATH` selects external rules.

## Driving it with the CLI

Run the Smoke helper. Inspect the captured help/version/rules output and invalid-input logs. Invalid `--lang fr` and `--max-file-size-mib 0` currently exit 1 before creating the requested output directory.

For Regression, run `cargo test -p pqc_scan_cli --test cli_information --test rule_validation --test output_safety --test file_size_limit --test test_selection --locked` with a run-owned `CARGO_TARGET_DIR`. Exercise a positive high-severity fixture with `--fail-on high` and require exit 2 with reports retained. Exercise incomplete inspection with `--require-complete` and require exit 3. Existing tests in `crates/pqc_scan_cli/src/main.rs` cover these exit distinctions.

The [migration checks](../SKILL.md#phase-6-migration-decisions) exercise existing context selection, saved assessment and inventory comparison. For 11a–d use the [saved evidence guide](../../../../docs/user/SAVED-EVIDENCE.md) with a fresh synthetic inventory. Run `context-template INPUT --input-format inventory-v1 --list-use-evidence --use-page 0` and check the digest against the exact bytes. Page numbering starts at zero. Reject combinations with `--list-targets` or generation arguments. Use reviewed v1 and v2 files from the browser with `assess INPUT --input-format inventory-v1 --as-of TIME --use-context USES --out-dir FRESH`. Compare the ordinary assessment with a control run without the new options.

Repeat with `--compare-use-result OLD`. For changed inventories add `--previous-inventory PREVIOUS` and reviewed matches. Reject foreign digests, malformed or duplicate fields, comparison alone, old inventory alone and existing output directories. Confirm unchanged old bytes, exit 1 and no partial final directory. Unconfirmed usage and unmatched scope are valid outcomes with exit 0. When checking optional probe builds use a separate target and run `cargo test --locked -p pqc_scan_cli --all-features --test migration_assess` without contacting endpoints.

Run `verify.py remediation` for publishable KB validation, explicit
`--kb-dir` scanning, successful `--inventory-json --policy-profile
migration-review-v2` output and rejection of retired v1 new evaluation. For
additional KB/query maintenance use `cargo test -p pqc_scan_cli --test knowledge
--test knowledge_data_updates --locked`; `kb info`, `kb diff BEFORE AFTER` and
`kb export-rules --kb-dir PATH --out-dir NEW_PATH` are offline local operations.
Use `context_template`, `migration_assess`, `inventory_diff` and `serve` integration
tests for the respective saved-input/local-UI routes. The static helper does not
perform network probes or select arbitrary user contexts automatically.

For the [impact graph](../../../../docs/user/SAVED-EVIDENCE.md#crypto-graph), run `scan INPUT --inventory-json --crypto-graph --out-dir NEW`, then `assess NEW/scan.inventory.v1.json --input-format inventory-v1 --use-context USES --as-of TIME --crypto-graph NEW/crypto-graph.v1.json --out-dir FRESH`. Use fresh output paths and a valid timestamp. Check that scan without inventory export rejects the graph option, that a mismatched inventory fails reassessment, and that ordinary scans omit both graph files.

## Gotchas

The executable accepts `--kb-dir` on `scan`, `serve` and `rules list/show`.
Without `--rules-dir`, matchers come from that selected knowledge snapshot, with
no ambient `./rules` discovery. Updated v0.6.1 downloads include this behavior; earlier downloads retain the
original external-rule requirement. `cargo test -p pqc_scan_cli --test single_binary --test
knowledge_data_updates --locked` covers a copied executable, selected-package
matchers, explicit overrides, invalid selections and the local Web scan.
An empty explicit directory remains valid for `rules list` (zero rules), while
`scan` and `serve` reject it.


Argument errors use the product's top-level exit mapping, not clap's usual exit code. Successful scan execution does not mean no findings. Missing rules and unwritable or unsafe output paths are failures. Use existing `context_template`, `inventory_diff`, `migration_assess`, and `serve` integration tests when those separate commands change. Do not use a static-scan smoke pass as probe/network verification.
