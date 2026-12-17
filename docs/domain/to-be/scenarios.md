# Phase 3 · Acceptance scenarios

[日本語](scenarios.ja.md) · [Decisions](README.md) · [Rules](domain-rules.md) · [Decision table](decision-tables.md)

These examples specify expected behavior for fictional inputs. They have not been run as tests. Follow decision IDs to the corresponding rules and status.

## SC01

**Zero detections** · EX1 · DT01

- **Given and when** Zero findings with one unreadable configuration. Restore access and rescan with zero findings
- **Then** Show one failure first. Update coverage on rescan without claiming safety

## SC02

**Shared key** · EX3 · DT02

- **Given and when** Certificates K1 and K2 share key K. Update only the K1 deployment
- **Then** Initially one key and two certificates. Infer no update to K2

## SC03

**Partial update** · EX2 · DT03, DT11

- **Given and when** Change only initial send. Retry supports only the old scheme. Peer silent
- **Then** Three entries. Initial send capable, retry unsupported, peer unknown. No route verdict

## SC04

**Multiple findings for one signature** · DT04

- **Given and when** Three rules detect RSA, PKCS#1 v1.5 and SHA-256 for the same signing operation on initial send.
- **Then** Show one initial-send signing entry with three accessible findings.

**Shared signer** · Q1 · DT17, DT04

- **Given and when** Two rules detect one shared signer. Confirm both initial send and retry call it
- **Then** Two rows with the same change location. Duplicate evidence must not yield four rows

| Report entry | Caller (illustrative) | Change location (illustrative) |
|---|---|---|
| Signing on initial send | `send.rs:42` | `sign.rs:10` |
| Signing on retry | `retry.rs:18` | `sign.rs:10` |

## SC05

**Estimated use and production confirmation** · M1 · DT05

All three signing operations are unconfirmed after static analysis. This example shows the report after production evidence arrives. Estimate categories and criteria remain open.

| Operation | Static estimate and basis | Production status |
|---|---|---|
| Payment | Likely. Call path found | Confirmed in use by operational records |
| Legacy system | Unlikely. No caller found | Confirmed not in use by an operator who verified retirement |
| Optional feature | Unknown. Depends on external configuration | Unconfirmed pending a production configuration check |

**Then** Retain all three findings and count one confirmed use. Without the retirement declaration, the legacy operation remains unconfirmed even if no caller is found.

**Proposal · Conflicting confirmation evidence** · M1 · DT05

- **Given and when** Find code, receive operator confirmation, then contrary evidence for the same scope and time
- **Then** Candidate becomes confirmed. Then retain both sources and request review

## SC06

**Year boundaries** · M2 · DT06, DT07, DT08

- **Given and when** Assess applicable new signing under Table 2 at end of 2030, next day, end of 2035 and next day. No internal deadline
- **Then** Before deprecation, deprecated, deprecated, disallowed under the general plan. No internal deadline inferred. Exclude symmetric ciphers

**Earlier internal deadline** · M2 · DT20

- **Given and when** A fictional internal policy requires retiring RSA for new signatures covered by Table 2 by the end of 2028.
- **Then** Show migration as required and label the end of 2028 as the internal deadline. Retain the general NIST schedule from DT07 separately. Do not transfer this internal deadline to archived signature verification.

## SC07

**Deadline change** · EX7 · DT06, DT09, DT15

- **Given and when** Change only policy, leaving six months for nine months of work at the same assessment date
- **Then** Three months short due to policy. No rescan or deployment implied. Defer comparison on mismatched subjects

## SC08

**Unknown key establishment** · EX4 · DT10

- **Given and when** Only a certificate is known for traffic needing ten years of confidentiality
- **Then** Prioritize checking key establishment. Do not infer PQC support for the connection

## SC09

**Comparing options** · EX5 · DT11, DT12

- **Given and when** Urgent change. Existing hardware lacks support. Replacement lead time and interoperability unknown
- **Then** Show hardware blocker for update and request supplier dates and interoperability tests for replacement. Retain urgency

**A successful switch test** · M3 · DT25

- **Given and when** The payment provider switches from RSA to ML-DSA by configuration in staging. The recipient verifies the signature. Peak load and rollback remain untested. Hardware support for a future candidate is unknown.
- **Then** Confirm configuration switching and interoperability in staging only. Recommend load and rollback tests for service continuity. Ask the hardware supplier about the next candidate separately. Do not approve a production rollout based on this success.

## SC10

**Test applicability** · EX6 · DT13, DT14, DT16

- **Given and when** Staging accepts new signatures. Reviewer confirms equivalence for this condition only
- **Then** Hold before review, then apply only to this condition. Production untested and retirement unknown. Substituting a failed test removes evidence of success

**RSA verification after migrating electronic contracts** · M3 · DT14, DT26

