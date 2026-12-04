# v0.6 release readiness after final verification — 2026-12-04

**Verdict: READY / GO for the agreed original v0.6 scope.** The storage-related
verification hold is closed. Both current macOS/aarch64 distribution variants
were ordinarily extracted from their retained archives and successfully run
offline. Final output/schema/identity/provenance and actual packaged-HTML checks
passed. Publication remains a separate action.

This is a new result after the preserved
[HOLD verdict](V06-FINAL-VERDICT-20261204.md); it does not rewrite the failed runs,
earlier reviews or task history. It also incorporates the prior
[implementation closure](V06-RELEASE-CLOSURE-20261203.md), approved report-tree
fix and [all-35 HTML verification](/Users/waka/development/pqc/pqc-scan-evidence/report-tree-all35-verification-20261204/VERIFICATION.md).

Evidence root:
[/Users/waka/development/pqc/pqc-scan-evidence/v06-final-completion-20261204](/Users/waka/development/pqc/pqc-scan-evidence/v06-final-completion-20261204).

## Original roadmap requirements

The governing scope remains [ROADMAP](../roadmap/v0.6/ROADMAP.md),
[KB-DESIGN](../roadmap/v0.6/KB-DESIGN.md),
[CURRENT-STATE](../roadmap/v0.6/CURRENT-STATE.md) and all ten original
[task088 acceptance criteria](../../tasks/088/task.yaml). No requirement,
scientific admission, truth label, quality threshold or excluded feature was
changed to close the hold.

| AC | Requirement | Final disposition |
| --- | --- | --- |
| 1 | Pinned immutable upstream and schemas | PASS; original bytes and separation remain unchanged. |
| 2 | Usable initial coverage of existing knowledge uses | PASS; previous 139-rule/20-handler accounting, reviewed Ruby addition and B1/B2 consumer closure remain applicable. |
| 3 | Independent formal admission/provenance; unknowns preserved | PASS; the same 3,271-record admitted seed is retained, with no new assertions admitted here. |
| 4 | Independent immutable Rust API and per-run snapshot | PASS; loader/API/cache/isolation implementation evidence remains applicable. |
| 5 | Remove descriptive knowledge tables from consumers | PASS; prior ownership/caller and canonical-data closure remains applicable. Syntax, binding, privacy, parser limits and concrete handshake implementation profiles intentionally remain code. |
| 6 | Compatibility, privacy, resources, assurance, identities and public contracts | PASS; prior assessment-v2 and Ruby API amendments remain accepted; the UI changes count/filter presentation only. Current machine semantics, IDs, references and traces also pass fresh checks. |
| 7 | Same-executable data-only end-to-end demonstrations | PASS through retained source-applicable A/B evidence. No fresh A/B execution with the new candidate is claimed. |
| 8 | Offline selection, validation, provenance, packaging and maintenance | PASS; both current archive variants now pass ordinary full extraction, installed KB validation, actual offline execution, surface and exact output-byte checks. |
| 9 | Applicable final-source/feature/CLI/schema/browser/OSS checks and independent reviews | PASS with explicit scoped reuse of earlier engine evidence plus the current UI, all-35 reports and final package/output/browser checks. Final independent confirmation is recorded in this evidence root. |
| 10 | Excluded new analyses, hosted distribution and full automation | PASS; no excluded feature, held performance measurement or disabled CI was activated. |

Phases 0–4 retain their previous closure; the newly successful distribution and
integrated checks close the remaining phase 5/6 gates. No blanket claim that all
tests, admissions or OSS scans were freshly repeated is made.

## Source and executable binding

HEAD remains `f839cc796b0b347989ad7a0d7925d3ab8dfe6709` with recorded uncommitted
changes. `source.json` binds the current inputs and the prior receipt. Every one
of the 514 product/build/test/data/schema, 19 guide and additional controller-test
hashes still matches. Storage cleanup and this completion changed no product
source, dependency, rule, KB record or schema.

The sole product delta since the earlier implementation closure remains the
approved `compact.js`; its paired REPORTS guides and controller tests are bound
separately. The historical default/full-feature, data-only, protocol, privacy and
accuracy evidence therefore retains its documented applicability. The UI fix's
33 UI tests (including 19 controller tests) and 28 Rust report tests remain the
applicable affected-code evidence, not a newly repeated full-workspace run.

| Adopted variant | Executable SHA-256 |
| --- | --- |
| static | `1ea3a05c9e3e6ce14a8590c5b47298fb2bab5e630ded23ab09c6fe2ba6cb86ff` |
| network | `a859c9bfa4cd8211d84db2546421b1409368c1f6f6c44511164c87c4851b4e36` |

These are the valid rebuilt candidates, each with the current controller exactly
once and old controller zero times. Older executables and the truncated ENOSPC
outputs remain excluded. The new installed copies match these hashes, have link
count 1 and were fully extracted from the archives, including the executables;
this completion requires no hard-link or APFS-clone installation accommodation.

## Storage recovery

Main confirmed no running Cargo/Rust compiler and no selected open compiler
intermediate. Cleanup selected only `.rlib`/`.rmeta` files directly under
`target/**/{release,debug}/deps` in this worktree, rejected symlinks, and rechecked
inode/size before unlinking. These are regenerable compiler intermediates.

