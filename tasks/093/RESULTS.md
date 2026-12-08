# Task093 results

Status: complete for task093 (RG06/RG07/RG08), 2026-12-06.

## Authority and scope

Task `"093"` depends on `"091"` and owns RG06/RG07/RG08 from the English
[requirements](../../docs/user/roadmap/v6.1/REQUIREMENTS.md) and
[adopted design](../../docs/user/roadmap/v6.1/REMEDIATION-DESIGN.md).
Only task093 is selected. No commit, push, merge, release or publication is performed.
Task091/092 completion does not admit working C01–C12 examples.

## Implementation

- Opaque `SourceOccurrence` facts travel through `DetectorOutcome` and the existing
  pipeline, separately from Finding, public struct construction, observation
  identities/assurance and serialized inventory. The join uses inspected file,
  rule, position, matched-value hash and byte span. Inconsistent joins stay conflict.
- Existing bounded source handlers and admitted `source.remediation.<source-key>`
  KB descriptors provide canonical algorithm/family, operation, language,
  library/package/API/type and configuration role/directive facts. There is no
  parallel Rust library/API catalog. Nominal Java/Go matches, unknown members and
  ambiguous bindings remain unknown; static references do not prove execution.
- Syntax-proven display text, name literals, dependency-only references and
  comments/unknown evidence cannot mint a known API/purpose through metadata.
  Configuration grammar is parsed once per file; includes, templates and
  unsupported/ambiguous scope cannot become effective settings.
- `ProjectManifest` reuses existing parsed dependency assertions and inspected
  bytes. `ProjectIndex` selects the nearest applicable project before looking up
  a declaration. Same-scope omitted/unreadable/invalid/limited declarations and
  symlink boundaries block outer fallback. Sibling declarations are not borrowed.
- Exact ecosystem-specific numeric declarations, constraints/unresolved values,
  missing values and conflicts remain distinct. Node engines, Rust rust-version,
  build targets and library/backend versions are separate from installed software.
  Admitted package aliases preserve Rust, Ruby and NuGet identities without
  heuristic name normalization. Conditional/inherited declarations stay unresolved.
- New recommendation premises are `occurrence.*` and scoped `project.*`.
  `RuntimeProfile` and its legacy premises remain compatible; they are not a new
  source of occurrence-specific applicability. Task094 selection/supplements are
  not implemented here.
- The KB adds 172 occurrence descriptors and two pinned OpenSSH primary Sources:
  3,430 verified records in 111 declared package files. The reserved dot namespace
  and `remediation-guidance.v1` guard fail closed in older binaries. The record
  shape and schema version 1 remain unchanged. `kb diff` traces descriptor bindings.

## Source and preservation

The starting HEAD is `6c9cc2169e5e3c09ae84f425fcf43a7889a1d7f0`.
[Baseline](evidence/20261206-occurrence-01/baseline.json) records existing dirty work.
[Final captured input](evidence/20261206-occurrence-01/capture-v4.json) binds the
source used by mandatory checks; its immutable copy contains 2,273 files.
[Environment](evidence/20261206-occurrence-01/environment-v4.json) records the fixed
Rust 1.93.1 toolchain, host, configuration, KB/rule identities and capture reference.
[Preservation checks](evidence/20261206-occurrence-01/task092-preservation.json)
confirm unchanged prerequisite files and identify authorized shared-file extensions.
Historical task091/092 evidence and other-task definitions are retained.

V2's first full run found the expected KB-count assertion needed 3256→3430.
V3's full run found a synthetic fixture duplicated the now-inherited engine guard.
Both failed runs and inputs are retained; neither is a passing check. V3 changes
only `knowledge.rs`; V4 changes only the synthetic fixture helper. Product code
is unchanged across those captures. The helper still builds an independent
synthetic catalog and duplicate capability declarations still reject.

## Verification

The [validation summary](evidence/20261206-occurrence-01/validation-summary.json)
indexes 15 final-source receipts with hashed logs, command arguments, feature and
Cargo environment, captured input, binary observations and actual exits.
All Cargo commands below exited 0; ignored tests are not passes.

| Final-source command/configuration | Result |
| --- | --- |
| `cargo test --workspace --locked` | 1,242 passed; 0 failed; 3 existing supervisor workers ignored |
| `cargo test --workspace --all-features --locked` | 1,308 passed; 0 failed; 5 ignored (four supervisor workers and the held installed-OpenSSH test) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed |
| Same Clippy command with `--all-features` | Passed |
| `cargo build --workspace --locked`, default and `--all-features` | Both passed |
| `cargo fmt --all -- --check` | Passed after formatting and diff inspection |
| Isolated `probe-tls` startup/probe/KB/occurrence targets, remediation target | 6 + 1 passed |
| Isolated `probe-ssh` targets | 5 + 1 passed |
| Isolated `probe-ssh-kex` targets | 5 + 1 passed |
| Combined `probe-tls,probe-ssh,probe-ssh-kex` targets | 8 + 1 passed |

The isolated target selections are `probe_commands`, `knowledge` and
`ast_occurrences`, plus the `remediation` filter in `knowledge_data_updates`.
Default/all workspace runs cover the complete shared suite, including all 48 KB
update cases. [Matrix selection](evidence/20261206-occurrence-01/matrix-selection.json)
and its [executed-driver applicability](evidence/20261206-occurrence-01/matrix-driver-applicability.json)
record the independent coverage assessment. Configurations use separate cache
directories with sequential writers. The
[Cargo profile record](evidence/20261206-occurrence-01/cargo-profile-and-storage.json)
distinguishes default/all profiles from the explicit no-debug/no-incremental
isolated matrix; the recorded environments are not assumed interchangeable.

