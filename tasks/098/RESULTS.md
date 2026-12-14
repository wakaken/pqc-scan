# Task098 results — C09/C10 OpenSSL reference examples

Scope: C09 (`openssl-c`, `openssl-cxx`) and C10 (`ruby-tls`) only. The original
acceptance criteria in [task.yaml](task.yaml) remain unchanged. No task099 or later
work, commit, push, merge or publication is performed.

## Implemented and actually executed

The owned Before/After clients retain OpenSSL and configure X25519 and
X25519MLKEM768 respectively. Both validate the dedicated peer certificate and a
nonempty expected hostname, require TLS1.3 and inspect the actual negotiated group.
C and C++ each compile and execute independently with GCC/G++14.2.0 and OpenSSL3.5.4,
default provider. Ruby executes with Ruby3.4.7, openssl gem4.0.0 and linked
OpenSSL3.5.4, checking setter and getter availability independently.

[Native receipts](evidence/20261207-openssl-01/fixture-contracts-final5.json) bind
complete displayed code, provisioning harness, immutable images, actual compiler,
loaded wrapper/libssl/libcrypto hashes, fixed commands, exits and raw observations.
Before and After each reject an invalid group, unsupported old draft group,
non-overlapping peer group, wrong trust root and hostname mismatch. Native controls
also reject an unavailable provider and a restricted backend. Actual base gem3.3.0
lacks `groups=`; the controlled getter-removal case is explicitly a branch control,
not a claim about another compiled wrapper. The restricted Ruby backend actually
rejects `SSL_CTX_new` with no available ciphers; it is not labeled an old-version run.
Keys exist only in the isolated container's temporary filesystem and are not logged.

Seven retained primary sources independently establish setter/getter spelling,
OpenSSL EC/ECX/ML-KEM build conditions, provider, certificate and hostname checks.
Hybrid key establishment is not PQC certificate authentication. Compiler/configuration
acceptance, skips and support checks are not counted as successful connections.

## Selection and compatibility corrections

The new context enriches only existing findings. C reuses its already-resolved
public configuration reference; it does not repeat C binding/literal resolution or
consume C# Names fuel. Ruby uses a separate bounded syntax index, rejecting ambiguous
or rebound receivers, explicit dynamic method replacement, class/namespace escape,
constructor-order and scope ambiguity. Its bounds are512KiB,100000 nodes further
limited by the configured node budget, and16 direct SSLContext bindings.

The fixed C/C++/Ruby input comparison at jointly varied budgets0..1023 preserves
legacy detections, inspection status and diagnostics. It is not an independent
sweep of every fuel dimension or proof for arbitrary inputs. Independent review
also confirms no new shared-fuel resolution call in the changed path.

Actual CLI acceptance exposed a Ruby scoped-name error. It was corrected to
`package=openssl` → `library=ruby:openssl` → `project.library.ruby:openssl`.
Real Gemfile/pipeline coverage confirms exact, old, above, constraint, missing,
sibling and conflicting declarations; conflict receives no code.

The full workspace test also exposed overlap between new exact-environment Ruby
Capabilities and existing generic wrapper queries. The new direct-reference
Capabilities now use `implementation:ruby-openssl-4.0.0-openssl-3.5.4`; existing
`library:ruby-openssl` records remain byte-identical. Setter/getter have separate
canonical method conditions, and the recipe requires both. The unchanged generic
regression and new missing/false/true/other-method controls pass.

The original public Rust/CLI interfaces, detection/risk/assurance, identities,
ordering, masking and finite path/symlink/read boundaries are preserved. Report095
UI redesign is not resumed. The existing manual-copy workflow is used.

## Historical failures and validation boundary

All superseded failures, interrupted candidates and independent NEEDS_CHANGES or
corrected conclusions remain under evidence. Rejected source/binary/draft raw copies
were retired only after lossless archives and byte-for-byte verification; their
archive receipts preserve original locations and hashes. Earlier PASS is never an
unconditional proof for a later candidate.

The original checkout's known task_ids failure from historical task089/090 layout
remains failed. Integrated tests use the previously approved selected-source
boundary, retaining direct task definitions and frozen integration inputs while
excluding historical evidence trees. Selected-source success is not original-root
full-suite success. Task097's155 indexed records and terminal hashes were checked
for preservation, not reused as unconditional098 product proof.

## Final-source validation

HEAD `1b97b179c39f4e4409e7799c5dc321e0da249717`; dirty product snapshot
`53805b7d5a88acb6834f1470a560c347854faeae51b80a0e7be9996aa809d76b`
(569 product files,97 dirty). Rust1.93.1, locked/offline dependencies, jobs2,
nonincremental debug0 builds and isolated short temporary directories are recorded
in each receipt. Compatible pre-existing configuration caches were reused sequentially;
concurrent default/all/optional writers used separate selected-source copies.

