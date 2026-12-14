# Phase 6-11 · Assessment and I/O by cryptographic use

[日本語](phase-6-11.ja.md) · [Roadmap](phase-6-roadmap.md) · [Design](architecture.md) · [Decisions](decision-tables.md) · [Scenarios](scenarios.md)

**Approved for 6-11a–d.** G2 and G3 cover explicit conditions only. See the [user guide](../../user/SAVED-EVIDENCE.md) for v1 and v2 schemas and workflows.

## 1 · User outcome

A payment owner sees send and retry as separate rows. Each opens the same change site and its findings. Confirming send in production leaves retry unconfirmed. The developer sees one site to change.

| Operation | Production use | Caller | Change site | Findings |
|---|---|---|---|---|
| Send | Confirmed | send.rs:42 | sign.rs:10 | F1, F2, F3 |
| Retry | Unconfirmed | retry.rs:18 | sign.rs:10 | F1, F2, F3 |

This synthetic combination of SC04 and SC05 shows **two registered uses, one confirmed use, one site and three findings**. Locations illustrate the display. No automatic call analysis or production observation occurs. Both uses are unconfirmed in SC04 alone.

## 2 · Input workflow

1. Select `scan.inventory.v1.json`. Start with `inventory-v1` only. Existing TLS and SSH assessments continue unchanged. Show scope, exclusions, unsupported, failed and partial inspection with reasons even for zero findings.
2. A new `context-template --list-use-evidence` option returns JSON with input format and SHA-256, observation IDs, associated finding IDs, rule IDs and displayable locations. It is exclusive with `--list-targets` and claim generation. The browser uses the same selection data. Retain observations without finding IDs and never synthesize findings.
3. An owner registers operations, roles, environments, configurations and peers and explicitly links callers, sites and detections. Multiple rows may point to the same site. Confirmation is separate and identifies actor, source, time and scope.
4. Preview input binding, registration counts, unattributed evidence, duplicates and unknowns. Specify the evaluation instant and run. Download the browser input JSON for CLI reuse. Existing `migration-context.json` remains optional.

**Commands.** Use a fresh output directory. Add `--compare-use-result PREVIOUS.json` only for comparison. Without the new options all existing arguments, stdout, files and exit codes remain unchanged.

```sh
pqc-scan context-template scan.inventory.v1.json --input-format inventory-v1 --list-use-evidence
pqc-scan assess scan.inventory.v1.json --input-format inventory-v1 \
  --use-context migration.uses.v1.json --as-of 2027-12-31T00:00:00Z \
  --out-dir ./review-001 --lang ja
```

## 3 · Operation input and binding

`migration.uses.v1.json` is a separate UTF-8 JSON document. In this example H, O1–O3 and F1–F3 abbreviate the 64-character lowercase hexadecimal digest and full IDs from the listing. The abbreviated example is intentionally invalid as a real input.

```json
{
  "format": "pqc-scan.migration-uses",
  "version": 1,
  "input": {"format": "inventory-v1", "sha256": "H"},
  "scopes": [
    {"id": "s1", "system": "payments", "environment": "prod", "configuration": "app1", "party": "bank"}
  ],
  "uses": [
    {"id": "u1", "scope": "s1", "operation": "send", "role": "sign", "peer": "partner"},
    {"id": "u2", "scope": "s1", "operation": "retry", "role": "sign", "peer": "partner"}
  ],
  "locations": [
    {"id": "c1", "path": "send.rs", "line": 42},
    {"id": "c2", "path": "retry.rs", "line": 18},
    {"id": "l1", "path": "sign.rs", "line": 10}
  ],
  "evidence": [
    {"id": "e1", "observation": "O1", "finding": "F1"},
    {"id": "e2", "observation": "O2", "finding": "F2"},
    {"id": "e3", "observation": "O3", "finding": "F3"}
  ],
  "links": [
    {"use": "u1", "caller": "c1", "site": "l1", "evidence": ["e1", "e2", "e3"]},
    {"use": "u2", "caller": "c2", "site": "l1", "evidence": ["e1", "e2", "e3"]}
  ],
  "records": [
    {"id": "r1", "use": "u1", "kind": "usage", "value": "active",
     "source": "operations", "actor": "owner1", "reference": "log7",
     "asserted_at": "2027-12-01T00:00:00Z", "valid_until": "2028-01-01T00:00:00Z"}
  ]
}
```

- Require format, version, input, `scopes`, `uses`, `locations`, `evidence` and `links`. Arrays may be empty. Omitted optional arrays default to empty. Local IDs are unique per kind and use 1–128 ASCII letters, digits or `_.-`. Locations use sanitized relative paths and positive lines. Never open supplied locations.
- Identity is `use.id` within this input. Require correction of duplicate scope, operation, role and peer tuples. Separate operations remain distinct even with identical algorithms, keys or lines. Omit unknown `peer`. No automatic carryover across runs.
- Bind exact source bytes. Each observation and finding pair must exist in the saved associations. Omit `finding` for an observation alone and exclude it from finding counts. Never substitute target IDs or display groups. Preserve claim binding, freshness and selection rules. Never propagate site claims to all linked uses.
- Omit unknown `site` or `caller`. Keep declared uses without a location. Omit `use` for unattributed evidence. Keep unselected observations in inventory. With unresolved attribution or callers show explicit registrations and withhold the actual total. Deduplicate identical links and references without borrowing evidence from another use at the site.

