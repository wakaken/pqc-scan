# Task088 source-fixed regression protocol

Compare develop04719d48d811e305d7ff37d8ae861515271bd2ad with the v0.6 KB
implementation using the27 priority primary repositories and8 comparison
repositories from the inherited registry. Keep those populations separate.
The existing acquisition manifests, exact commits, input scope and scanner
selection controls are mandatory; no network fetch or target code execution is
part of this evaluation. Preserve input incompleteness rather than treating it
as complete inspection.

Use one serial run per executable, one scanner thread, a600-second wall timeout,
a2MiB per-file limit and the inherited required-artifact and verification bounds.
Set collectPerformance=false. Wall timeout is only an operational bound, not a
performance result. Do not collect or compare timings, CPU or RSS.

Each build receipt binds exact binary bytes, rules and source. Use the baseline
rules captured from the exact source archive and the v0.6 generated rules. Compare
positions, stable IDs, observation facts, assurance, classification and rendered
content. Explain every material difference with source-backed dispositions.
A count difference is not accuracy. Registry scopes have no qualified truth;
this descriptive regression cannot establish precision or recall. Reuse existing
qualified test oracles where applicable and separately bind any source-backed
labeled interval before making an accuracy claim. No new holdout independence
claim is made for historically exposed inputs.

All reports and invocation receipts live outside the checkout and input roots.
Execution, inspection completeness, accuracy and acceptance are distinct. Failed,
missing or incompatible observations remain unavailable. Browser acceptance and
final implementation/test reviews are separate completion gates.
