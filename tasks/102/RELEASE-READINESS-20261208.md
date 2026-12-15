# v0.6.1 release readiness — 2026-12-08

**Verdict: HOLD / NO-GO for publishing the current checkout as v0.6.1.**
The original remediation implementation acceptance is satisfied within the
verified source/evidence boundaries. Release identity, public release documents
and actual candidate distribution validation are not complete. This decision
preserves task091–102 completion and all historical judgments; technical task
completion does not authorize or establish release readiness.

## Candidate and decision basis

HEAD is `1b97b179c39f4e4409e7799c5dc321e0da249717`, with uncommitted changes.
The current product/test snapshot is
`7f632d869c856c458c92d567a369cdfad2203bbb0d5f1f4bb5049cd4c7cb41ed`
(585 files, 155 dirty). The evaluated normal default/dev CLI is
`target/task095-clarity-builds/default/debug/pqc-scan`, SHA256
`7bf4e50be5b45cdaeeadf2128acc9258a8b1c26ec4f285ef8f9496d42d6a816c`.
It is not a release-profile or extracted distribution artifact.

The governing implementation criteria are [task102](task.yaml) and the English
[requirements](../../docs/user/roadmap/v6.1/REQUIREMENTS.md),
[design](../../docs/user/roadmap/v6.1/REMEDIATION-DESIGN.md),
[migration policy](../../docs/user/roadmap/v6.1/MIGRATION-POLICY.md),
[roadmap](../../docs/user/roadmap/v6.1/ROADMAP.md) and
[ownership](../../docs/user/roadmap/v6.1/TASKS.md).
Distribution expectations come from the existing
[distribution guide](../../docs/user/DISTRIBUTION.md),
[preparation workflow](../../.github/workflows/release.yml),
[packager](../../scripts/package-release.py) and source-bound verification policy.
The v0.6 release approval is historical and is not transferred to new v0.6.1
archives or binaries.

## Release gates

| Gate | Decision | Evidence and remaining work |
| --- | --- | --- |
| Original RG01–RG30 and C01–C15 / 21 subcases | PASS, with scoped reuse | Independent task102 technical/terminal approval, complete component mapping, actual fixed cryptographic operations, safety, same-binary KB A/B and frozen resource evidence remain applicable. No strategy/smoke substitute is used. |
| Current source and original-tree validation | PASS, with scoped reuse | The task-discovery P2 is independently resolved. Original-root workspace evidence is 1339 passed, 0 failed, 3 existing ignored. Targeted default/all-feature task tests, Python and Clippy passed. Current product snapshot equals that final approved snapshot. |
| All-feature / optional configurations | PASS, with scoped reuse | Earlier all-feature workspace 1396/0/5 existing ignored and optional runtime tests/builds/Clippy remain applicable to identical consumed runtime inputs. Only the approved task-discovery tests/metadata changed; affected all-feature task tests were rerun. No fresh all-feature workspace run is claimed here. |
| Real report acceptance | PASS, with scoped reuse | Unchanged renderer/KB/fixtures retain actual task101 EN/JA, desktop/narrow, light/dark, keyboard/native clipboard/readonly full-selection terminal-LF and external-resource-denial observations. Later skill-maintenance control attempts did not reproduce denial and remain unverified attempts; they are not used as passing evidence. |
| Release version / identity | HOLD | `Cargo.toml` and the actual normal CLI still identify 0.6.0, while KB data is 0.6.1. The current packager derives archive name and provenance version from Cargo metadata, so it would label these archives 0.6.0. Align the intended software release version, workspace/lock metadata, rebuilt CLI and provenance. Do not change independent schema/catalog versions merely to align labels. |
| Public release documents | HOLD | `docs/releases/v0.6.1.md` and `.ja.md` do not exist. README and distribution download/version examples still describe 0.6.0. Prepare factual EN/JA notes and current-release links, preserving historical notes. Document capability compatibility, advisory/conditional boundaries and applicable supported distribution target. |
| Exact candidate archives / install / source correspondence | NOT VERIFIED; blocks publication | No v0.6.1 static/network release candidate was produced or validated in this assessment. Bind normal release builds and required source/configuration evidence, package both declared macOS/aarch64 variants, verify checksums/repeatability/contents and ordinarily extract/install/run outside the checkout with the packaged KB/rules. Check actual installed exports and rendered reports. Bind applicable CI/provenance results to that exact candidate; current local tests are not hosted CI or distribution approval. |
| Public guide command correctness | FAIL — P2 documentation defect | English `SCANNING.md` lines61/64 advertise `rules list/show --kb-dir`, which the actual CLI does not accept. A fresh `rules list --kb-dir ...` exits1 with “unexpected argument”. Correct the supported export-rules / rules-dir workflow and check EN/JA factual consistency before distribution. This is the previously reported skill-external drift, now freshly reproduced. |
| Verification-skill breadth | LIMITED; not a release verdict | Smoke33 and remediation261 assertions plus focused tests are useful evidence. They do not automatically execute every criterion, native operation, optional configuration or browser journey. Separate source-applicable evidence above is required. |

