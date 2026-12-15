# Self-scan review policy maintenance

The repository scans its product sources, manifests/lockfile and shipped rules.
The raw SARIF is a cryptographic-reference inventory, not a vulnerability verdict.
GitHub displays the scanner's error/warning/note levels; successful upload does
not mean that its alert queue is empty or reviewed.

`SELF-SCAN-EXPECTATIONS.json` is an active notification policy. An omission
requires the exact whole-file SHA-256, complete canonical SARIF result digest,
rule, position and duplicate count. Any changed source, changed/new result or
excess duplicate stays in the notification queue. No path-wide or rule-wide
suppression is used. The scanner, its rules and raw SARIF are unchanged.

The December 5 review covered the 678 raw results from main `96ab4136`:

| Source-backed context | Raw results | Review rationale |
| --- | ---: | --- |
| Synthetic test inputs/assertions | 576 | `cfg(test)` bodies or modules reached only from a test parent. |
| Detection-rule vocabulary | 71 | Patterns/descriptions recognize other projects; they do not enable those algorithms. |
| Saved-evidence schema identifiers | 14 | `tls-v1` identifies JSON evidence, not TLS 1.0; these paths validate/project saved data. |
| Dependency capability references | 10 | Locked libraries support the explicit TLS/SSH diagnostic scope; presence is not a vulnerable-version verdict. |
| SSH diagnostic proposal | 4 | The offer collector sends KEXINIT and stops after peer offers, without KEX or user authentication. |
| Exact matcher fingerprint | 2 | TLS 1.0 detection-pattern identity, not a TLS configuration. |
| Privacy-handler API name | 1 | A quoted name used to select secret-argument masking, not a crypto call. |

Optional TLS runtime performs actual TLS 1.2/1.3 handshakes and certificate/name
verification. The separate negotiated SSH feature performs explicit pinned-host
hybrid KEX. Reviewing these dependency/proposal references does not claim that
cryptography is unused, that classical host authentication is PQC safe, or that
the dependencies have no vulnerabilities. Dependency advisory checks remain
separate and unchanged.

The older policy omitted only 33 results after source/result identities changed;
645 SARIF results produced 644 open GitHub alerts (464 error,132 warning,48 note).
The active product subset was reviewed and rebound to current identities. Entries
outside the prepared product population were left unchanged, and frozen review
records were preserved. Full raw results and per-result review evidence remain
outside Git; the policy contains only the exact identities needed at runtime.
The historical November rebind test keeps its prior three product-file bindings
in a 10,772-byte hash-pinned fixture, so changing the active policy does not bind
old review conclusions to current source. All 203 historical row assertions and
their original frozen source/result records remain checked.

Before pushing source changes, preflight prepares the real byte-preserving input
and rejects stale bindings for its active policy subset. Never regenerate hashes
to make that check green without examining each changed reference. Remove a
stale allowance or update it only after source and result review; a new genuine
issue must be fixed or remain actionable.

After each real self-scan, CI uploads actionable SARIF first, then requires zero
unreviewed results and verified source bindings. A failure retains the raw SARIF,
actionable projection, scope verification, policy and audit through the existing
`always()` evidence upload. This keeps unexpected results visible while making
the aggregate fail. New results are never learned or approved automatically.

For a policy change, independently review source context and the complete result
identities, run the projection/source-drift/new-result/duplicate negative controls,
then run final-source hosted quality and self-scan validation. Confirm the exact
main commit's analysis and live alert state after integration. An empty reviewed
queue is not proof of product safety or exhaustive inspection.

## v0.6.1 review — December 10, 2026

The release candidate's fresh hosted self-scan at `c2df95b9` produced 800 raw
results in 42 product files. Independent source-context review admitted 661
synthetic-test references, 71 rule-vocabulary references, 35 static matcher
references, 14 saved-schema identifiers, 10 dependency-capability references,
four diagnostic SSH proposals, four conditional report-copy references and one
privacy API-name reference. All 800 complete result identities, positions and
duplicate counts were reviewed; raw SARIF and the per-result classification are
retained in the external `v061-publication-20261210` evidence directory.

The 42 active whole-file/result bindings were updated only after that review.
The 373 unrelated historical file objects remain unchanged. The policy still
requires exact result digests and counts and does not approve runtime support,
cryptographic safety or absence of dependency vulnerabilities. Source drift,
changed/new results and excess duplicates remain actionable. Final hosted CI and
the integrated main-branch analysis must validate this reviewed rebind.

## Domain model review — December 15, 2026

The release scanner built from the product sources in `5683b3a8` analyzed all
248 prepared inputs. The 802 raw references include four additional matches
against a synthetic repository read in the pipeline test. Consolidating saved
TLS evidence handling removed two matches. The remaining 12 saved-format
references describe the version of stored evidence. The corresponding bindings
now follow the format type from `migration/mod.rs` to `migration/evidence.rs`.

Independent review compared source context, complete canonical result digests,
locations and duplicate counts against the 42 active file entries. The review
preserved all 373 out-of-scope historical entries. A changed file or result
still requires review, including extra copies of a previously reviewed result.
