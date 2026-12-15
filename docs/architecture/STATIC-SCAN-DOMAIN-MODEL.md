# Static scan domain model

Use this document as context for planning a change to `pqc-scan scan`. The model describes the behavior at `d5006fbf290ec140f73575a21c256e82e9987cc9`, from selecting files to deciding the command's exit status. It covers the static CLI and the core scan pipeline. Related contracts are the [scan guide](../user/SCANNING.md#diagnostics) and [inspection diagnostics](../architecture.md#inspection-diagnostics-task-018).

## Concepts and relationships

| Concept | Meaning and implementation |
|---|---|
| Scan scope | The requested root and effective selection policy, including ignore rules, exclusions and the file-size limit. `ScanConfig` and `ScanSelection` supply inputs. `InspectionScope` describes the scope in diagnostics. |
| Selected file | A file accepted by the walker for inspection. Selection is counted before the inspection read, including files that later fail that read. The legacy `scanned_files` count means selected files. |
| Detector outcome | A detector's status for one read file, with any detections or observations it returned. A `Complete` detector can return zero detections. An error returned by a detector enters the file-level decision separately from the `DetectorStatus` values. |
| File outcome | One terminal disposition per selected file, derived from its read and detector outcomes. The pipeline also retains the evidence and diagnostics available from that file. |
| Inspection status | A scan-wide statement about how much of the effective scope was inspected. `CoverageSummary` keeps counts and derives `InspectionStatus`. `ScanDocument` contains that summary, the diagnostics and the legacy `ScanResult`. |
| Finding | A normalized rule hit in the legacy `ScanResult`. Findings carry severity for `--fail-on`. Their count does not determine whether inspection is complete. |
| Command outcome | The process status for an operational error or a CLI gate. A processed scan can yield findings, reports and an incomplete inspection status together. |

```mermaid
flowchart TD
    S["Requested root and selection policy"] --> W["File selection"]
    W --> P["Enumerated policy exclusions"]
    W --> N["Unenumerated population notice"]
    W --> E["Recoverable enumeration errors"]
    W --> F["Selected files"]
    F --> R["Inspection reads"]
    R -->|"Read succeeds"| D["Detector outcomes"]
    R -->|"Read fails"| O["One terminal outcome per selected file"]
    D --> O
    D --> H["Retained findings"]
    P --> C["Coverage summary and diagnostics"]
    N --> C
    E --> C
    O --> C
    C --> T["Inspection status"]
    C --> B["Requested reports"]
    H --> B
    T --> G["CLI gates"]
    H --> G
    B -->|"Output succeeds"| G
    G --> X["Exit 0, 2 or 3"]
    A["Fatal operational error, including report-write errors"] --> Y["Exit 1"]
```

The selection and inspection implementation is in [walker.rs](../../crates/pqc_scan_core/src/walker.rs) and [pipeline.rs](../../crates/pqc_scan_core/src/pipeline.rs). Status and scope types are in [diagnostic.rs](../../crates/pqc_scan_core/src/diagnostic.rs). The CLI applies the exit gates in [main.rs](../../crates/pqc_scan_cli/src/main.rs).

## Selection decisions