- **Given and when** In the same inspection scope, RSA signing falls from ten to zero findings, ML-DSA signing rises from zero to ten, and RSA verification stays at five. Deployment and operational records confirm production use of the new scheme and cessation of new RSA signing. Partner interoperability tests pass.
- **Then** If all five uses are limited to archived contracts and meet internal policy conditions, explain why they remain. Flag retirement of the old signing key and unintended fallback as unconfirmed and request follow-up. Do not approve closure.
- **Variation** With only the change in finding counts, leave both production use of the new scheme and cessation of old signing unconfirmed.

## SC11

**Passing a policy deadline** · M2 · DT18, DT19

- **Given and when** Initially no change is required. A policy then sets a deadline. Use continues the next day without exception. Neither an organizational nor a product estimate is available.
- **Then** Initially show no migration mandate under that policy. After the deadline flag overdue without calculating slack.

## SC12

**Choosing a duration estimate** · M2 · DT09, DT21

Assess at the end of December 2027 against an internal deadline at the end of December 2030. Product estimates are illustrative.

| Organization | Product | Selected duration and source | Slack | Estimated latest start |
|---|---|---|---|---|
| 48 months | 24 months | Organization, 48 months | 12 months short | End of December 2026 |
| None | 24 months | Product, 24 months | 12 months spare | End of December 2028 |
| None | Unavailable | Unknown | Deferred | Deferred |

The first case has passed the estimated latest start, but the internal deadline is still in the future.

## SC13

**Compare assumptions for the same traffic** · M2 · DT10, DT22, DT23, DT24

Assume confirmed quantum-vulnerable key establishment for contract data. An illustrative internal policy marks contracts with a ten-year confidentiality lifetime for priority investigation. This qualitative assessment is available even when migration duration is unknown.

Once the duration is estimated at two years, vary only the assumed horizon from the same assessment date.

| Assumed time until decryption becomes feasible | Confidentiality lifetime | Migration duration | Expected display |
|---|---|---|---|
| 10 years | 10 years | 2 years | 2 years short |
| 12 years | 10 years | 2 years | No margin |
| 15 years | 10 years | 2 years | 3 years spare |

Changing the horizon leaves the policy deadline and qualitative assessment unchanged. Defer both assessments if confidentiality lifetime is unknown. If only a certificate is available, check actual key establishment as in [SC08](scenarios.md#sc08).

## SC14

**Checking a past decision with the same evidence** · EX7 · DT15, DT27, DT28, DT29

Saved evidence E7 gives a migration duration of nine months. Hold the original assessment date and scope fixed.

| Action | Expected outcome |
|---|---|
| Reproduce with original internal policy v1 and original conditions | Match the original result of no deadline. Do not calculate slack |
| Reassess with only policy changed to v2, leaving six months | Three months short due to policy revision, without rescanning. Keep the v1 record |
| Original policy v1 lost | Request v1 for reproduction. Separate reassessment under v2 remains possible |
| New policy requires key establishment information absent from E7 | Defer that conclusion and request evidence of actual key establishment |
| In a separate inspection, rescan identical code after adding detection rules only | Attribute new findings to the added rules. Do not infer that the system started using cryptography |

<a id="v07"></a>

## v0.7 · Vary SC04 and SC05

Apply the [relationship conditions](domain-model.md#v07) to the [payment example](object-models.md#v07). Each variation starts from the first row. The three rows marked [DT30–DT32](decision-tables.md#v07) cover the v0.7 agreements. Agreed [DT04, DT05 and DT17](decision-tables.md) remain unchanged.

| Input and action | Expected display | Withhold judgment on |
|---|---|---|
| Register two uses. Confirm initial send only. Trace ALG backwards. | One setting, one signer, two callers. USE1 confirmed, USE2 unknown. Both open the same signer. | Production retry, required edits at every site, partner support. |
| **DT30** · Search the same input for RS256. | Two specifications, one for signing and one for independent verification. Reverse traversal from ALG excludes verification. | Shared configuration or partner identity based on the name. |
| **DT31** · Change only retry to `handlers[name](p, k)` and rebind equivalent declarations to the new input. | Stop at dynamic dispatch from retry. Only initial send is statically reachable backwards through calls from ALG. Retain the declared retry site for review. | Direct invocation from retry, non-use or retirement. |
| **DT32** · Remove all business declarations and related records. | Keep both calls, shared signer and setting reference. Attribution, use count and production status are unknown. | Exactly two uses or no actual use. |
| Remove r1 alone or add a current conflicting non-use record for the same use. | USE1 becomes unknown or disputed respectively. Show both records for conflict. Two registrations and zero confirmations in either case. | Automatic resolution or transfer to USE2. |
| Excluded or unreadable settings, cycle or analysis limit. | Distinguish exclusion from failure and stop before the definition. Stop at a revisit or cutoff, preserving known steps and reasons. | Complete inspection, absence of references or safety. |
