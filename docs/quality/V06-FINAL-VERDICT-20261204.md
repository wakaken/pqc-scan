# v0.6 final release verdict — 2026-12-04

**HOLD / NO-GO for publication of the current candidate.** No new implementation
or roadmap-specification defect was found, but the newly packaged network
variant's installed scan failed with ENOSPC. Its final successful output/schema
and package/report acceptance remain incomplete. Earlier READY evidence and the
successful 35-report UI checks cannot substitute for those missing checks.

This supplements the historical [release closure](V06-RELEASE-CLOSURE-20261203.md)
without rewriting that record or changing task088's historical state. Governing
requirements remain [ROADMAP](../roadmap/v0.6/ROADMAP.md),
[KB-DESIGN](../roadmap/v0.6/KB-DESIGN.md),
[CURRENT-STATE](../roadmap/v0.6/CURRENT-STATE.md) and all ten original
[task088 acceptance criteria](../../tasks/088/task.yaml).

Evidence: [/Users/waka/development/pqc/pqc-scan-evidence/v06-final-verdict-20261204](/Users/waka/development/pqc/pqc-scan-evidence/v06-final-verdict-20261204).

## Requirements reconciliation

| AC | Requirement | Current disposition |
| --- | --- | --- |
| 1 | Pinned immutable upstream and schemas | Retained PASS; bytes unchanged. |
| 2 | Usable seed covering existing knowledge uses | Retained PASS; 139-rule/20-handler accounting, reviewed Ruby addition and B1/B2 closure remain applicable. |
| 3 | Independent formal admission, provenance and preserved unknowns | Retained PASS; 3,271-record admitted package unchanged; no new admission. |
| 4 | Independent immutable Knowledge API and per-run selection | Retained PASS; implementation unchanged. |
| 5 | Move descriptive knowledge tables out of consumers | Retained PASS; prior ownership/caller matrix and B1/B2 closure remain applicable. Parsing, privacy, binding and concrete handshake implementations intentionally remain code. |
| 6 | Compatibility, privacy, resource, assurance, identity and public contracts | Retained PASS for the reviewed UI change; approved assessment-v2 and Ruby API amendments remain unchanged. |
| 7 | Same-binary data-only end-to-end demonstrations | Prior source-applicable A/B proof retained; no fresh A/B execution with the new candidate is claimed. |
| 8 | Offline selection, validation, provenance, packaging and maintenance | PARTIAL for current artifacts: new archives prepared and checked; static installation/scan passed; final network installed scan failed with ENOSPC. |
| 9 | Final-source, feature, CLI, schema, browser, OSS and independent reviews | INCOMPLETE: prior engine and current UI evidence remain applicable within scope; final successful network output/schema/package acceptance remains outstanding. |
| 10 | Exclude new agility/graph/syntax/protocol analysis and hosted/full automation | Retained PASS; no excluded feature, held performance run or disabled CI was activated. |

Phases 0–4 retain their prior closure. Phases 5/6 cannot close the current
candidate while its required final distribution/integrated checks are incomplete.

## Source and report checks

HEAD is `f839cc796b0b347989ad7a0d7925d3ab8dfe6709` with existing uncommitted
changes. `source.json` binds the actual inputs; HEAD alone is insufficient.
Against the prior 514 product/build/test/data/schema and 19 documentation inputs,
only `compact.js` and the paired REPORTS guides changed. The updated controller
test is separately bound. Rust source, dependencies, KB data, rules and schemas
are unchanged, supporting scoped reuse of the earlier engine evidence rather
than a claim of fresh full-workspace reruns.

The UI fix has independent implementation/test approval, 33 passing UI tests
(including 19 controller tests) and 28 passing Rust report tests. Actual browser
verification covered all 35 reports, 619 recorded states, 10,105 file entries,
3,120 directory nodes and 279,146 badge comparisons with zero discrepancies.
Seventy-eight selected paths cover every detected source-language family in the
11 mixed-language products, inventory-only cases and the two reported headers.
Ruby/OpenSSL's header shows six all/inventory references and zero candidates;
wolfSSL's reported header shows eight. No severity promotion was introduced.

