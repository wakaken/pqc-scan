# Cryptographic knowledge authoring

This directory contains the single authored KB package. The initial seed contains 3,217 independently admitted records in 102 declared files.
The 2026-12-03 remediation adds 13 admitted source/detection records and updates
the Ruby rule adapter: that remediation produced 3,230 records in 106 declared files.
Release closure adds 41 independently admitted objects (two implementation-source
identities, 17 frozen API source projections, four current source projections,
16 SSH provenance/link descriptors and two shared construction facts). The current
candidate has 3,271 records in 110 declared files. Historical source projections
are implementation compatibility evidence, not current scientific admission.
Exact content approvals, deferred-reference closure, retirement originals and
retained primary sources are recorded in task088. Structural and publication
validation, final regressions and both independent implementation/test reviews
pass. See [task088 results](../tasks/088/RESULTS.md) for the completed acceptance
criteria and the limits of the recorded accuracy evidence. Release publication
is a separate operation.

## Package boundaries

- `manifest.json` selects exact file bytes, the upstream commit, data/schema and
  assessment catalog editions, required capabilities and generated-rule digest.
- `upstream/cyclonedx/<commit>/` retains original registry/schema/license bytes.
  Curated updates never edit those files.
- `curated/` contains algorithm crosswalks, detection descriptors, assessment
  claims, capability conditions, migration candidates, local advice, display
  messages and source metadata. Directory names are editorial organization;
  each record's closed `body.kind` determines its schema.
- `schemas/` describes the supported data model. Runtime validation uses the
  model compiled into the binary; supplied schemas cannot replace that validator.

The loader captures and checks a complete package before use. Queries and report
projection reuse that immutable snapshot without network access or file reloads.
The README is authoring documentation and is excluded from the semantic manifest.

## Prepare a change

1. Identify the affected existing IDs, source consumers and expected behavior.
   Record corrections or retirement reasons rather than erasing historical facts.
2. Capture the primary document edition, exact URI, publication status, section,
   retrieval date, content SHA-256 and applicable usage terms. Keep the relevant
   acquisition evidence with the task. A baseline implementation is extraction
   evidence, not independent scientific or compatibility verification.
3. Add draft records and explicit references. Separate observed names, API
   availability, provider/build conditions, runtime installation, selected
   parameters and negotiated behavior. An absent declaration proves none of these.
4. Check the primary statement and its scope, including errata, dates, operation
   and version boundaries. Separate factual statements from local advisory policy.
   AI may propose or structure data; its own assertion does not admit a record.
5. Obtain the applicable independent review, then record its identity/date and
   the verified disposition. Unresolved facts remain draft or rejected and are
   unavailable to formal queries. Preserve the review and original evidence.
6. Refresh the manifest and run the selected binary's structural validation:

   ```sh
   python3 scripts/knowledge.py refresh-manifest knowledge
   pqc-scan kb validate knowledge
   pqc-scan kb info --kb-dir knowledge
   ```

7. For an admitted package, generate its compatibility rules with
   `kb export-rules --kb-dir <package> --out-dir <rules>`. Follow the CLI's
   generated-rule digest checks; do not independently edit generated definitions.
8. Compare packages with `scripts/knowledge.py diff <before> <after>` and
   `pqc-scan kb diff <before> <after>`. The former compares declared bytes; the
   latter reports semantic records and direct references. Neither is approval or
   a complete behavioral-impact analysis.
9. Run affected positive/negative, unknown, conflict, same-executable data-update
   and regression checks. Apply the repository's final-source and review gates.
   An initial release also needs complete baseline dispositions, source-backed
   corpus checks, paired reports and real browser evidence.
10. Only prepare a distributable package after `kb validate --publishable`
    succeeds. Packaging also binds the supplied binary's embedded package hash
    to the captured package. Do not bypass the gate by changing verification flags.

Upstream acquisition is explicit. `scripts/knowledge.py pin-cyclonedx knowledge
--commit <40-hex-commit>` creates a new immutable intake and does not select it or
promote knowledge. Review registry differences and affected curated crosswalks
before changing the manifest. Automatic fetch, merge and approval are outside
the v0.6 maintenance procedure.