| Check | Actual result |
| --- | --- |
| Default full workspace |1,297 passed,0 failed,3 existing ignored. |
| All-feature full workspace |1,363 passed,0 failed,5 existing ignored. |
| Default/all all-target Clippy |Warnings denied; exit0 on final source. |
| Default/all workspace build |Exit0 on final source. |
| Format |`cargo fmt --all -- --check`, exit0. |
| Optional tls/ssh/kex/combined |32 startup/remediation tests,0 failures;14 actual CLI startup/KB/help commands pass. |
| Report interaction tests |3 Node tests pass; actual browser observations remain separate. |
| Native C/C++/Ruby owned execution |Before/After authenticated TLS1.3 dedicated connections and all required rejection controls pass. |
| Publishable knowledge |3,676 records validate; exactly25 added,all3,651 old records unchanged; old engine rejects the new gated capability. |

[Validation index](evidence/20261207-openssl-01/validation-index-final5.json)
binds412 retained receipts/artifacts without recursive self-hashing. Mandatory final
checks are explicitly named; older failed or stopped attempts are not promoted to
passing results. Test executable maps are identical before/after actual test execution.

The final default `cargo build` output differs from the test-compiled CLI bytes.
The original bytes remain in a verified lossless gzip. Final EN/JA and old-KB CLI
acceptance was therefore repeated against the actual final build binary SHA256
`234d3ef2996aecda337408808a8eb89852efc2689a73c0c2e58534052c877aab`.
[Binary reconciliation](evidence/20261207-openssl-01/binary-reconciliation-final5.json)
records that boundary, rather than assuming test/build profile byte identity.

## Final report and compatibility acceptance

[Final CLI acceptance](evidence/20261207-openssl-01/cli-acceptance-final5build.json)
finds74 findings and exactly10 intended files with complete reference examples.
Finding fields other than the authorized guidance additions, identity, ordering,
risk, CBOM and dependency SBOM match the immutable097 baseline and old-KB control.
Native projection preserves81 observations and89 assets, coverage, diagnostics,
assurance, occurrence keys and reference integrity. Only run-scoped observation IDs
are replaced with their unchanged occurrence keys and run.id/generated_at removed
for that comparison; all other fields and ordering compare exactly.

Whole displayed Before/After bytes equal the reviewed/executed fixture. Exact,
old,above,missing,constraint and canary Ruby declarations receive the appropriate
current/future-target explanation; conflicting declarations, wrong library, wrong
purpose, shadowing, dynamic/rebound method contexts and sibling project declarations
do not receive concrete code. Secrets remain masked; injected markup is escaped;
SARIF contains no automatic fixes. An absent example is not a safety finding.

[Browser acceptance](evidence/20261207-openssl-01/browser-acceptance-final5build.json)
records actual EN/JA desktop1280×900/narrow390×844, light/dark, keyboard focus,
reference expansion, native manual After-only copy and loaded-origin-unavailable
observations, with precise reuse boundaries. C++2,469/Ruby1,456 copied characters
match their entire After after explicit terminal-newline normalization. No dedicated
copy button was added. No cold offline reload or OS-wide disconnection is claimed.
Native visual captures are retained in this chat; no fictitious screenshot paths
are recorded. The final build report was freshly reloaded and its Ruby-old guide
expanded, with generation2026/12/07 15:43:54 JST. Full EN/JA HTML, scripts, styles,
localized data and code equal the previously observed final-source report except
for the two generated-time elements, supporting the narrower reused observations.

The final [Japanese HTML](evidence/20261207-openssl-01/cli/reports/ja/report.html)
and [English HTML](evidence/20261207-openssl-01/cli/reports/en/report.html) are retained.
Partial inspection remains visibly partial (20 analyzed,8 partial owned static files);
reference guidance does not upgrade inspection completeness or assurance.

## Preservation and storage

[Baseline preservation](evidence/20261207-openssl-01/preservation-final5.json)
confirms no baseline file removal and no changed task record outside098. Existing
092–097 changes, all historical task definitions and original acceptance criteria
remain. Source, tests, formal/benchmark assets and old run evidence were not cleaned.
Only new098 redundant source/binary copies were removed after processes exited and
all archived bytes were checked. Source archives preserve original paths and hashes.

Retained098 evidence is approximately91MiB including compressed source/binaries;
the retained canonical source and executable bring total run-owned retained material
to approximately185MiB, within the explained240MiB budget. Reports/logs are below
100MiB and free storage exceeds15GiB. No scanned project, its dependencies or arbitrary
KB content was executed. No task099+ work, commit, push, merge or publication occurred.

## Independent assessment and closure

The independent whole-task [technical assessment](evidence/20261207-openssl-01/independent-technical-final5.json)
is **PASS** for implementation correctness, test adequacy and all owned C09/C10 criteria.
Reviewer: `/root/independent_api`; technical receipt SHA256
`b523272476519783de5757c0a6c81739c8ab7c88d5384e5d6f8f4be972254e69`.
[Independent review](REVIEW.md) records its applicability and remaining historical limits.
The author then recorded task completion and synchronized dated EN/JA roadmap notes,
preserving the original task definition and older roadmap statements as history.
The subsequent [post-record reconciliation](evidence/20261207-openssl-01/independent-post-record-final5.json)
and terminal bindings distinguish these documentation/status changes from unchanged
product source and validation inputs. This completion is only098;099 onward remain unstarted.