Step 11a accepts the fields in section 3 and usage confirmation `records` only. Reject unimplemented fields explicitly. Introduce a new version for subsequent additions to a closed v1 format and retain v1 input support.

## 4 · Optional assessment inputs

The following is a summary of the additional fields. The organization designates contributors. The product cannot authenticate their assertions. Each record identifies the use, source, reference ID, actor, assertion time and expiry. Use offset timestamps at whole-second precision and the existing `--as-of` clock. Only assertions at or after issuance and before expiry are current. Retain unknown-expiry, future and expired records for display. Preserve both sides of conflicts and request review.

| Input | Applicability and output |
|---|---|
| `records` | `usage` accepts `active / unused / planned / test_only / unknown`. Confirm use or retirement only with current operational records or owner confirmation for that environment. Display inference separately without assigning unapproved confidence thresholds. |
| `policies` | Policy ID, edition, effective interval, use, algorithm, parameters, purpose, requirement or permission conditions, deadline and clause. Identify the standard edition and applicable row. Restrict DT07 to its scope. Show both judgments. Distinguish unknown applicability, no requirement and a requirement without a deadline. |
| `timing` | Per use, preferred month, enterprise estimate in months, product estimate and version when supported, confidentiality months, qualitative criteria and category, scenario IDs and threat horizons in months. An enterprise cannot assert a product estimate. Until automatic estimation is approved, use product estimates in internal examples only and defer when enterprise estimates are absent. |
| `options` | Use, option ID, candidate, configuration, means of change, safety, continuity, delivery and dependency conditions, contacts and alternatives. Keep supported, blocked or unknown with evidence per condition. Reference the peer verifier as a separate use. Distinguish silence from lack of support and assess future change independently. |
| `trials` and `equivalences` | Record test ID, option, actual environment, partner, operation, condition, configuration, instant and success or failure. An unrun test remains unknown. Transfer a success only for a reviewed test ID, destination, configuration differences, condition and review instant. Matching version names alone do not suffice. Never fabricate destination execution. |
| Post-change `records` | Record deployment, actual use, interoperability, cessation of old signing, justification and permission for historical verification, key retirement and rollback prevention separately. Disappearance alone cannot prove cessation. Completion and risk acceptance remain organizational decisions. |

Accept nonnegative whole months and explicit calendar dates. At month ends subtract the selected duration from remaining months and from the deadline month, returning the last day of the resulting month. Track expiry separately. Defer non-month-end rounding and seconds conversion. With confirmed vulnerable key establishment, compute HNDL per horizon as horizon months minus confidentiality months minus selected duration. Never substitute signature retention. If only qualitative assessment is supported, explain its basis and missing quantitative inputs.

## 5 · Outputs and presentation

With `--use-context`, retain the usual assessment and provenance files and add the following files in the same directory. Keep existing assessment JSON, SARIF, CBOM and inventory schemas, IDs and ordering intact. Preserve existing API signatures and expose only the minimum additional core entry points.

| Artifact | Contents |
|---|---|
| `migration.use-assessment.v1.json` | `format=pqc-scan.migration-use-assessment`, `version=1`. The `basis` holds input, context and use-file digests, evaluation time, scope and versions for knowledge, policies, detection rules and evaluator. Include `coverage`, `scopes`, `uses`, `locations`, `evidence`, `unattributed` and optional `comparison`. |
| `migration.use-assessment.html` | Lead with action needed, unknowns and contacts by environment. Each row opens evidence, callers, sites, related uses and test conditions. Show affected files and incomplete inspection reasons in coverage. |
| `migration.use-assessment.md` | Present the same counts, judgments, evidence IDs, sites and inquiries as static text. Use existing `--lang` selection for English or Japanese. |

**SC04 output excerpt.** The `registered` count covers declared uses. Keep confirmed counts scoped and withhold cross-environment totals. IDs use the same abbreviations as the input.

```json
{
  "scopes": [
    {"id":"s1","registered":2,"confirmed":1,"retired":0,"unknown":1,"conflict":0,"sites":1,"findings":3}
  ],
  "uses": [
    {"id":"u1","scope":"s1","confirmation":"active","record_ids":["r1"],
     "links":[{"caller":"c1","site":"l1","evidence":["e1","e2","e3"]}]},
    {"id":"u2","scope":"s1","confirmation":"unknown","record_ids":[],
     "links":[{"caller":"c2","site":"l1","evidence":["e1","e2","e3"]}]}
  ]
}
```