## Conditions and presentation

Typed equality, inequality, numeric/version ranges and record dates have bounded
semantics. Missing premises remain unknown, including inequality; missing is not
evidence for a negative claim. Numeric declarations, unresolved constraints and
missing hints are distinct and do not establish installed runtime support.

Dated standardization status is separate from a version-scoped API description.
Coverage intervals follow the cited edition, not an invented earliest algorithm
publication date. When a source prints only a publication month, a conservative
interval starts on the first UTC day after that month. An unknown transition day
can leave an explicit historical gap; the status in that gap is unknown. FIPS
final status is not applied before its published effective day. A missing status
does not erase separately known component/risk facts or attest approval for use.

Finding advice uses explicit structured anchors, order, typed conditions and an
admitted action message. Terminal rules cannot overlap at the same order; unknown
conditions and unavailable action messages cannot stop later advice. Public
reference flags use finite equality/prefix/contains classifiers over already
recorded fields; they do not read source files or discover deployed libraries.

Message `action_id` binds EN/JA variants. `output_id` on advice messages preserves
the external action ID. Missing or unverified locales use the original-text
fallback rather than an unrelated legacy translation. `status.<code>` messages
provide scoped security/standards descriptions for migration reports without
changing their canonical machine fields. Conditions and safety facts belong in
claims/capabilities, not separately maintained English and Japanese prose.

Version prose can reference a capability boundary with
`{{kb:cap:<id>#version_min}}` or `{{kb:cap:<id>#version_max_exclusive}}`.
The corresponding `backend_version_min` and `backend_version_max_exclusive`
properties format the single `backend.version` range where one is present.
The package must declare `message-capability.v1`. References must resolve to a
capability with one matching library/backend version range. No expressions, code, nested
substitutions or arbitrary fields are evaluated. There are at most eight
substitutions per text and 128 per message. Identity/priority fields cannot
contain substitutions. Expired or unverified facts make the rendered message
unavailable; reports do not display unresolved placeholders. Receipts retain
factual dependencies and `kb diff` reports their direct message impact.

Rendering a catalog boundary does not apply its deployment conditions or prove
installed support. Keep provider/build/operation qualifications explicit in the
paired copy. A maximum applicability bound is not necessarily a deprecation date.
Node crypto/WebCrypto and OpenJDK key-generation boundaries are independently
admitted, along with the remaining254 library capability records. Admission
confirms the cited, bounded descriptions; deployment support still depends on
provider, build, operation and environment conditions. Future unadmitted API and advisory
records remain excluded from formal queries.

Advisory `recommendation.when` can use `version_baseline` with `field`,
`capability_ref` and `comparison` (`before` or `at_least`). Declare
`version-baseline.v1`. This compares a numeric declaration to the same single
`library.version` minimum used by the message reference. It does not evaluate or
prove the capability's provider/build/operation conditions. Missing, expired,
unverified or nonnumeric inputs remain unknown. The operator is restricted to
recommendations; it cannot recursively derive capability or safety facts.
Receipts and semantic diffs include these direct dependencies. Complementary
comparisons of one field against one reference are disjoint; different references
do not automatically resolve overlapping advice.

See the adopted [data contract](../docs/roadmap/v0.6/KB-DESIGN.md) and
[roadmap](../docs/roadmap/v0.6/ROADMAP.md) for the full compatibility and release
criteria. Completion requires usable admitted seed data and removal of superseded
authored knowledge tables, in addition to the loader and API.


Function-definition and conditional-macro spellings use bounded `lookup.v1`
descriptors under `source.c.definition:` and `source.c.conditional:`, requiring
`source-definitions.v1`. Optional top-level, macro-binding and qualified-scope
constraints restrict the existing parser; they do not implement a preprocessor
or prove library provenance/execution. Native identity projection uses
`inventory.identity:<namespace>:<identifier>` with `inventory-identity.v1`.
These local uncertainty descriptors do not change serialized algorithm attributes
or asset keys. Missing explicit interpretation does not establish parameter or
cryptographic validity. Their consultation is retained in the scan sidecar.
