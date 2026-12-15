# Comparing source and migration decisions

Run the inventory from the trusted repository root. Use Python 3.10+ with
`tree-sitter==0.25.2`, `tree-sitter-rust==0.24.0`,
`tree-sitter-javascript==0.25.0` and `tree-sitter-python==0.25.0` installed
in the verification environment. Ordinary CLI verification remains independent
of these optional packages. Use the same script and parsers on both revisions.
When changing the tool, remeasure the original source with the new script.

```sh
mkdir -p target/verification
Q=$(mktemp -d "$PWD/target/verification/quality-XXXXXXXX")
SCRIPT="$PWD/.agents/skills/verify-pqc-scan/scripts/quality.py"
git status -sb
git diff HEAD --binary | shasum -a 256
python3 -B "$SCRIPT" "$Q/before"
# Repeat the source binding after editing, including untracked input hashes.
python3 -B "$SCRIPT" "$Q/after" --before "$Q/before"
python3 -B -m unittest discover -s .agents/skills/verify-pqc-scan/tests -v
```

Use fresh output paths. Exit 0 means the inventory and structural checks ran
without violations. Exit 1 reports a dependency or mapping violation. Exit 2
means a measurement failure, including unreadable syntax, an existing output
or incompatible comparison. Treat any other abnormal exit as incomplete.
Keep tool versions, manifests, command exits, source identities, user edits
and applicable test evidence. A partial directory is insufficient.

## Interpreting the tables

* Search `functions.csv` by path, module and name. Join zero-based IDs to
  `edges.csv` **within one run**. Use `path.csv`, `module.csv`, `crate.csv`
  and `metrics.json` for aggregates, source hashes, dependencies, linked
  examples and changed-file deltas. Root file modules use paths. Nested Rust
  modules add their declared names. Function lines are inclusive and may
  overlap. Assets, shell launchers, CSS, HTML, manifests and JSON have size
  only. The tracked and nonignored working files under crates, scripts,
  shell, benchmark, tests and .agents/skills cover workspace Rust, JS and
  Python. Exclude fixtures, historical corpus inputs, task evidence,
  examples, external code and generated build outputs. Count the generator
  separately. Review new fixture roots and conditional or generated modules.
* Branches count the explicit syntax kinds in `BRANCHES`, including each Rust
  match arm. Depth is simultaneous nesting of those nodes. Closures in Rust
  count toward their enclosing function. Macros are opaque. A compatibility
  flag records offset-preserving parser substitutions for Rust raw identifiers
  and unsafe extern syntax in memory. File location and simple attributes
  approximate test and optional scope. Confirm actual feature builds separately.
* Fan-in and fan-out count distinct inferred neighbors. Resolve a call's final
  name when unique in the file, otherwise when absent locally and unique in
  the same crate and language. Ignore recognized Rust closure bindings
  and external module qualification. Crate fan counts use declared edges.
  The comparison labels indirect metric changes as `metrics_only`. Examine self references, mutual calls and
  nontrivial strongly connected components (`cycle`) as candidates. Aliases,
  local bindings, traits, dynamic dispatch, imports and macros can cause false
  positives and omissions. For cohesion inspect how many functions participate
  in internal edges and which decisions they share. Distinct quoted index keys
  indicate JSON coupling. Neither measure establishes semantic cohesion or
  type safety. Inspect typed transitions and the actual callers.
* Use offline Cargo metadata for direct incoming and outgoing workspace
  dependencies including optional and build edges, excluding dev edges.
  Check cycles and direct or transitive dependencies into CLI or from core
  to report. Inspect delivery code for duplicated business decisions.
  A function over 100 lines, 20 branch nodes or depth 5 invites review of
  reading cost. These are proposed warnings. Compare sums, maxima, shared
  evidence, call structure and separate reasons to change for the original
  workflow and **all** extracted functions. Separate label tables from policy.
* Cross-check both [guides](../../../docs/domain/to-be/development-guide.md)
  against rules, tables and scenarios. The script checks Rust test attributes, links and entry
  names. Follow C2 inspection through pipeline and inventory, C3 references
  and counts through uses::project, C1/C4 policy, scheduling and exposure
  through Facts and timing, C5 alternatives through option, and C6 trials,
  retention and comparison through trials, operations and history. Check
  assess_command and serve_migration call application::Review::start,
  review.assess_uses and use_report::artifacts. Check that Review binds the
  same evidence to evaluate_with_knowledge and uses::assess.
  Verify public results using the Phase 6 cases and inspect each affected DT
  branch separately. Representative test links do not establish execution or
  exhaustive coverage. Keep cfg(test) scenarios and attribution separate.
  DT21 product estimation, automatic conversion and expiry remain open.
