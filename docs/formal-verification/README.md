# Formal verification PoC

## Purpose and acceptance

Provide reproducible evidence for conservative security decisions without changing
the CLI, public API, report schemas, catalog or policy semantics. Preserve ordinary
tests, use pinned tools, rerun proofs in CI, and distinguish verified scope from
unproved or unexecuted properties.

## Architecture and selection

Use Kani **0.68.0** on the actual `pqc_scan_core` crate, with no stubs or copied
production functions. Creusot **0.15.0** verifies the actual policy aggregation
loop for arbitrary representable slice lengths, including termination. Its
[contracts, toolchain, trust boundary and results](CREUSOT.md) complement Kani's
bounded direct checks. Normal builds do not depend on either verifier.

At the maintainer's request, Lean was retired on **2026-11-25**. The Lean model,
toolchain pin, runner lane, CI installation of Elan, and Rust/model comparison were removed.
The old evidence in [RESULTS.md](RESULTS.md) remains historical; it is not a claim
that the current revision is checked by Lean. The removed sources are available
at [the pre-retirement revision](https://github.com/wakaken/pqc-scan/tree/70be6054f6d52cc2172835de5f98ee245308c3db/docs/formal-verification).
Useful small-domain Rust regression assertions remain, without exporting vectors.
The separate model proof and unbounded natural-number coverage proof are no
longer executed. Creusot retains the unbounded direct aggregation proof.

Verus remains a future alternative; no additional prover is needed for this PoC.
These proofs do not establish detector accuracy, active cryptographic use,
cryptographic primitive security or deployment readiness. Fuzzing, regression
tests and accuracy studies remain separate evidence.

Existing assets reused: `policy::summarize` (with a small internal
`aggregate_decision` extraction), `CoverageSummary::finish`,
`assessment::assess_algorithm`, the task-026 local assessment contract and existing
pipeline counter tests. Task 044's historical Kani non-execution in its Linux
environment is preserved; it does not establish current macOS feasibility.

## Specifications and trust boundary

### Policy

Inputs are a list of `Pass`, `Fail`, `Indeterminate`, `NotApplicable`, two
completeness booleans, and applicability. Explicit exclusion yields
`NotApplicable`; unknown applicability yields `Indeterminate`. Otherwise:

* A `Fail` anywhere requires aggregate `Fail`, even with incomplete inspection.
* `Pass` is permitted **iff** inspection is complete, inventory is exhaustive,
  at least one relevant result is `Pass`, and neither `Fail` nor `Indeterminate`
  occurs. `NotApplicable` entries alone provide no positive evidence.
* All remaining inputs require `Indeterminate`.

Kani directly checks the allocation-free `aggregate_decision` used by
`summarize` for applicable profiles, with Rust lists bounded to 0–4 entries.
Applicability overrides and the wrapper retain small-domain Rust regression tests. The report evaluator always supplies `inventory_exhaustive=false`
for inventory v1; the harness verifies the aggregation function, not the complete
inventory/report pipeline or reason strings.
Creusot compiles that same function from `src/policy/aggregation.rs` through the
proof-only Cargo manifest in this directory. Its quantified specification describes
membership, independently of the implementation's flags and traversal order.

### Inspection coverage

Let F = read failures + analysis failures + enumeration failures and
I = partial files + unsupported files. The classification specification requires `Failed` iff F > 0 and
read-ok equals analysis-failed; otherwise positive F or I requires `Partial`.
With F = I = 0, positive unknown files requires `Unknown`; otherwise the result is
`CompleteWithinScope`. In particular, any failure, partial, unsupported or unknown
count prevents complete status. Zero selected files can complete within scope;
this does not mean the unenumerated population was inspected.

Coherent counters satisfy selected = read-ok + read-failed and read-ok = analyzed
+ partial + analysis-failed + unsupported + not-applicable + unknown. `finish`
classifies counters; it does not validate arbitrary externally inconsistent
counters or prove the pipeline produced them. Kani constructs coherent counts
with each terminal count and enumeration failures at most `u64::MAX / 8`, so all
additions are representable, then checks classification and count preservation.
No unbounded coverage-classification proof is currently executed.

### Algorithm assessment

The default Kani lane runs a required Rust integration test against
`assess_algorithm` and the production bundled knowledge package. The test checks
eight classical public-key names (RSA, EC, DH, DSA, ECDH, ECDSA, Ed25519, X25519)
for vulnerable quantum exposure. It checks that bare ML-KEM, ML-DSA and SLH-DSA
have unknown exposure and unknown parameters, and checks the same outcome for
all 128 two-byte identifiers formed by `?` followed by an ASCII byte.

These are runtime regression checks. Kani 0.68.0 hits an internal compiler
error when compiling the bundled knowledge path in the RSA harness. The
experimental Kani assessment harnesses remain available via `--assessment`.
They cover the classical and generic PQC names individually and use a symbolic
second byte for the two-byte unknown-name family. A compiler failure, timeout
or unproved assertion fails that explicit run.
See [the Kani compiler issue](https://github.com/model-checking/kani/issues/4813).
Other unknown-name families, arbitrary-length Unicode identifiers, OIDs,
certificate composition, parameter parsing, hybrid combiners and primitive-policy prerequisites are outside this PoC's
formal proof boundary; existing tests still apply.

## Maintaining the proofs

Keep contracts, Kani harnesses, Rust regression assertions and mutation controls
aligned with the product requirements. Run the pinned proof runner and applicable
workspace checks after executable changes; review specifications, trust boundaries
and negative controls independently. Do not expand proof claims beyond the
verified functions and bounds. Historical measurements retain their original scope.

## Reproduce

Prerequisites: Python 3.10+, Rustup and the root `rust-toolchain.toml`; native
macOS arm64 or Linux x86_64 for the tested verifier configurations. Install Kani
with `cargo install --locked kani-verifier --version 0.68.0` and `cargo kani setup`.
Install the pinned [Creusot stack](CREUSOT.md#reproduce) for deductive proofs.
Downloads/installations need network access; the prepared proofs do not call AI
services. Lean and Elan are not prerequisites.

From the repository root:

```sh
python3 -m unittest discover -s tests/formal-verification -v
python3 scripts/formal-verification.py --mode all --timeout 300
```

Use `--mode kani` or `--mode creusot` for separate lanes. `all` runs both. Each command gets its own
timeout. A fresh UTC-named directory below `target/formal-verification/` contains
`results.json`, command logs and Creusot proof/mutation artifacts.
An explicit `--out-dir` must not already exist, preventing stale-success reuse.
Every requested check must pass for exit 0. Step statuses distinguish `passed`,
`failed`, `not_run` (could not start) and `timeout` (the child process group was
killed). Lane/overall failure includes unavailable or timed-out required steps;
an unrequested lane remains `not_run`. Kani zero-harness success is rejected.
The default Kani lane requires two proof harnesses (policy aggregation and
inspection coverage) and the bundled knowledge runtime test.
`selected_harnesses` lists the proofs, and `knowledge_assessment` records the
runtime check separately. `experimental_assessment` defaults to `not_run`.
CI runs this default scope. The recorded input hashes include
`knowledge/manifest.json` and every release file it lists. Changes under
`knowledge/` trigger the verification workflow.
See [measured results and limitations](RESULTS.md).
`--assessment` requires Kani (`--mode kani` or `--mode all`); using it with
`--mode creusot` is rejected before any tool runs. The retired `--mode lean` is
rejected as an unsupported argument.
Runner results use `schema_version: 2`, containing Kani and Creusot lanes. The
retired `lean` and `comparison` fields are absent. Historical version-1 results
are preserved without migration or reinterpretation.

The runner binds results to the HEAD plus SHA-256 hashes of Rust/Cargo/toolchain,
proof, runner, runner-test and workflow inputs, and rejects source changes during
execution. This is a drift guard and reproducibility record, not proof that the
specification is correct. CI reruns both verifiers for source/dependency/proof input
changes, on pushes, pull requests and manual invocation, as separate jobs from
ordinary tests. Each job has a 45-minute ceiling (including installation) and artifacts survive verification
failure. A cancelled job or installation failure without `results.json` means
verification did not complete; it is never proof success. Fork PRs need no secrets.
Independent review of contract meaning and proof scope remains necessary.

## References

* [Local assessment contract](../architecture/LOCAL-ASSESSMENT-V1.md)
* [Kani installation](https://model-checking.github.io/kani/install-guide.html),
  [usage](https://model-checking.github.io/kani/usage.html)
* [Carl M. Kadie's Vibe Validation article](https://levelup.gitconnected.com/nine-rules-for-vibe-validation-of-vibe-coded-algorithms-20db019f5583):
  independently specify, review for counterexamples and specification gaps, then
  machine-check the proof. The PoC
  adopts those correctness guardrails, not the article's multi-agent workflow.
* [Creusot](https://github.com/creusot-rs/creusot),
  [Verus](https://github.com/verus-lang/verus)