The walker applies this table to directory traversal and file candidates. The table groups outcomes by meaning. A path matching several filters can still contribute only one enumerated exclusion. Default path filters are interpreted relative to the selected root. See the [scan guide](../user/SCANNING.md#custom-exclusions) for exact path patterns and option behavior.

| Rule | Condition | Effect on the scan |
|---|---|---|
| S1 | The root cannot be accessed, the traversal iterator returns an error, or the root `.pqcignore` cannot be accessed, read or parsed when present. | Return an operational error. Apply E1. |
| S2 | The ignore filters hide entries before the walker can enumerate them. | Report the possibility of an unenumerated population. Its size is unknown. The notice alone has no effect on inspection status. |
| S3 | A returned directory entry carries a recoverable ignore-policy error, or a candidate fails the regular-file or metadata check. | Increment `enumeration_failed_entries`, emit a diagnostic and continue with usable entries. For a non-regular candidate, the walker reads no file content through that path. |
| S4 | An enumerated path matches a policy exclusion, exceeds the size limit, or is excluded by the default binary filter. | Increment `excluded_enumerated_files` and record the reason. Policy exclusions are outside the effective inspection scope. |
| S5 | A file passes the selection checks. | Increment `selected_files` and attempt the inspection read. A failed content preflight does not establish that a file is binary. The file remains eligible for the inspection read. |

`--include-non-scannable` bypasses the default binary filter. Known secret-key and keystore paths are excluded before content reads even with that option or a `.pqcignore` negation. Public crypto candidates bypass the binary content preflight. `--exclude-tests` uses path conventions during selection. For a mixed Rust file already selected, proven test-only regions can affect retained detections without changing the selected-file count. See [binary selection](../user/SCANNING.md#including-normally-excluded-binary-formats), [test selection](../user/SCANNING.md#exclude-test-code) and [secret-file exclusions](../user/SCANNING.md#secret-files).

## Inspection decisions

### File disposition

Evaluate the rows in order and take the first match. In F2, usable detector output means at least one `Complete` outcome or at least one collected detection at the point where the file disposition is computed. `DetectorOutcome::new` converts a `NotApplicable` outcome containing detections to `Partial`, retaining the detections.

| Rule | Condition for a selected file | Terminal counter |
|---|---|---|
| F1 | The inspection read fails. | `read_failed_files` |
| F2 | A detector reports `Partial` or `Truncated`, or a detector fails or reports `Unsupported` and usable output is present. | `partial_files` |
| F3 | A detector fails. | `analysis_failed_files` |
| F4 | A detector reports `Unsupported`. | `unsupported_files` |
| F5 | The detector list is empty or a detector reports `NotReported`. | `unknown_files` |
| F6 | A detector reports `Complete`. | `analyzed_files` |
| F7 | The remaining outcomes are `NotApplicable`. | `not_applicable_files` |

The counters partition the selected population as follows.

```text
selected_files = read_ok_files + read_failed_files
read_ok_files = analyzed_files + partial_files + analysis_failed_files
              + unsupported_files + not_applicable_files + unknown_files
```

An enumeration failure counts as an **entry** outside those equations. A policy-excluded file has its own count. Legacy `skipped_files` can include selection failures as well as policy exclusions, so use the detailed counters to explain each case. See [file outcome aggregation](../../crates/pqc_scan_core/src/pipeline.rs#L205) and [walker accounting](../../crates/pqc_scan_core/src/walker.rs#L127).

### Scan-wide status

Evaluate the rows in order and take the first match. `failures` is the sum of `read_failed_files`, `analysis_failed_files` and `enumeration_failed_entries`. `incomplete` is the sum of `partial_files` and `unsupported_files`.

| Rule | Condition | `coverage.status` |
|---|---|---|
| C1 | `failures > 0` and `read_ok_files == analysis_failed_files`. This includes an enumeration failure with zero selected files. | `failed` |
| C2 | `failures > 0` or `incomplete > 0`. This includes an unsupported-only scan, even with zero findings. | `partial` |
| C3 | `unknown_files > 0`. | `unknown` |
| C4 | All remaining cases, including a valid empty scope or a scope with only `NotApplicable` outcomes. | `complete_within_scope` |

`complete_within_scope` describes coverage of the applicable checks within the effective selection. It carries no claim about cryptography outside that scope or at runtime. See [`CoverageSummary::finish`](../../crates/pqc_scan_core/src/diagnostic.rs#L399).

## CLI exit decisions

Evaluate the rows in order and take the first match. For an incomplete scan that reaches the gates, the CLI warns on stderr even without `--require-complete`. The `--diagnostics` option requests `diagnostics.json` independently of these gates. The table covers a parsed `scan` invocation. Argument-parser failures follow Clap's contract.

| Rule | Condition | Exit code | Report behavior |
|---|---|---:|---|
| E1 | An operational error reaches the process entry point, such as an inaccessible root, a fatal traversal error or a report-write error. | `1` | A write failure may occur after an earlier artifact was written. |
| E2 | `--require-complete` is set and coverage status differs from `complete_within_scope`. | `3` | Requested reports were written before this gate. This takes precedence over E3. |
| E3 | `--fail-on high` or `--fail-on critical` is set and a retained finding meets or exceeds the selected severity. | `2` | Requested reports were written before this gate. |
| E4 | No preceding row applies. | `0` | Requested reports were written. This includes warned-about incomplete inspections when neither gate triggers. |

See the [process error mapping](../../crates/pqc_scan_cli/src/main.rs#L228), [report and gate order](../../crates/pqc_scan_cli/src/main.rs#L469) and [user-facing exit contract](../user/SCANNING.md#diagnostics).

## Acceptance examples mapped to existing tests

The expected outcomes below describe assertions in existing test source. Where a CLI unit test checks an internal status or error, the table identifies that separately from the process exit mapping.

| Case | Input and action | Expected result | Existing test |
|---|---|---|---|
| A1 · S4–S5 | Scan a fixture with `main.py` and a file under `integration/`. Add a root `.pqcignore` that excludes `integration/` and scan again. | Selected files change from 2 to 1. The excluded count is 2, including `.pqcignore`. The retained `main.py` finding IDs are identical. | [`custom_exclusions_are_recorded_and_change_only_selected_paths`](../../crates/pqc_scan_cli/tests/test_selection.rs#L36) |
| A2 · S4 | Scan a fixture with known secret-file paths and `public.txt`. Repeat with binary inclusion enabled and `.pqcignore` negations present in both runs. | The inspection reader receives only `public.txt`. Scanning a known secret file as the root selects zero files and never calls the inspection reader. | [`secret_files_never_reach_reader_or_detectors_even_with_scope_override`](../../crates/pqc_scan_core/src/pipeline.rs#L1439) |
| A3 · F5–F6, C3–C4 | Inspect one file without a hit, first with a `Complete` detector and then with a legacy detector that returns an empty list. | Both runs have zero findings. The first is `complete_within_scope` with one analyzed file. The second is `unknown` with one unknown file and a `DetectorNotReported` diagnostic. | [`detailed_scan_distinguishes_empty_success_from_legacy_unknown`](../../crates/pqc_scan_core/src/pipeline.rs#L1782) |
| A4 · F1, C2 | Select three files. The inspection read fails for one, and one of the two analyzed files produces a hit. | `selected_files = 3`, `read_failed_files = 1`, `analyzed_files = 2`, one retained finding and `partial`. Diagnostics identify the failed file and omit raw error text. | [`read_failure_retains_other_files_and_legacy_selected_count`](../../crates/pqc_scan_core/src/pipeline.rs#L1811) |
| A5 · F2–F7, C2–C4 | Run a single-file fixture once for each detector status. Include a `NotApplicable` response with a detection. | `Unsupported`, `Partial` and `Truncated` yield `partial`. `NotReported` yields `unknown`. `Complete` and an empty `NotApplicable` yield `complete_within_scope`. `NotApplicable` with a detection retains one finding and yields `partial`. | [`detailed_statuses_partition_files_without_claiming_false_completeness`](../../crates/pqc_scan_core/src/pipeline.rs#L1948) |
| A6 · F3, C1 | The only selected file is readable, and its detector returns an error. | Zero findings, one analysis failure and status `failed`. | [`all_detector_errors_are_failed_not_empty_success`](../../crates/pqc_scan_core/src/pipeline.rs#L1877) |
| A7 · S3, C1, E2 | An invalid Git ignore pattern accompanies an otherwise empty selection. Run with `--diagnostics --require-complete`. | `selected_files = 0`, `enumeration_failed_entries = 1`, `failed` and exit `3`. The pattern text is absent from stderr and diagnostics. | [`require_complete_rejects_broken_ignore_policy_even_with_no_selected_files`](../../crates/pqc_scan_cli/src/main.rs#L852) |
| A8 · E2 before E3 | Scan a fixture with an `RS256` hit and an incomplete dynamic dependency check. Use `--require-complete --diagnostics --fail-on high`. | Exit `3` and a `require-complete` message. `report.json` and `diagnostics.json` exist. | [`require_complete_returns_three_before_finding_threshold_and_keeps_reports`](../../crates/pqc_scan_cli/src/main.rs#L790) |
| A9 · E3 | Scan a fixture that emits a critical finding with `--fail-on critical`. | The command returns `FailThreshold` (mapped to `2`). `report.json` exists and stderr reports the threshold. | [`scan_command_returns_fail_on_threshold_exit_code`](../../crates/pqc_scan_cli/src/main.rs#L1109) |
| A10 · C4, E1, E4 | Run with `--require-complete --fail-on high` against an empty directory. Repeat with a missing root or a blocked output location. | Empty scope exits `0` and still displays the unenumerated-population notice. The missing root and blocked output return operational errors (mapped to `1` by `main`). | [`require_complete_accepts_empty_scope_and_operational_errors_stay_errors`](../../crates/pqc_scan_cli/src/main.rs#L817) |
| A11 · F2, E4 | Scan a JavaScript file with an `RS256` reference and a syntax error without either exit gate. Fix the syntax error and repeat. | Both invocations exit successfully. The first run counts one partial file. The second counts zero partial files. The `JWT_RS256` finding keeps its ID and line. | [`malformed_source_retains_findings_without_claiming_completed_analysis`](../../crates/pqc_scan_cli/tests/semantic_repairs.rs#L160) |

## Instructions for the plan

1. State the requested behavior change in terms of the affected concepts and table rows. Use the current rows as the baseline and show the proposed value of each changed row.
2. For each proposed change, specify the input, selected-file count, retained findings, diagnostics, inspection status, requested outputs and CLI status where observable. Include a contrasting example that exercises the adjacent branch, such as valid empty scope versus empty selection after an enumeration error.
3. Cite the existing acceptance examples and entry points that establish each affected contract. Identify a missing assertion when the existing tests cover only part of the intended result. Route selection changes through the walker, file and coverage decisions through core, and exit decisions through the CLI. Use the repository's [`AGENTS.md`](../../AGENTS.md) for compatibility and verification requirements.