* Change one input and assert unaffected outcomes. Where possible, seed wrong
  outcomes in an isolated copy with a passing control. Require a failed
  behavioral assertion for each detected mutation. Track future co-change by
  DR, affected product modules and independent regressions when history permits.
  For requested performance comparisons retain same-profile binary hashes,
  fixed input, rule and knowledge identities, warm-ups, alternating repeated
  wall times and peak memory with raw samples. Keep unassigned OSS evidence
  separate from declared synthetic uses. Follow [corpus controls](features/oss-quality.md).

## Architecture gates and measurements

Use this workflow on the trusted pqc-scan source tree only. Cargo tools may
inspect or build the workspace. Keep them away from corpus inputs. Set up the
parser packages above in a dedicated Python environment. The architecture
package has an isolated [manifest](architecture/Cargo.toml) and lockfile. It
adds no dependencies to the product workspace.

```sh
S="$PWD/.agents/skills/verify-pqc-scan"
mkdir -p target/verification
Q=$(mktemp -d "$PWD/target/verification/architecture-XXXXXXXX")
export CARGO_TARGET_DIR="$PWD/target/architecture-check"
cargo install --locked --version 0.26.0 cargo-modules
cargo install --locked --version 0.0.25 rust-code-analysis-cli
cargo fetch --locked --manifest-path "$S/architecture/Cargo.toml"
cargo test --locked --manifest-path "$S/architecture/Cargo.toml"
cargo clippy --locked --manifest-path "$S/architecture/Cargo.toml" --all-targets -- -D warnings
python3 -B -m unittest discover -s "$S/tests" -v
python3 -B "$S/scripts/architecture.py" "$Q/before"
# Apply the change and repeat source and environment binding.
python3 -B "$S/scripts/architecture.py" "$Q/after" --before "$Q/before"
python3 -B "$S/scripts/domain_boundaries.py" "$Q/after"
unset CARGO_TARGET_DIR
```

Reuse installed versions and an idle compatible cache. Keep the Cargo
dependencies available locally for offline analysis. For an original snapshot
that predates the application boundary, run the current absolute script with
`--historical` in that snapshot for the first measurement only. Historical
measurement skips new file-level rules and cannot establish current compliance.
Check the command exit and the final `architecture.json` mode. The checked mode
must finish successfully. A failed tool, incomplete graph, unmatched scope
count, changed input, incompatible method or damaged evidence requires a fresh
measurement after correction. Preserve the failing output.

**Enforced dependencies.** Cargo metadata includes build and optional edges
and excludes development edges. Walk the transitive graph. Reject cycles,
any incoming dependency on CLI, core reaching report or detectors, report
reaching detectors, and knowledge reaching another workspace crate. The
[ArchUnitRust rules](architecture/src/main.rs) check inward dependencies of
findings, risk, timing, decisions and history, and restrict the application
entry points from importing filesystem adapters. The syntax guard also
checks explicit standard filesystem, process and network paths in these
modules outside recognized test code. Imports via aliases, macro expansion,
generated sources and indirect calls require independent review.

**Core dependency paths.** The [domain check](scripts/domain_boundaries.py)
reads the checked receipt, hashed graph, and current core Rust files from
the repository root. It rejects core cycles and follows module uses from
domain modules, risk, policy, migration decision, evidence, knowledge,
native inventory projection, context generation, file selection, use input,
declarations, timing, decisions, history, projection and their descendants.
Use decisions and timing must also remain independent of the JSON input,
declaration, replay and projection modules. The syntax pass checks explicit
`serde_json` references there, including aliased imports. A route through a parent
module to application, pipeline, walker, safe read/output or use files is
also a violation. Review the shortest reported route for each destination.
The additional syntax check covers explicit standard filesystem, process,
network, bounded read and adapter paths in these source files, including
inline tests. It covers qualified calls such as `crate::safe_read::read`
that the module graph can omit. It also checks the file readers
re-exported by `migration::uses` and the named file constructors on `SavedEvidence` and `MigrationContext`. It cannot resolve all aliases, macros or calls inside a shared
module. Inspect those manually and review optional builds separately.

Exit 0 means the measured boundaries passed. Exit 1 reports a prohibited
path, direct access or cycle. Exit 2 means inspection failed, for example
on a truncated graph, stale core source or damaged receipt. Other nonzero
exits also require investigation. Reproduce the positive control by running
the check on the checked tree. The unit suite injects an indirect file
dependency, grouped imports and malformed inputs. When moving a decision,
update the module roots and negative controls together. Trace current
and historical input to the same calculation, check rejection of mismatched
evidence and keep DR, DT and SC links separate from branch coverage.

