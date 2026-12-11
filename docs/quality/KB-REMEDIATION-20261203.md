# v0.6 KB remediation and loading-cost investigation — 2026-12-03

**Status: completed within the declared remediation and measurement scope.**
The prior F1–F3 release blockers are resolved; independent reviews found no
unresolved blocker in this evaluated scope. This is a local release-readiness
assessment, not a publication action or a claim that every KB fact or target is
safe. This
follow-up addresses the four requests in the remediation handoff. It preserves
[the independent audit](KB-VALIDATION-20261203.md), task088's historical records,
original labels/results and existing user changes. No commit, push or publication
is part of this work.

Detailed source bindings, commands, raw results, failures and independent reviews
are retained in [the new evidence directory](/Users/waka/development/pqc/pqc-scan-evidence/kb-remediation-20261203).
The starting HEAD is `f839cc796b0b347989ad7a0d7925d3ab8dfe6709`; tested changes
are uncommitted and require their recorded file hashes, not HEAD alone.

## 1. F1–F3 corrections

- **F1:** unresolved `parameter_rule` applicability now enters the existing
  knowledge-uncertainty channel. Missing optional knowledge and false conditions
  remain distinct. Known parameters and independent failures remain available;
  unsupported certainty cannot become Pass. The regression failed before the fix.
  The original seed's 30 rules were unconditional: this was a supported-update
  defect, not evidence that every current-seed parameter assessment was wrong.
- **F2:** RSA modulus rules consume the semantic size kind produced only by a
  successful KB-selected DER integer decoder. They no longer have a second OID
  table. One unchanged executable tests unregistered/registered OAEP metadata,
  malformed integers, non-RSA input and exact preservation of the control finding.
  Mutated public certificate fixtures do not establish signature validity or trust;
  synthetic registration is not production admission of OAEP support.
- **F3:** the active task050 study invokes `migration-review-v2` and expects
  `scan.assessment.v2.json`. Its shared real command is exercised by a CLI smoke
  test. Historical v1 readers, schemas and evidence are retained. The existing
  large threshold-control test's 10-second deadline was insufficient; the failed
  attempt is retained and the bounded deadline is now 180 seconds.

## 2. False-positive investigation

The original 57-unit truth remains unchanged. `puts 'ML-DSA-65'` is a true API
false positive. With explicit user approval, the Ruby handler now requires a
registered nominal PKey call's first literal algorithm argument. The old literal
matcher still supplies evidence, finding anchors and observation spans. Printing,
quoted code and unrelated receivers do not become API references. Visible constant
writes are distinguished from index writes, unrelated child classes and other
lexical namespaces. Bounded ownership work never converts exhaustion into root
scope or complete inspection. A separate privacy traversal protects other arguments regardless of algorithm
literal, selected rule handler, namespace provenance or eligibility-work exhaustion.
Dynamic algorithms, shadowed namespaces, aliases/hashes and oversized call
boundaries are tested with canaries across all output files, including regex-only
custom rules. This is independent of whether an API finding is eligible.

The Python import in `alias.py:1` is a real static API reference under the protocol;
its absence from the line-2-only annotation is an annotation/scoring mismatch,
not grounds to suppress an import. Imports, calls, execution and provider support
remain different claims. Any original-score FP from this location is reported as
such; no label or denominator is silently changed.

The prior 35 OSS outputs contain 65,886 findings under 119 rules. The bounded
candidate pass examines all five Ruby API references and 14 explicit Python import
references, plus literal-node API candidates. The five Ruby references are actual
PKey calls in ruby/openssl tests and must remain. This is a source-bound review of
selected patterns, not independent truth for all findings or new holdout accuracy.
The candidate inventory and final comparisons retain the exact scope and source
hashes.

## 3. Knowledge migration and retained processing boundaries

The package now has 3,230 records in 106 declared files, including 13 new admitted
source/detection records. The existing Ruby rule changes adapter, not its algorithm
spelling matcher. Independent data admission uses `/root/remediation_review`,
assigned `codex:gpt-6.1-sol@high`; retained source bytes and draft-object hashes are
separate evidence. Synthetic executable-update proofs never admit scientific facts.

