# v0.6 secret-key retirement: independent technical review

## Reviewer and scope

- Reviewer: separate review agent `/root/retirement_review`.
- Assigned model: `codex:gpt-6.1-sol@high`.
- Scope: implementation correctness, security/data minimization boundary,
  compatibility, documentation consistency and test adequacy for the acceptance
  criteria in `V06-SECRET-KEY-RETIREMENT-20261204.md`.
- Independence: the reviewer made no product, test or documentation fixes. This
  review document is the reviewer's only authored artifact. No builds or tests
  were started by the reviewer while the implementation agent ran validation.
- Excluded: preexisting `AGENTS.md` changes, `.codex/`, `RTK.md`, unrelated quality
  records, and another chat's `docs/user/PROBING*` and `KNOWLEDGE*` work.

## Reviewed source

Worktree: `/Users/waka/development/pqc/pqc-scan-v06-kb`.
Branch: `codex/v0.6-kb-roadmap`.
HEAD: `80a3a8272d89e8fd1cb7cff45d19170a00d15f36`, with uncommitted changes.
Snapshot time: `2026-12-04T02:52:17Z`.

The SHA-256 of `git diff --binary -- crates rules/default knowledge Cargo.toml
Cargo.lock` was
`1447b72f70b5cb88742487c31f1f6290f3af1599fc3086f80eccaf790eea5f64`.
The separately reviewed untracked acceptance test
`crates/pqc_scan_cli/tests/private_key_retirement.rs` had SHA-256
`e8711f5af14745cc64a003e55f70529f5f9716e324c078b8310b21fd23429a99`.
The retirement-related paired user documentation, security policies and
architecture/rule references were also reviewed. Concurrent unrelated edits
inside shared documentation files were not approved by this review.

## Findings and resolution

No unresolved implementation correctness or security finding was identified in
the reviewed snapshot.

The following preliminary findings were communicated to the author and their
fixes were independently re-read:

1. **Resolved P2 — conventional OpenSSH security-key paths were not excluded.**
   The original `file_selection::is_secret_key_path` name list omitted
   `id_ecdsa_sk` and `id_ed25519_sk`, allowing those recognized secret-bearing
   OpenSSH files to enter content reads. Both names are now included, together
   with positive predicate tests and paired documentation. The author also
   added `.pkcs1` to the excluded format list and tests.
2. **Resolved P2 — architecture advertised the retired detector and active rule
   kind.** `docs/architecture.md` originally retained `key_detector` in the
   workspace list and `key` in the active kinds. The detector entry is removed,
   the scan flow now names pre-read exclusion, and `key` is explicitly described
   as a readable legacy value without a v0.6 detector.
3. **Resolved P3 — Japanese coverage navigation still advertised private-key
   markers.** The section title and table of contents in
   `docs/user/COVERAGE.ja.md` now agree with the public-certificate/public-key
   scope and English version.

## Assessment

- The walker applies the shared path-only predicate before binary preflight,
  size-dependent content reads and detector invocation. The bounded reader
  independently rejects the same paths before opening; repository-context and
  snippet reads use that reader. Single-file roots and expanded selection do
  not bypass the boundary.
- Default detector construction no longer contains a key detector. Private-key
  header rules, PKCS#12 parsing/extraction, the PKCS#12 rule, active KB bindings,
  presentation messages and private-key incident advice are removed. Removing
  the unused direct `aho-corasick` dependencies is consistent with detector
  removal; transitive dependency use is unaffected.
- Public certificate parsing remains bounded and decodes only `CERTIFICATE`
  PEM bodies. Public certificate/public-key, source API and key-reference
  detection paths remain. No scanned-file execution or key-reference fetching
  was introduced. Existing no-follow and resource limits remain in the reader.
- Generic PEM/DER, mixed and embedded secrets remain an explicitly documented
  limit. Existing privacy masking and legacy report sanitization remain; the
  legacy serialized rule kind, saved observation method strings and external schemas are preserved.
  Excluded paths remain exclusions rather than successful inspections.
- Paired user documentation describes the deliberate public-data false
  exclusions caused by secret filenames/extensions and directs users to export
  public assets separately. It does not claim universal secret recognition.

## Test adequacy and validation

The new tests exercise observable boundary behavior rather than merely repeating
the predicate: a reader trap for excluded directory/single-file inputs, scope
override and ignore negation, and a nonexistent-path error discriminator for
pre-open rejection. The CLI acceptance test checks both languages, both scope
settings, every requested export, secret canaries, explicit exclusion diagnostics
and positive public certificate/public-key/API/configuration detections.
Existing modified native-output tests retain synthetic masking coverage for
RSA, EC, DSA, encrypted PKCS#8, PKCS#8 and OpenSSH markers in ambiguous PEM names.
The example-inspection count change is justified by explicit diagnostics for
the two newly excluded example paths rather than only lowering expected counts.
No additional mandatory test gap was identified by static review.

