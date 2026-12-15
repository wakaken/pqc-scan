# Machine-readable exports

## Sub-features

Legacy JSON/CBOM/dependency SBOM, SARIF 2.1.0, opt-in native inventory/assessment, CycloneDX 1.7, stable finding IDs, locations, and reference integrity.

## How to get to it (user POV)

Run `scan INPUT --format all --inventory-json --cyclonedx-17 --repository-scope verification/synthetic --diagnostics --out-dir OUTPUT --rules-dir rules`. An advisory assessment additionally needs `--policy-profile migration-review-v2`; it is not implicit in inventory.

## Driving it with the CLI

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

## Gotchas

JSON parse success and CycloneDX headers are not schema validation. Schema validity is not accurate cryptographic interpretation. Preserve default filenames, IDs, ordering, legacy arrays, and opt-in behavior. Native inventory without policy has `not_evaluated` assessment status. `--format all` also writes a companion `report.rules.html` that must stay beside the main HTML report.