- Separate inference, confirmation, standard and corporate policy, need, urgency, deadline, HNDL, capability by option, tests and residual risks. Each decision carries state, reason codes, evidence references, missing inputs and next steps. Unavailable numbers use `null` with reasons. Preserve real zero. Omit comparison on first review.
- Deduplicate use, change-site and finding IDs independently within scope. Count a shared finding once. Order arrays by scope, use and reference IDs. Display sorts are local. Translation and input ordering do not alter judgments. Changing raw file bytes changes the provenance digest.
- Add registration, import, evaluation and comparison actions within a `serve --migration` job. Check session, job, original digest and evaluation time and reject cross-job reuse. Invalidate stale previews on edits. Return the same core result to the browser with no JavaScript recomputation. Standalone HTML is read-only.

## 6 · Comparison, replay and retention

| Operation | Required inputs and judgment |
|---|---|
| Replay | Rerun with original inventory, input documents, historical knowledge, policy, evaluator and instant. Compare to the original result. Identify unavailable editions or evidence and withhold replay without substituting current versions. |
| Reassess | Supply changed policy or other conditions separately and use a new directory. Identify policy-only changes. Missing historical versions can prevent replay while sufficient evidence supports reassessment. Defer only judgments requiring missing facts such as key establishment. |
| Compare inventories | Require previous result, explicit one-to-one old and new use IDs, reviewer, review instant and matching scope. For detection deltas add `--previous-inventory FILE`, check the old digest and use `diff::compare`. Unknown scope prevents comparison. Additional findings alone never establish new use. |

Optional `matches` entries carry `previous_result_sha256 / previous_use / current_use / reviewer / reviewed_at`. Never match changed identities or scopes automatically even within an inventory. A prior result is supplied comparison material and cannot override current evidence. Recalculation does not authenticate its origin. List simultaneous changes and identify indeterminate causes.

Use no automatic history database. Users retain local inputs, outputs and tool versions under organizational retention rules. Temporary server jobs are not an archive. Never embed operational log bodies, private keys, credentials, free-text logs or source snippets in new formats. Limit inputs to IDs, controlled values, times and permitted locations.

## 7 · Compatibility, limits and failures

- Reuse the [CLI](../../../crates/pqc_scan_cli/src/assess_command.rs), [browser](../../../crates/pqc_scan_cli/src/serve_migration.rs) and [bounded reader](../../../crates/pqc_scan_core/src/migration/bounded.rs). Preserve current limits of 32 MiB per inventory, 1 MiB context, 64 MiB per assessment report, 3 MiB browser preview and 16 MiB browser response.
- Caps are 1 MiB for use input, 16 MiB for the previous result and each new artifact, 1,024 uses, 8,192 expanded links overall and 4,096 entries per other array. Enforce byte and count limits together. Accept exact limits, reject overflow without truncation, check before and during generation and paginate large listings.
- Reject unknown versions and fields in new formats, duplicate keys and IDs, dangling and wrong-kind references, mismatched inputs, invalid times and unsafe paths. Preserve existing reader extensibility. Check aliases, symlinks and input/output collisions. Never execute, resolve dependencies or fetch external content. Escape display text for its destination.
- Require a fresh output directory for the new path. Stage and validate the whole set before publication. Preserve previous results and publish no partial set on failure. Preserve ordinary `assess` replacement behavior. Reject comparison alone, a previous inventory without comparison and unsupported format combinations.
- Exit 0 means processing succeeded, including unknowns, conflicting assertions, unavailable replay or incomparable scopes with reasons. Syntax, binding and output failures use exit 1 and fixed codes such as `invalid_reference`, `input_binding_mismatch` or `resource_limit`. Never echo rejected values. Show the same judgments and reasons in the browser.

## 8 · Delivery order and acceptance

| Step | Acceptance |
|---|---|
| 11a · SC01–05 | Exercise listing, registration, saving and reopening end to end. Distinguish zero-finding coverage, two certificates and one key, isolated updates, two rows with shared components, one confirmed use, unattributed evidence and invalid references. Complete SC03 peer checks in 11c. |
| 11b · SC06–08, 11–13 | Check standard year boundaries, earlier deadlines, preference-only changes, month ends, overdue versus shortfall, missing key establishment and multiple threat horizons. Keep product acceptance of SC12 estimation pending G2. |
| 11c · SC03, 09–10 | Show three independent parties or operations. Compare upgrade and replacement, untested versus failed, limited transfer, cessation and permission for five historical verifications, unresolved key retirement and rollback. Never assign an unapproved G3 expiry. |
| 11d · SC07, 14 | Preserve the original. Check the policy-only three-month shortfall, missing versions, investigation needs, incomparable scope and detection growth after a rule change. |

Update the [verification skill](../../../.agents/skills/verify-pqc-scan/SKILL.md) with each implementation step. Compare CLI and browser counts, judgments, reasons and references for identical inputs, dates and versions in both languages. Cover reordered inputs, duplicates, limits and overflow, interrupted writes, cross-job isolation and existing commands and schemas. Verify first view, keyboard use, reload and offline access in a [real browser](../../agent/REPORTS.md). Synchronize both user guides and obtain independent assessment.

**Deferred decisions.** SC12 automated estimation, non-month-end conversion and automatic expiry of equivalence reviews remain open.