Runtime evidence is pending from the implementation agent. The reviewer has not
represented an unexecuted command as passed. The original disk-full build and
first example-count failure remain historical failed attempts, not passing
evidence. Final workspace tests, build, clippy, optional-feature checks and
applicable CLI/report acceptance evidence must match the final source before
the task can be declared complete.

## Subsequent delta review

The removal of `ObservationMethod::PrivateKeyMarker` was separately examined.
`ObservationMethod` is a Rust construction API without serialization derives;
saved inventory observations use strings and their compatibility paths in
assessment/migration readers remain unchanged. Removing its constructor,
producer mapping and marker evidence production is consistent with retirement.
The release notes in both languages explicitly describe the removed Rust APIs,
inactive custom `kind: key` rules and possible count/CI threshold changes.

The updated certificate-policy fixture retains its original PKCS#12 expectation
under `pre_v06_expectation` and now expects no detection/NotApplicable. The rule
quality companion retains four retired rows and previous source hashes under
`retired_rules_v06`. A structural comparison against HEAD confirmed that every
retired row and all 135 remaining active rows preserve their original content,
including historical reviewer identities and thresholds. Related changed tests
and the single direct-dependency removal in Cargo.lock were also inspected.

The low-severity metadata wording correction is resolved: the top-level rule
quality `scope` now describes 135 rules; its original text remains intact under
`retired_rules_v06.previous_scope`. The reviewer independently confirmed the
archived text and retired rows equal the HEAD versions, and every current
`source_files` hash matches the corresponding file.

At `2026-12-04T02:56:00Z`, the reviewed executable/rule/KB diff SHA-256 became
`a9b3a9c82436e641393d54240e16e37cdd7fb0a9e78eff0fa409bbfb35ea471e`;
the untracked CLI acceptance test SHA-256 became
`9f51af0860c65417751c7bab373681c6b4d677b1c234c7595d0cc59e49501a3c`.
These supersede the initial snapshot for the additionally reviewed deltas.

The final small deltas were reviewed without new findings: the native semantic
golden preserves its historical file and adds only the exact new scope label;
the acceptance CLI invocation now supplies the absolute workspace rule directory;
CLI help states the scope override cannot include secret-key files/stores;
Japanese report scope localization covers the new label; and certificate-detail
localization recognizes the new explanation while retaining the legacy prefix.
The acceptance test's HTML string assertion confirms emitted localized content;
it does not replace any required browser-rendered observation. Refreshed KB rule
digest/record-count expectations remain subject to final runtime validation.

The final exclusion expansion was reviewed: `.bks`, `.uber`, `.pvk`, `.snk`,
conventional `secring.gpg`/`secring.pgp`, and private-name `.asc` files use the same
pre-read boundary. Positive controls cover these formats; negative controls retain
`public.asc` and `pubring.gpg`. Paired scan documentation matches the predicate.
The CLI acceptance set also contains representative added formats. No broader
OpenPGP capability is claimed by this predicate-level negative control.

The `inspection_repairs` test now requires a keystore exclusion diagnostic with
both ordinary and expanded selection, retaining media opt-out checks. The
`semantic_repairs` DER test preserves public DER NotApplicable controls and
requires unknown/encrypted-like DER to remain Partial without canary exposure.
This reflects removal of private-specific structural classification rather than
claiming those ambiguous bytes were safely inspected. No new finding arose from
these deltas. Final runtime validation has started in
`evidence/v06-secret-key-retirement-20261204/default-final-01.log` and remains
pending until its source-bound result record is available.

The final delta snapshot at `2026-12-04T02:59:16Z` has executable/rule/KB diff
SHA-256 `1c2beffba52eb5a716517bda2ec9b112238a031c0d081e218bc8c379cb25b2f7`
and untracked CLI acceptance test SHA-256
`a3d87d3156213489a116b3df5d8e496e67828a0f85c2cdf75c19584873388101`.
These supersede the earlier snapshots for the reviewed final deltas.

## Independently inspected execution and rendered evidence

The reviewer read `cli-default-final-02.json`, its log and
`cli-acceptance-default-v02.json`; the command exited 0 with unchanged source.
The record's log hash matches the stored log, all recorded source hashes still
match the files, and the recorded CLI binary hash matches the current binary.
The reviewer also directly inspected the generated artifacts and independently
confirmed:

- 13 output files per language; no canary, retired rule ID, retired incident action
  or private-marker method string in either language's output set;
- five selected/analyzed files and eight explicitly excluded secret paths;
- the public certificate/public-key/API/configuration positive controls;
- zero selected and one excluded file for the expanded single `.key` root;
- byte parity between all 13 exported YAML files and the bundled rules.

KB info/validation evidence records verified publication admission, 3,256 verified
records and matching expected/compiled rule digest. `format-final-01.json` records
`cargo fmt --all -- --check` exit 0 with unchanged source, a matching stored log
hash and current source hashes. `docs-check.json` agrees with the manually reviewed
paired policy and link changes.