`compiler-cache-candidates.json` and `storage-cleanup.json` record all 15,114
paths. Logical size was 13,464,477,384 bytes. Reported free space rose from
153,255,936 to 11,800,879,104 bytes: an actual measured increase of
11,647,623,168 bytes. The end-of-work measurement is recorded separately after
new validation outputs. Logical removal and physical free-space increase are
not conflated. Source, executed-test archives, benchmarks, formal assets,
historical measurements/reports and adopted release executables were preserved.
No personal-data cleanup, reboot, swap manipulation or system protection bypass
was performed.

## Newly completed artifact and output checks

- Both static/network archives were member-checksum verified and ordinarily
  extracted in new directories. Retained independently generated archive pairs
  remain byte-identical, with their previously disclosed storage deduplication
  separate from the original repeat-generation evidence.
- Installed version, exact publishable selected KB and command surfaces passed.
  Four actual scans completed with exit 0: each variant in legacy and
  CycloneDX 1.7 export modes, with cache disabled and one scanner thread. These
  use the existing controlled fixture, not a new 35-repository rescan.
- Twenty documents passed pinned official local schemas with remote resolution
  disabled: native inventory, SARIF, assessment-v2, knowledge receipt and, where
  requested, both CycloneDX 1.7 projections. Legacy formats retain their own
  reference/projection checks; no invented official schema is claimed for them.
- New machine findings and order match the prior successful reference. Stable
  asset/reference identities and independently derived run-local/assessment IDs
  agree; diagnostics differ only by their generation timestamp. Assessment
  meaning, exact selected KB digest, source editions and actual consulted trace
  remain unchanged. An arbitrary stable-ID mutation is rejected.
- All 44 receipt-listed artifact byte lengths and SHA-256 values match actual
  published files. The served browser copies are byte-identical to those output
  files. Actual generated HTML contains the current controller once.

Commands, environments, exits and output hashes are retained in `commands.json`,
`package-install-final-verification.json` and `output-verification.json`. The
isolated schema environment and package versions are pinned in
`schema-environment-freeze.txt`; it is verification tooling, not a new product
dependency.

## Actual browser acceptance

The newly emitted static and network HTML were loaded from a dedicated loopback
report directory. Ten observed states check all 53 file badges, 47 directory
badges and 276 human-view occurrences in each inspected state, with no count
discrepancy. Actual tree selection shows an inventory-only file as 0 candidates
with an explanation and 1 all-mode result with badge 1. Search/severity/test
filters and English/Japanese state restoration also agree.

Native Enter changes the selected file, Space expands the folder, and Escape
closes rule help and returns focus. A 390px viewport has scroll width 390; the
desktop/mobile captures remain. With only this audit's HTTP server stopped, the
loaded report still switches candidate/all, language and theme correctly. The
server was resumed and the temporary viewport reset. The temporary verification
tab was closed; the user's OSS viewer was not replaced by a fixture report.

`browser-observations.json`, `browser-interactions.json`,
`browser-loaded-offline.json`, `browser-checks.json`, source bindings and JPEGs
retain these observations. The dedicated fresh-output viewer is
[available locally](http://127.0.0.1:54134/index.html). The existing all-35 OSS
viewer remains [separate](http://127.0.0.1:51295/index.html).

The earlier all-35 native checks remain: 619 states, 10,105 file entries,
3,120 directories, 279,146 badge comparisons, 78 selected paths and 11
mixed-language products, with no discrepancies. These are historical OSS scan
data with current UI, not complete truth for every finding or new OSS accuracy
measurements. The original 27-primary/eight-comparison and
31-Partial/four-Complete inspection accounting remains explicit.

## Retained unsuccessful attempts and reviews

All earlier ENOSPC failures and the HOLD verdict remain. This run's initial
helper incorrectly required `--kb-dir` on the fixed-profile `ssh-kex` command.
The actual help commands succeeded; the corrected helper retains that check for
`tls`/`ssh` and separately verifies the fixed kex surface, as designed. No product
change or criterion relaxation was used. Initial system Python lacked
`jsonschema`; that failed invocation is retained, and the isolated pinned QA
environment completed schema validation. An ambiguous browser locator was
narrowed to the actual input/select control; the corrected native actions and
readbacks are retained. These failed helper attempts are not counted as passes.

The retained independent implementation and test/evidence reviewers use
`codex:gpt-6.1-sol@high`. Their new final records in this evidence root confirm
the completion bindings, while the earlier HOLD reviews remain unchanged.

## Publication boundary

The original v0.6 implementation and required validation are now complete for
the two declared local macOS/aarch64 variants. No additional implementation fix
is required by the completed checks. This is not a claim of other-platform
binary validation, exhaustive crypto accuracy or an empirical performance result.

No commit, push, tag, signing or publication was performed. The actual tested
dirty source must be captured in the intended release commit, and release
provenance/signing/publication must be bound to that intended version. Do not tag
the old HEAD alone or publish older controller-bearing archives as this corrected
release. Further source changes require their applicable validation.