During the all-feature run, another chat committed four prose lines in
`docs/agent/CI.md`, advancing HEAD to
`1b97b179c39f4e4409e7799c5dc321e0da249717`.
The old outer guard exited **125**, despite Cargo exiting 0. That failed guard
is retained and is not labeled a passing run. The
[independently assessed applicability addendum](evidence/20261206-occurrence-01/head-move-applicability-assessed.json)
compares all 2,273 captured files and the 524-file product snapshot
`e538653d76a7536f1daf07c4c416f0f73699aa771f8ec748eaeecc07036e598e`:
all are unchanged. No test, build, tool, executable input or configuration changed.
Consequently the successful Cargo result applies to the final content. Subsequent
guards compare that exact content and record Git revision separately; no required
test or assertion was bypassed.

The focused matrix includes imported calls versus comments/literals/shadowing,
separate same-line operations, PHP/C#/JOSE/Rust/Ruby references, C++ `::` identity,
SSH client/server and nginx roles, actual Cargo/Gemfile/NuGet declarations,
constraints/invalid versions, malformed runtime declarations, monorepo/nested and
same-scope conflicts, excluded/linked/limited scope, forged metadata, synthetic
secret/injection controls, Unicode positions and 4,096 repeated occurrences.

The [original checkout task-ID invocation](evidence/20261206-occurrence-01/original-task-id.json)
fails because historical evidence-only task089/task090 directories have no direct
`task.yaml`. No historical directory or task-ID assertion was removed or weakened.
Full workspace validation uses the unchanged documented source-capture boundary,
retaining direct task definitions, their guide and frozen integration inputs.
A captured-source pass must not be described as an original-checkout pass.

The [older binary rejection](evidence/20261206-occurrence-01/old-binary-rejects-new-kb.json)
binds the task092 binary `db5165e…` to its retained build receipt and proves explicit
`knowledge_unsupported_capability` rejection of the new descriptor namespace.
No silent ignore or bundled fallback is accepted.

The [CLI compatibility proof](evidence/20261206-occurrence-01/final-cli-compatibility.json)
records five actual invocations with before/after executable hashes: KB info,
new/old KB publishable validation, KB diff and a compatibility scan. Nine legacy
findings, actions, ordering, summary, CBOM and dependency output are equal.
The complete native graph is equal after removing only run ID/time, mapping
observation IDs to stable occurrence keys and sorting observations/links;
asset identities, assurance and reference relationships remain covered.

The [real CLI smoke run](evidence/20261206-occurrence-01/smoke-reference.json)
records 33 passing assertions over 12 commands and 62 hashed artifacts in the
canonical run directory. It exercises EN/JA HTML/Markdown, JSON, SARIF, CBOM,
native and CycloneDX outputs plus negative/input-limit/help/version/rule cases.
The compatibility and smoke flows use distinct build roots and each binds its
own actual binary; they are not represented as the same executable.
[Documentation checks](evidence/20261206-occurrence-01/documentation-check.json)
passed for the five affected guides, including 34 local links and EN/JA agreement.

## Acceptance mapping

| Requirement | Implemented behavior and evidence |
| --- | --- |
| RG06 | Opaque inspected occurrences join only trusted selected KB bindings. Canonical algorithm/operation/library/API/configuration facts preserve unknown/conflict and existing identity/assurance. Context, occurrence, KB validation and forged-metadata tests pass in the full suites; CLI compatibility checks preserve legacy output. |
| RG07 | Bounded language/configuration evidence distinguishes calls, names, literals/display, dependency references, symbols and unknown/comment evidence. Positive/negative/shadowing/ambiguous/position/resource cases pass; Rust receiver and C# member uncertainty cannot become a fictitious API. |
| RG08 | Bounded nearest-project indexing blocks sibling/outer leakage through omitted, invalid, excluded, unreadable, limited or symlink scope. Exact, constraint/unresolved, missing and conflict states remain separate. Ecosystem, monorepo, nested, runtime/build-target and negative declaration cases pass. |

## Independent assessment and boundaries

The independent reviewer has assessed implementation correctness, source/KB
semantics, test adequacy and the fixture/namespace adjustments. The final [independent review](REVIEW.md) approves implementation correctness and test adequacy against the completed mandatory receipts, with no remaining task093 blocker. All 55 distinct primary Source
hashes referenced by the 174 new records match retained task088/task091 bytes.
This is source-identity/static-operation evidence, not a working-example or
installed-capability claim.

No scanned code, package manager or arbitrary KB text is executed or fetched.
No new cryptographic operation, automatic edit, dependency graph, recipe selection,
report presentation, browser interaction or output field is introduced.
Held performance/isolated installed-OpenSSH work is not restarted and is not counted
as successful C12/interoperability evidence. Browser observations are not applicable
to this internal-context change; new report presentation remains task101's scope.

Retained evidence stays within the default 100 MiB budget. Configuration caches are
reused sequentially. Only the positively identified unexecuted preliminary task093
source copy was removed; its [cleanup receipt](evidence/20261206-occurrence-01/cleanup-preliminary-capture.json)
retains the verified identity. Failed V2/V3 inputs and final V4 inputs remain.
No pre-existing cache, historical evidence or other-task output was cleaned.