## Checks actually performed for this decision

Evidence: [release-readiness directory](evidence/20261208-release-readiness-01/).
No full Rust workspace, browser session, cryptographic operation or release build
was rerun solely to duplicate applicable passing evidence.

- Recomputed all 1892 immutable task102 evidence file sizes/hashes: zero missing
  or mismatched. Technical approval, terminal closeout/index and current bound
  metadata match their recorded hashes.
- Recomputed all 862 immutable task101 evidence file sizes/hashes: zero
  mismatches. Inspected actual final5 EN/JA native manual-copy and external
  resource-policy records; their limitations remain explicit.
- Recomputed all 17 canonical native-operation receipt hashes referenced by the
  component audit; all match. These receipts cover 21 language/role subcases;
  grouped native/configuration receipts are not counted as new operations.
- Rehashed all 2334 frozen final101 input bindings. The five differences are
  exactly the independently approved task-discovery test/guide and earlier
  task101/102 completion metadata. No consumed runtime input differs.
- Verified the task-discovery correction summary, ten command/log bindings,
  metadata, independent approval and current product identity.
- Ran `python3 -B -m unittest discover -s tests/distribution -v`: 27 tests,
  zero failures. These are transport/safety unit fixtures with stubbed build/KB
  portions, not actual release archive admission.
- Ran the identified normal CLI `--version`, `rules list --help`, and the
  unsupported documented `rules list --kb-dir ...` control. Exits were 0/0/1,
  respectively; the binary hash still matches its recorded normal build.
- Invoked the actual `package-release.validate_documentation_links` against the
  exact packaged public-guide asset names: PASS. This checks bundled local
  links, not command validity, external links, release archives or licensing
  clearance.

Detailed receipts are [commands](evidence/20261208-release-readiness-01/commands.json),
[integrity](evidence/20261208-release-readiness-01/evidence-integrity.json),
[browser applicability](evidence/20261208-release-readiness-01/browser-reuse.json)
and [preparation observations](evidence/20261208-release-readiness-01/release-preparation.json).

## Closure needed to change this verdict

1. Correct the version/release-document/unsupported-command items above.
2. Freeze the intended candidate source and rebuild/validate the actual static
   and network release distributions with exact binary/KB/rule/source bindings.
3. Run the checks invalidated by those changes, obtain applicable required CI
   and independent assessment, and reassess this release decision against the
   final candidate. Do not treat a version-only change as permission to inherit
   untested archive provenance.

Retain the measured resource growth in release claims: the frozen dev-profile
200-occurrence JSON-only median was 1.1723→1.8617 seconds, with all-format output
1,769,224→5,054,835 bytes and a single approximately10-second serialization
observation. These are explained measurements without a post-hoc percentage
gate; they are not release-profile latency guarantees or a new performance
study. Held OSS/performance work is not reopened, and general deployment/OSS
quality is not inferred.

This assessment makes no product/KB/schema/version changes, changes no task
status, and does not commit, push, merge, tag, sign or publish. New retained
assessment outputs stay below1MiB; prior evidence/caches are preserved and the
5GiB reserve remains available. Publication remains outside this request.