**Review indicators.** Keep thresholds advisory. Review cyclomatic complexity
above 10 for independent paths and cognitive complexity above 15 for reading
cost. Review LCOM4 above 1 for disconnected groups. Compare both maxima and
the number above each threshold, plus changed responsibilities, test coverage
and complete workflows. Include existing violations in the baseline. A new
adapter or a type with few methods can distort these counts.

| Evidence | Interpretation |
| --- | --- |
| `inventory/` | Existing inventory and bilingual DR/DT/SC links. The branch proxy and call estimates remain separately available. |
| `complexity.csv`, `matched.csv` | rust-code-analysis-cli measures all selected Rust, JavaScript and Python files. The raw space sums include nested closures and can overlap. Match the function inventory by file and line span. Equal spans contribute once per measured function to aggregates. Leave ambiguous individual IDs blank in the score columns. Rust product spans must resolve uniquely. For older parser compatibility the analysis copy pads the unsafe keyword before extern blocks with spaces. |
| `components.csv`, `types.csv` | ArchUnitRust file-level incoming and outgoing dependency counts, coupling factor, abstractness, instability and distance. The separate size-adjusted distance uses the library's discount. LCOM4 counts groups of connected inherent methods per measured type. Free functions, other languages and types without methods require separate assessment. Test declarations inside source files and conditional modules can affect totals. |
| `architecture.json` | Per crate, Ca and Ce count unique direct neighbors. I = Ce / (Ca + Ce). A = traits / (traits + structs + enums + unions). D = abs(A + I - 1). Undefined crate ratios remain null. Review edges to a higher I for stable-dependency violations. A high I at a composition root can be intentional. |
| `core.dot` | Default-feature cargo-modules graph of module uses, excluding ownership edges. Render locally with Graphviz. Review strongly connected components in the JSON with special attention to facade exports and wildcard imports. |
| `inventory/connascence.csv` | Repeated quoted index keys, keyed by digest with run-local function IDs. Functions measure degree, files and crates indicate locality. Check whether each shared name actually has the same meaning. |

For connascence, review shared names, types, meanings, positions and algorithms
across boundaries. Exercise execution order, timing, shared values and identity
with behavioral tests. In particular, compare caller/site ordering, policy and
time independence, same-file identity, coverage partitions, and the order of
native binding and redaction. Preserve the reference-integrity and malicious
input tests. Record unresolved cases separately. Static key counts alone
cannot establish the presence or absence of these dependencies.

Run the [frozen OSS comparison](features/oss-quality.md#driving-it-with-the-quality-harness)
for an authorized performance comparison. Keep it separate from the architecture
package and held catalog jobs.

### Equal-span JavaScript functions

Run this supplementary check in the source tree for **each** measurement
that reports ambiguous function IDs. Select a fresh CSV outside the evidence
directory. Use the original source bytes and the pinned measurement tools.

```sh
python3 -B "$S/scripts/js_spans.py" "$Q/before" "$Q/before-resolved.csv"
# After measuring the edited tree
python3 -B "$S/scripts/js_spans.py" "$Q/after" "$Q/after-resolved.csv"
```

The [resolver](scripts/js_spans.py) checks the evidence tables, analysis code,
parser versions and affected JavaScript files. It inserts newlines before
function bodies in temporary copies. The syntax tree, tokens, function order
and multiset of score pairs for each original span must agree. A unique new
span must identify every function. The matches column retains the original
multiplicity. Join these rows to the same run's functions.csv by ID. On error,
retain the grouped metrics and investigate before reporting individual scores.
The resolver does not execute inputs or change the original measurements.

### Checking a refactoring

Read product_review in both architecture.json files. The review_delta field
covers the entire inventory, including tests and tools. For each threshold,
compare both absolute counts and percentages. Join matched.csv and
inventory/functions.csv within each measurement and list all newly flagged
functions by path, name and source location. Inspect overloaded names and moved
definitions manually. Include all extracted helpers and previously flagged
functions. Record the maximum, total reading cost and branch counts for the
whole affected workflow. Subtracting the base path per function from cyclomatic
sums helps distinguish added function boundaries from new decisions. Nested
closures may still overlap. Check whether a lower maximum hides a rise in the
number of functions above a threshold.

Rerun the module graph after the last split. Check for new cycles through parent
imports and shared types. Check LCOM4 for newly introduced types. Field
destructuring and calls between methods can obscure shared state in this
measurement. Preserve the original thresholds and explain any new warnings.
For single-file inputs compare IDs, links, losses, masked previews and CBOM
labels against a directory containing the same file. Set a repository scope
when comparing occurrence keys. For previous assessments, exercise both a
valid older evaluator and changed trial scope and review references.
