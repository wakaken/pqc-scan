# Machine-readable exports

## Sub-features

Legacy JSON/CBOM/dependency SBOM, SARIF 2.1.0, opt-in native inventory/assessment, CycloneDX 1.7, stable finding IDs, locations, and reference integrity.

## How to get to it (user POV)

Run `scan INPUT --format all --inventory-json --cyclonedx-17 --repository-scope verification/synthetic --diagnostics --out-dir OUTPUT --rules-dir rules`. An advisory assessment additionally needs `--policy-profile migration-review-v2`; it is not implicit in inventory.

## Driving it with the CLI

Run `scan INPUT --inventory-json --crypto-graph --out-dir NEW` and [reassess with declarations](../../../../docs/user/SAVED-EVIDENCE.md#crypto-graph). Verify the exact inventory digest, local IDs and links. Check both HTML and JSON for synthetic secrets on and around graph sites. Verify ordinary import paths survive next to credentials, while loaders shadowed by parameters and paths containing credentials remain masked. Test missing snippets, invalid windows, inconsistent overlaps and unsafe saved content. Check `cargo test --locked -p pqc_scan_cli --test migration_assess graph_export_and_use_overlay` for compatibility, invalid input, conflict and dynamic caller coverage.

Run `cargo test --locked -p pqc_scan_detectors --test crypto_graph` for Go receiver methods and shadowing, Java enum constants and same-name variables, PHP private static calls, nested JS/TS callers and conditional Node loaders. Exercise guarded C/C++ headers in both file orders and compare the call, include and definition sites. Omit or shadow the EVP header and check that an indirect import is no longer inferred. For C++ namespace markers verify original byte locations, unresolved scope and unmatched delimiters. Check pointer-returning EVP factories, qualified C++ owners, C# type names versus shadowing variables and Python named hash constructors versus aliases. Confirm that dynamic names and signing contexts do not create scheme selections. Compare caller, reference and declaration locations. Check that changing a selector, using late binding or replacing the module cannot create an unsupported path.

Check Java provider arguments, explicit imports, overloaded methods and caller-specific literals. Verify that the saved graph accepts supported transformations such as `AES/GCM/NoPadding` and rejects arbitrary slash-bearing values. Compare inspection coverage and findings independently of graph stops. Check qualified calls beside an unsupported declaration, shadowed imports and a computed write. Compare graph calls to the original file and line and keep declaration gaps visible.

Smoke checks SARIF result count and rule identity against JSON findings, native `legacy_associations[].legacy_id` against finding IDs, CBOM `RS256` at `app.rs:1`, CycloneDX version headers, and unchanged English/Japanese machine findings. Require empty negative findings and CBOM. These assertions use actual saved files, not internal setters.

For schema, negative schema controls, opt-in compatibility, identity, Unicode/unknown locations, and broader cross-output integrity, reuse `cargo test -p pqc_scan_cli --test output_contracts048 --test native_json --test sarif_locations --test cyclonedx_export --test inventory_diff --locked`. Set `PQC048_EVIDENCE` to a new run-owned path before `output_contracts048` to retain its exports. Schemas are vendored locally; prohibit network schema fetching.

SC02 checks that two DER certificates reference one SPKI key and both can be found by that key. Replace only the first certificate and key with the same algorithm name. Require two different key references and an unchanged second certificate link.

Use the local [v1](../../../../schemas/migration-uses-v1.schema.json), [v2](../../../../schemas/migration-uses-v2.schema.json) and [result](../../../../schemas/migration-use-assessment-v1.schema.json) schemas. Exercise the core and CLI migration tests in the skill. Verify an unknown field and v2 data marked v1 fail. Check the exact input hashes, reference kinds, per-scope counts, sorted links, source validity and comparison basis in `migration.use-assessment.v1.json`. Reordering arrays changes the file hash but must preserve normalized decisions. For equal bytes, knowledge and time, compare JSON byte for byte across languages and clients. An older evaluator never excuses dangling references.

For current guidance, run `verify.py remediation` and
`cargo test -p pqc_scan_report --test remediation_projection --locked`, plus
`cargo test -p pqc_scan_cli --test policy_report --locked`. Check optional
`recommended_actions[].remediation` v2, canonical English machine semantics,
`reference_only`, readable sources/capabilities and no private graph IDs. SARIF
`results[].properties.guidance` retains every occurrence action; rule help keeps
only full-payload/private-identity common guidance. Never emit `fixes` or
`artifactChanges`. Preserve legacy public construction/readers, Finding/asset IDs,
ordering and native/CBOM/dependency associations.

`scan.knowledge.v2.json` binds current KB/source numbers and output byte hashes;
it is separate from `scan.inventory.v1.json`. Explicit v2 policy evaluation writes
`scan.assessment.v2.json`. New `migration-review-v1` evaluations are rejected;
reading historical v1 saved inputs/schemas remains a distinct supported path.
Use fresh output directories so old v1 files cannot be mistaken for current output.
Same-binary copy/recipe/condition changes and stale receipt suppression use
`cargo test -p pqc_scan_cli --test knowledge_data_updates remediation --locked`;
this complements rather than replaces independent working-example admission.

For use assessment comparisons, check the sorted union of unpaired IDs from both runs in `comparison.unmatched`. A shared ID across unmatched scopes can appear just once. Require `asset_changes` to exclude unresolved matches. Recheck a legacy 0.6.1 result against its original inventory and require the current evaluator to distinguish replay from reassessment. Do not treat changed run-local IDs alone as changed links. Require unique unchanged occurrences, matching positions and the same finding for a renewed ID.

In `crypto-graph.v1.json`, match conditional C/C++ calls and PHP namespace fallback candidates to a `dynamic` stop at the exact API call position. Check that neither traversal follows that candidate, even with another call on the same line. Keep independent unconditional calls. Under capacity limits a candidate must never survive without its stop. Reassessment preserves existing paths in older graphs. Rescan the source to apply the new distinction.

For an ambiguous line with another function and an unresolved retry, keep the use unbound while retaining the ordinary send path. Match usage `record_ids` to the graph's `records`. Check deployment records separately in `migration.use-assessment.v1.json`.

## Gotchas

JSON parse success and CycloneDX headers are not schema validation. Schema validity is not accurate cryptographic interpretation. Preserve default filenames, IDs, ordering, legacy arrays, and opt-in behavior. Native inventory without policy has `not_evaluated` assessment status. `--format all` also writes a companion `report.rules.html` that must stay beside the main HTML report.

Run `cargo test --locked -p pqc_scan_cli --test migration_assess graph_language_matrix` and `cargo test --locked -p pqc_scan_detectors --test crypto_graph` for the [additional language cases](../../../../crates/pqc_scan_detectors/tests/fixtures/graph-languages.json). Compare ordinary detections separately from graph edges and declared links. Check independent scheme sites, ambiguous calls and shadowed settings.