All 35 machine-JSON/tree/occurrence file sets agree. Derivative HTML hashes and
reverse-controller byte equality are checked. These are historical OSS scan
results with updated display code, not 35 new scans or complete ground truth.
The original 27-primary/eight-comparison and 31-Partial/four-Complete accounting
remains unchanged. The retained browser helper snapshots require their persistent
REPL bindings; `all35-harness-binding.md` explains their two observer versions
and does not present them as standalone replay programs.

Detailed [35-report evidence](/Users/waka/development/pqc/pqc-scan-evidence/report-tree-all35-verification-20261204/VERIFICATION.md)
and the earlier independent UI reviews remain preserved.

## Current distribution artifacts

The older retained binaries contained the old controller, so they must not be
published as the corrected release. Both new candidates contain the current
controller exactly once, old controller zero times, and start as version0.6.0:

| Variant | Executable SHA-256 |
| --- | --- |
| static | `1ea3a05c9e3e6ce14a8590c5b47298fb2bab5e630ded23ab09c6fe2ba6cb86ff` |
| network | `a859c9bfa4cd8211d84db2546421b1409368c1f6f6c44511164c87c4851b4e36` |

Static build and final actual network recompilation passed. The accepted final
network build log has no warnings. Both archive pairs were independently
generated, compared byte-identical and archive-verified. Static's actual tar
extraction, installed version, publishable-KB validation, offline all-format scan,
feature surface and emitted current-controller HTML passed.

Network nonbinary members were extracted; its binary member was fully hashed
from the archive, matched to the retained candidate and installed via a hard link
to those exact bytes to save disk allocation. This is a disclosed local evidence
storage optimization, not a shipped installer change. Installed version and KB
validation passed, but the scan failed with ENOSPC in two distinct output
directories. A later attempt after further storage deduplication could not even
create its redirected stdout file. None is counted as a pass.

`package-install-verification.json` contains the successful static row only.
`package-install-final-verification.json` was not produced because its producer
stopped at the failed network scan. Current successful outputs have not completed
the final official-schema/semantic/receipt-byte and packaged-report acceptance.

## Failures, reviews and remaining gate

The first network Cargo command returned zero despite an ENOSPC strip warning
and a truncated3,344-byte executable. Content/startup checks rejected it and a
cached retry. Rejected bytes/logs/fingerprint were preserved; only the subsequent
real recompilation and valid binary are accepted. Later package/scan ENOSPC
attempts are separate from successful checks.

Test executables were preserved with decompressed-hash-verified archives.
Regenerable compiler intermediates in the unused isolated loader target were
removed; over1GB logical removal yielded only about6MB physical headroom.
Verified identical current executable/archive storage was deduplicated without
changing bytes. Source, tests, formal assets, historical evidence and retained
release bytes were preserved. Broad personal-data or historical-evidence cleanup
was not attempted. The necessary physical headroom is unmeasured; the reported
roughly120MB was demonstrably insufficient.

Independent implementation and test/evidence reviewers retain their identities
and assigned `codex:gpt-6.1-sol@high` model. Their final records reside in this
audit's evidence directory. Approval of this honest HOLD decision does not mean
the outstanding checks passed or authorize publication.

To change the verdict: obtain sufficient writable physical disk space; complete
the installed network scan in a fresh output directory; validate successful
current outputs, official local schemas, unchanged machine semantics and exact
receipt artifact hashes; finish applicable packaged-report acceptance; then have
the retained reviewers confirm the final bindings. Preserve this HOLD record and
record the subsequent result separately.

Committing verified changes, binding release provenance to the intended tag,
signing where required and publishing remain separate operations. No commit,
push, tag, signing or publication was performed by this assessment.
