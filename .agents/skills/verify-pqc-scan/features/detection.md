# Static detection and inspection scope

## Sub-features

Rule detection and locations, benign negatives, repeated occurrences, test selection, file-size boundaries, ignored paths, symlinks, malformed/unsupported inputs, inspection completeness, and redaction.

## How to get to it (user POV)

Run `pqc-scan scan INPUT --rules-dir rules --format all --diagnostics --out-dir OUTPUT`. Use `--exclude-tests` and `--require-complete` when the affected requirement calls for them. Outputs must stay outside INPUT.

## Driving it with the CLI

Smoke creates a synthetic `app.rs` with one `RS256` reference and a benign `plain.rs`. Require `JWT_RS256` at `app.rs:1` in the positive report, zero negative findings, one scanned file in each, and unchanged input hashes. Read `diagnostics.json` for actual terminal dispositions; zero findings alone never proves complete inspection.

For Regression, use `cargo test -p pqc_scan_cli --test ast_occurrences --test example_inspection --test file_size_limit --test test_selection --test evidence_privacy --test dependency_privacy --locked`. Add the affected detector/core/rule tests. `cargo test -p pqc_scan_detectors --test occurrence_context --locked` exercises occurrence/project binding through the existing pipeline, including actual Cargo/Gemfile/NuGet declarations and API/configuration negative controls. These internal facts do not raise observation assurance or change legacy output fields. `cargo test -p pqc_scan_core recommendation --lib --locked` and `cargo test -p pqc_scan_knowledge remediation --lib --locked` cover source/target recipe separation, execution-receipt binding, version/unknown/conflict controls, role/purpose, action identity, ordering and safe terminal behavior. Selection fixtures do not admit working cryptographic examples. Existing `crates/pqc_scan_detectors/tests/individual_rule_quality.rs` and the frozen corpus runner cover broader rule cases. Rules must retain schema/unique-ID validation and relevant positives and negatives.

Run `verify.py remediation` for one serial actual-CLI journey across all fifteen
families/twenty-one mandatory subcases: Java JCA/BC; Node crypto and WebCrypto each
JS/TS; Go/rustls; Python/.NET; OpenSSL C/C++; Ruby; nginx; SSH client/server;
Apache server; HAProxy frontend/backend; Envoy downstream/upstream. These are
source/context/export controls, not cryptographic execution or deployed support.

SC01 uses a synthetic permission error and a successful rescan of the same file. Both scans have zero findings. Require the first diagnostic to identify the unreadable file and the second scope to be complete. Retain separate unsupported, partial and excluded cases.

For the [graph detector tests](../../../../crates/pqc_scan_detectors/tests/crypto_graph.rs), check that a named class expression can shadow the imported JWT object. Change a method in a relative module or a sibling imported for side effects and verify that the old API and scheme are no longer asserted. Exercise ES modules, CommonJS, ambiguous extensions and Unicode escapes on both declarations and references. Keep an unrelated unchanged setting as a positive control. After reassignment to a dynamic target, require a stop at the call site and no direct edge to the original function.

## Gotchas

Task097 adds `cargo test -p pqc_scan_detectors --test signature_remediation
--locked` and `cargo test -p pqc_scan_knowledge --test reference_python_dotnet
--locked`. Check Python's same unmodified RSA key plus PSS signing and .NET's
built-in RSA.Create/SignData binding; wrong operations/imports, aliases/shadowing,
backend/platform and old/unknown/conflicting versions must not imply support.
The shared-fuel regression preserves existing findings and inspection/diagnostics
at budgets 465/526/538 for C#; OpenSSL and middleware tests compare bounded low budgets too.
A static positive does not execute the owned signature fixture or admit a changed
recipe. Preserve its separate independently reviewed operation receipt.


Task095's source-preserving transitions add `cargo test -p pqc_scan_detectors
--test migration_policy --test occurrence_context --locked` and `cargo test -p
pqc_scan_knowledge --test reference_java_node --locked`. Check primary API/provider
routes, code-free alternatives, declared versions versus compiler targets and
installed environments, separate future-target rejection, imported/shadowed or
mutated ownership, EN/JA full-payload binding, and old-KB/new-capability controls.
Real Java/Node operation proof comes from the owned task fixtures and receipts,
not these static selection tests. Node WebCrypto enriches an existing RSA-PSS
key-generation/key-size hit; standalone `subtle.sign` is not new detection coverage.

The synthetic smoke does not cover certificates, keys, dependency resolution facts, all languages, or every rule. Keep failed, partial, unsupported, unknown, and complete inspection distinct. A malformed fixture's unavailable precondition is a failed journey, not a reason to delete the assertion. Never run scanned code or install its dependencies. Use synthetic privacy canaries and existing public certificate fixtures only.

Task096 adds `cargo test -p pqc_scan_detectors --test tls_remediation --locked`
and `cargo test -p pqc_scan_knowledge --test reference_go_rustls --locked` for
same-config/provider binding, scoped declarations, unknown/conflicting targets,
FIPS/features and exact-edition selection. These static tests do not execute the
scanned TLS sources; owned task096 fixtures separately prove authenticated hybrid
connections, rejection and explicitly allowed classical fallback.

Task098 adds `cargo test -p pqc_scan_detectors --test openssl_remediation --locked`
and `cargo test -p pqc_scan_knowledge --test reference_openssl_ruby --locked`.
Keep C/C++ setter/configuration and Ruby wrapper/backend identity separate. Check
actual EN/JA code against the owned fixtures, authenticated hybrid negotiation,
negative paths, scoped declarations, exact edition gates and unchanged legacy
detections/inspection across bounded budgets. These static inputs are never
executed by the scanner; task098's fixed isolated runner supplies operation proof.

Task099 adds `cargo test -p pqc_scan_detectors --test middleware_remediation --locked`
and `cargo test -p pqc_scan_knowledge --test reference_middleware --locked` plus
the configuration parser unit tests. Check all eight product/role routes, literal
rule/directive identity, wrong/ambiguous roles, includes/templates/comments,
duplicate options/keys, bounded block-YAML source paths and exact portable SSH
editions. Protocol directives must not invent algorithm identities. Known-false
provider/build/non-FIPS/peer/identity premises exclude concrete examples; unknown
future conditions remain conditional only for independently executed fixtures.
Compare legacy detections, status and diagnostics at fixed low budgets. Task099's
owned runner, not scanning, proves authenticated Before/After application transfer
and role-isolated rejection on each proxy TLS leg.

Task100 adds `cargo test -p pqc_scan_report --test remediation_projection --locked`
and core `document_locale_provenance` coverage. Check optional canonical metadata,
old-reader round trips, missing/mismatched provenance, exact selected locale,
source/capability references, external long citations, masking and full-payload
SARIF common-help intersection. Existing messages/title summaries and legacy-only
writers remain stable; reference examples never become patches.
