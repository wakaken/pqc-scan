# pqc-scan verification map

Read this index before selecting Regression or Full journeys. Each feature file records sub-features, the user entry point, a real driver, and limitations. Smoke coverage is deliberately small.

| Feature | Driver and observable proof |
| --- | --- |
| [CLI and rules](cli.md) | Real executable help/version/rule discovery and rejected inputs. |
| [Static detection and scope](detection.md) | Positive/negative files, actual locations, inspection dispositions, and privacy controls. |
| [Machine exports](exports.md) | JSON, inventory, SARIF, CBOM, CycloneDX, schemas, and identity/reference integrity. |
| [Rendered HTML reports](html-report.md) | Loopback browser, search/filter/reset, details, rule explanations, keyboard, languages, and offline layout. |
| [Corpus and OSS quality](oss-quality.md) | Existing frozen in-tree corpora and separately available full OSS coordinator with source-bound evidence. |

For the [v0.7 impact graph](../SKILL.md#v07-pqc-migration-impact-graph), follow the scan, saved graph, reassessment and browser journey. Its OSS evaluation uses separate inputs from the migration decision checks.

For Phase 6, use the [migration decision checks](../SKILL.md#phase-6-migration-decisions) for internal behavior, saved-input compatibility and 11a–d. The opt-in journey spans CLI, machine exports and rendered reports.

Smoke and the v0.6.1 Remediation journey are automated by `../scripts/verify.py`; the latter drives 22 static language/role cases and public v2 exports. The other entries compose repository harnesses and browser observations; they do not claim all paths were exercised. Optional probes, `serve`, inventory `diff`, context, and migration-assessment workflows remain additional affected-feature checks through their existing CLI integration tests and user guides. Expand this map when work changes those journeys.

Source and live evidence are recorded per feature. These journeys do not claim
that every bullet, optional probe or cryptographic environment was rerun. Current
policy output is v2; legacy v1 input support is a separate contract. Full corpus
and performance jobs may be held even when their tools exist: read the current
workflow and protocol before choosing a command.
