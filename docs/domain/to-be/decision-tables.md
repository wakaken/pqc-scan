# Phase 3 · Decision tables

[日本語](decision-tables.ja.md) · [Decisions](README.md) · [Rules](domain-rules.md) · [Scenarios](scenarios.md)

Rows apply independently. Keep all applicable outcomes. Consult the rules for agreement status.

| ID | Conditions | Expected outcome | Rules |
| --- | --- | --- | --- |
| DT01 | No detections. One unreadable configuration or complete coverage | Identify the failure and gap in the first case. Limit the second claim to no detections in scope | DR-DISC-001 |
| DT02 | Two distinct certificates. Same confirmed public key or just matching algorithm names | Count two certificates and one confirmed shared key linked to both. Algorithm names alone leave key identity unresolved | DR-ASSET-001 |
| DT03 | Independent implementations on initial send and retry | Two signing entries, even after updating only one | DR-USE-001 |
| DT04 | Three rules detect RSA, PKCS#1 v1.5 and SHA-256 in the same initial-send signing operation | One use with all three findings retained | DR-USE-002 |
| DT05 | Static analysis only, production use shown by operational records, or production retirement confirmed by an operator | Show the estimate separately from confirmation. Respectively unconfirmed, confirmed in use, or confirmed not in use. Count only the second as confirmed use | DR-USE-003 |
| DT06 | Change mandated by applicable policy, uncertain scope, or only a desired month | Migration required, check scope, or deadline unknown respectively. A target alone cannot establish a violation | DR-NEED-001, DR-NEED-002 |
| DT07 | General schedule for applicable rows of IR Tables 2 and 4 without earlier application guidance | Before this planned deprecation through 2030, deprecated in 2031–2035, disallowed from 2036. Check organizational deadlines separately | DR-NEED-002 |
| DT08 | Symmetric cipher or verification of archived signatures | Do not apply Tables 2 and 4 to the former. Check permissions for the latter | DR-NEED-002 |
| DT09 | Six months left, duration nine, six, four months or unknown | Three months short, no margin, two months spare or unknown. A shortfall before the deadline is not overdue | DR-TIME-001 |
| DT10 | Long-lived secrets and only the certificate signature known | Request actual key establishment. Future decryption exposure remains unresolved | DR-TIME-002 |
| DT11 | Sender capable. Peer explicitly lacks support or has not replied | Keep sender assessment. Peer unsupported or unknown. No route verdict | DR-CAP-001 |
| DT12 | Failed prerequisite, only open questions, or all prerequisites evidenced for this configuration | Show blocker and alternative, missing evidence and contact, or confirmed scope respectively. Flag untested conditions. No approval | DR-CAP-002 |
| DT13 | Staging passed. Same version alone or reviewer confirms equivalence for condition 1 | Hold or apply to condition 1 only. Neither is a production test | DR-VERIFY-001 |
| DT14 | New signatures verified. Old records gone without evidence of retirement | Acceptance confirmed. Stopping old signing and verifying archives remain unconfirmed | DR-VERIFY-002 |
| DT15 | Policy-only change or unmatched scopes | Report reassessment or explain incomparable scope. Infer no deployment change | DR-DIFF-001 |
| DT16 | Staging failed or was never tested | Report the failed condition or absence of evidence. Neither establishes success | DR-VERIFY-001, DR-CAP-002 |
| DT17 | Initial send and retry call one shared signer | Two uses, one change location shown on both entries | DR-USE-004 |
| DT18 | Applicable policy permits this use at assessment time and requires no change | No migration required under this policy. Assess future agility separately | DR-NEED-002 |
| DT19 | Continued use past the deadline without exception. Duration unknown | Flag overdue. Leave slack unknown | DR-TIME-001 |
| DT20 | Internal policy requires an earlier transition for new signatures than the general NIST schedule | Migration required. Show standards status and internal deadline separately. Attribute the earlier date to internal policy | DR-NEED-002 |
| DT21 | 36 months remain. Product estimates 24 months. Organization estimates 48 months or supplies none | Use 48 months when supplied, giving a 12-month shortfall. Otherwise use the product estimate of 24 months, leaving 12 months spare | DR-TIME-001 |
| DT22 | Quantum-vulnerable key establishment confirmed. Confidentiality lifetime and qualitative criteria known, but duration or threat horizon missing | Show qualitative assessment. Defer quantitative comparison and list missing inputs | DR-TIME-002 |
| DT23 | Confidentiality lifetime, migration duration and threat horizons known | Compute each margin. Positive indicates time available, zero means no margin, negative indicates a shortfall. Keep policy deadline slack separate | DR-TIME-002 |
| DT24 | Confidentiality lifetime unknown | Defer both assessments and request the required lifetime. Do not substitute signature verification lifetime | DR-TIME-002 |
| DT25 | Configuration switch and peer interoperability test succeeded. Load and rollback untested. Support for a future candidate unknown | Limit success to tested interoperability. Flag performance and rollback as untested. Future capability remains unknown pending supplier confirmation for the candidate | DR-CAP-002 |
| DT26 | Production uses the new scheme. Old signing has stopped. Only verification of archived signatures remains | Check the reason against applicable policy. Report permitted use if conditions are met, action required if violated, or unconfirmed if evidence is missing. The organization decides closure | DR-VERIFY-002 |
| DT27 | Original evidence and conditions available or original policy version missing | Recompute and compare to the original or explain why reproduction requires that version. Do not substitute current policy | DR-DIFF-001 |
| DT28 | Changed conditions with sufficient saved evidence or additional inputs required | Compare a separate reassessment without rescanning or identify missing inputs and necessary investigation. Preserve the original | DR-DIFF-001 |
| DT29 | More findings after adding detection rules and rescanning identical code in the same scope | Identify the new rules and evidence. Increased detection alone cannot establish new use | DR-DIFF-001 |

<a id="v07"></a>

## v0.7 · Cryptographic Dependency Graph (agreed)

Apply the [agreements](domain-rules.md#v07) to the [payment example](object-models.md#v07).

| ID | Condition | Expected result | Rule |
|---|---|---|---|
| DT30 | Search for RS256, then trace ALG in `config.ts` backwards | Search lists `config.ts:1` and `verify.ts:3`. Reverse traversal reaches initial send and retry through the signer and excludes independent verification. | v0.7 Q1 |
| DT31 | Both calls are direct, or only retry has a dynamic or ambiguous target | Show two callers in the first case. In the second, identify only the direct call from initial send and show why retry remains unresolved. | v0.7 Q2 |
| DT32 | Keep both direct calls and remove all business declarations and confirmations | Show the signer, setting definition and both callers. The number of business uses and production status remain unknown. | v0.7 Q3 |