| Change | Ownership after remediation |
| --- | --- |
| RSA OID eligibility | KB-selected decoder and its typed result; no consumer OID list |
| Private-key detection prefilter | Removed; selected key rules own matching, and every direct detector match is masked with the existing identity sentinel |
| CMake OpenSSL/liboqs alias mapping | Snapshot lookup with bounded output-name validation and consulted-record trace |
| Java parameter-constructor spelling | Snapshot descriptors; constructor parsing and existing rule dispatch remain Rust |
| Ruby PQC call names | Snapshot descriptors; literal/context/namespace parsing and work limits remain Rust |
| Candidate families and parameter choices in the web form | Captured session KB only; missing/empty data has no legacy JavaScript catalog fallback |
| RSA-name-specific report advice | Removed in favor of the existing general algorithm/parameter check; no separate frontend RSA classifier |
| Python-rule-specific signing advice | Removed; the existing generic source/issuer tracing flow remains |

The detailed residual inventory classifies 209 runtime Rust string candidates, one additional numeric-only TLS classification,
and five
JavaScript matches, with file hashes and explicit reasons. Retained code includes bounded DER/PEM syntax, secret masking
and finite positional taint handlers; these must protect unsupported/user-selected
knowledge too. SHA-256 integrity fields, fixed protocol implementations and output
wire identifiers describe operations actually performed, not selectable risk facts.
Saved context-v1 has a deliberately closed family/support vocabulary and legacy
unknown-purpose narrowing; formal roles and migration candidates still come from
the snapshot. Historical `technical::source` descriptors remain public v1
compatibility entrypoints.

Two optional active-probe classifiers remain **knowledge migration candidates**,
not parsing or handshake logic. The legacy SSH offer classifier maps names to
construction/provenance/RFC references (eight groups); its public candidate fields
are `&'static str` and its public `SshOffers` methods accept no snapshot. Arbitrary
selected-KB metadata needs an owned-metadata/snapshot-injection API design that
preserves this contract. The TLS negotiated-group numeric table also remains;
its output is already owned, but `TlsProbe::new(options)` and legacy probe output
hold no selected snapshot or KB provenance. Connecting it requires a separate
snapshot/unknown/provenance design, without changing verified-handshake semantics.
Both remain active consumers and are explicitly separated from fixed client offers,
wire parsing and actual negotiated verifier constants. They have not been migrated.

The frontend's `GO_TLS_RSA_IMPORT` association is specifically a legacy provenance
adapter: an old import observation stays library-reference-only instead of implying
configured TLS or RSA execution. It does not decide cryptographic safety or admit
an algorithm. Generalizing that legacy observation contract is a separate schema
question; this follow-up does not change saved formats. Generic UI questions,
operation labels and grouping state remain presentation logic. These dispositions
do not claim that all cryptographic strings or every possible semantic hardcode
have disappeared.

## 4. Loading-cost investigation

Measured after independent acceptance of items 1–3, using a pristine release
binary and an isolated diagnostic copy. The unchanged formal package is 107 files
including manifest, 4,148,635 bytes. The diagnostic records exclusive stage time;
57 process samples and 36 scan outputs pass digest/full-record fingerprint,
strict native/assessment identity, schema, projection and artifact checks.

Explicit diagnostic first loads were 104–128 ms; later-load process means were
94–96 ms. YAML deserialization plus its syntax guard accounts for about 54% of a
representative later load, bounded filesystem acquisition 19%, semantic/reference
validation 12%, file hashing 8%, and index work below 1%. The JSON-direct diagnostic
on the same JSON-compatible curated data takes about 48 ms for later loads while
retaining hash/schema/semantic checks. This is an experiment, not a production
optimization or arbitrary-YAML compatibility claim.