The reviewer viewed all five stored 1280x720 browser captures, rather than relying
only on DOM/text assertions. The English/Japanese scope policy and exclusion counts
are readable without clipping/overlap; the Japanese exclusion disclosure exposes
names and counts without payload. Visible keyboard focus and the open disclosures
agree with the browser record. The offline-filter capture shows `public.der`
narrowing seven findings to two; `browser-offline-server.json` records suspension
and an HTTP timeout, and `browser-acceptance.json` records clearing back to seven
and successful server resumption. This is independent inspection of retained
rendered evidence; the reviewer did not repeat the author's browser session.

The first CLI helper attempt remains recorded as failed and is not used as passing
evidence. The v02 helper corrected its export-directory/default-rule assumptions;
the product source remained unchanged. Workspace test/clippy/build and applicable
optional-feature results are still pending.

## Final validation review

The reviewer independently checked the following source-bound JSON records,
stored log digests and current source digests. Each command exited 0, recorded
`source_unchanged: true`, and retained hashes match both its log and every current
recorded source file, including the untracked CLI acceptance test:

| Record | Command/result |
|---|---|
| `format-final-01` | `cargo fmt --all -- --check` |
| `default-final-01` | `cargo test --workspace -j 2 --no-fail-fast`: 128 summaries, 1,212 passed, 0 failed, 3 preexisting ignored quality047 worker entry points |
| `clippy-final-01` | `cargo clippy --workspace --all-targets -j 2 -- -D warnings` |
| `build-final-01` | `cargo build --workspace -j 2` |
| `optional-final-01` | CLI all-features tests for retirement, privacy, native JSON, output contracts and probe commands in an isolated target directory: 18 passed, 0 failed |
| `optional-build-final-01` | `cargo build --workspace --all-features` in the isolated optional target directory |
| `cli-default-final-02` | Default real-CLI KB/export/bilingual-report/single-file acceptance |
| `cli-optional-final-01` | Optional real-CLI acceptance, subject to artifact confirmation below |

The final executable/rule/KB diff still equals the frozen
`1c2beffba52eb5a716517bda2ec9b112238a031c0d081e218bc8c379cb25b2f7`.
The reviewer directly rechecked the optional variant's 26 report files, positive
controls and byte parity of all 13 exported rule files; they agree with its
acceptance assertions.

**Artifact confirmation requested before final approval.** Both final workspace
builds relinked their CLI artifacts after the previously captured CLI binary
hashes. In particular, the optional CLI acceptance interval overlapped its
workspace build. The recorded default/optional acceptance hashes therefore do
not match the current final binaries. Previous successful source-bound behavior
is retained, but final artifact acceptance must be rerun for both binaries using
new evidence names after all builds have exited. No additional product defect
was identified.

**Artifact confirmation resolved.** After both builds exited, the fresh
`cli-default-final-03` and `cli-optional-final-02` records each exited 0 with
unchanged source, matching log digest and no mismatch against current recorded
source files. Their detailed acceptance records now match the actual final
executables:

- Default: `179e9b6455caf28928602a46ef2899eb5d8ba6f83307524b46b9d77e44592c70`.
- Optional: `6a482c3410b55e0394c7d9095f661519b8615d114264f474142b086f21adec24`.

The reviewer directly checked all 52 fresh output files across both final
variants/languages: 13 per set, no secret canaries or retired IDs/actions, five
selected/analyzed files and eight excluded files. Both acceptance records retain
KB validation, YAML parity, public-positive and single-file exclusion success.
Earlier acceptance/build overlap evidence is preserved and superseded for final
artifact approval.

The reviewer viewed `browser-final-ja-scope.jpg` and checked
`browser-final-artifact.json`. The final HTML digest matches the actual fresh
Japanese report, its recorded binary digest matches the final default executable,
and the 1241x1498 capture visibly shows the mandatory policy, seven findings, five
selected/analyzed files and eight exclusions with readable layout. The fresh HTML
SHA-256 is `b426ab15ec0423165ae3110108c31e9e8ba502bd2d791738582b26e9133ae270`;
the screenshot SHA-256 is
`604f12d8becfc4446c2e0871ebefbe9f52a658f3e35031190f1dd2d9f1caf19a`.
The earlier 1280x720 English/Japanese/keyboard/offline evidence remains applicable
to unchanged product source and is supplemented by this final-artifact capture.

## Verdict

**Final independent technical review: PASS** for implementation correctness,
security/data minimization, compatibility, documentation consistency and test
adequacy of the v0.6 secret-key scanning retirement. **Final-source validation
and artifact acceptance: PASS.** The earlier pending decisions above are
superseded by the final validation and corrected artifact evidence. No unresolved
actionable finding or mandatory test gap remains within this review's scope.
This verdict is by the separate reviewer using assigned model
`codex:gpt-6.1-sol@high`; it is not author self-approval. Later executable changes
require review of the affected delta. This approval does not establish completion
of unrelated v0.6 release work or universal absence of secrets.