The explicit-KB scan currently initializes bundled knowledge when loading rules,
then initializes the selected package; trace counters confirm two initializations.
On the 57-file / 25,664-byte public example workload (55 scanned, two skipped),
pristine release median wall times are 322 ms for JSON, 314 ms SARIF and 368 ms all
formats with explicit KB; bundled JSON is 227 ms. All-format report work is about
83 ms versus JSON's 30 ms in the diagnostic stage observations. CPU/RSS are whole
child-process measurements, not per-stage allocations; raw first/subsequent
process values and timer effects remain recorded.

Priorities are to avoid initializing unselected bundled knowledge and investigate
a strict JSON path, before considering execution artifacts/cache or reference-
closed partial loading. Initial schema compilation is 9–12 ms, so validator reuse
is a secondary lead; the record validator already serves all 102 curated files.
Initialized snapshot reuse does not reload knowledge. No cache, partial loader,
storage-format change or production optimization has been implemented.

[The detailed loading report](/Users/waka/development/pqc/pqc-scan-evidence/kb-remediation-20261203/loader-profile/REPORT.md)
retains stage tables, command/configuration/resource bindings, initial wall outliers,
observer effects, improvement tradeoffs and unknowns. Measurements are local on
Apple M4 Pro/macOS, not an OS-cold-cache study, large-OSS throughput guarantee or
actual CI-runner validation. No time/memory acceptance budget was invented.
Independent performance/evidence review passed in
`loader-profile/measurement-review-final.md`. Implementation correctness, test
adequacy and measurement reviews used the assigned `codex:gpt-6.1-sol@high`
reviewer, independently of the author.

## Integrated verification and remaining limits

The whole default workspace and optional-feature suites passed. A later Ruby-only
privacy correction is covered by the full detector package, all-feature workspace
Clippy and the 42 data-update tests in both default and optional-feature builds.
The final boundary additions rerun those 42 tests; their receipts identify the
actual tested binaries. Formatting, all 89 frontend tests and the real F3 CLI smoke
passed. Authoring and independent semantic checks passed 13 tests. The unchanged
truth scores are reference tuning TP14/FP1/FN0/TN6, old exposed holdout
TP3/FP0/FN0/TN2 and external12 TP6/TN6. These are observed fixture results, not a
claim of broad population accuracy or a new independent holdout.

Rendered observations cover EN/JA, desktop/mobile, keyboard details and loaded
offline behavior. They are bound to the earlier quality binary; the frontend,
formal KB and sample behavior remain applicable to the final source, as recorded
in `final-product-applicability.json`. JSON-only checks are not substituted for
rendered acceptance.

The final OSS selection remains exactly 35 (27 primary, eight comparison). The
nine repositories containing any regular Ruby file require final-binary scans;
26 have no Ruby files and use explicitly scoped historical execution reuse.
The Java language guard has a separate formal-KB selector/trace equality proof.
Source/input/configuration bindings and strict native identity checks are retained.
An initial final-binary attempt was NotRun because available disk fell below the
harness's four-GiB admission boundary. Only inactive task-generated Cargo
incremental caches were removed; binaries, libraries and evidence were preserved.
New attempts retain the original protocol and Python environment. Failed attempts
are not successful execution samples. All 35 selected results passed official schema/projection checks, KB trace/source
closure, strict report/native/diagnostic comparison and terminal receipt
revalidation. Exactly nine are new final-binary executions and 26 are scoped
historical execution reuse. All 35 executions succeeded; inspection states remain 31 Partial and four Complete
under the descriptive protocol. Partial coverage (including unenumerated
population) is preserved; neither state establishes cryptographic safety. No independently admitted truth exists for
every OSS finding. `final35-reconciliation.json` retains counts and per-repository
coverage. Independent integration review accepted items 1–3 in
`implementation-test-review-final.md` with no unresolved technical finding. Preliminary failed
runs remain in the evidence directory. The initial failures from an unregistered
Ruby descriptor shape and an old fixed seed count are not successful final checks.
No production CI runner or publication is claimed.
