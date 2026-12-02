# Select and retain cryptographic knowledge

[日本語](KNOWLEDGE.ja.md) · [Scanning](SCANNING.md)

Scans and assessments use a fixed, bundled cryptographic knowledge base (KB)
unless you select a complete local package with `--kb-dir`. The KB supplies
supported names, API mappings, assessment facts and migration guidance.
Scanning does not fetch or update knowledge over the network.

## Check the package

Inspect the bundled edition, or validate a local package before selecting it:

```bash
pqc-scan kb info
pqc-scan kb info --kb-dir ./updated-knowledge
pqc-scan kb validate ./updated-knowledge
```

Validation checks structure, hashes, references, supported adapters and conflicting
claims. Only verified records are used in formal queries. Draft or missing facts
and unresolved conditions remain unknown. Validation does not establish deployed
library support, successful cryptographic operations or migration completion.

An invalid explicitly selected package stops the operation. It does not fall
back to the bundled edition. Custom rules continue to use `--rules-dir`.

## Scan with an updated package

Use a reviewed package from a source you trust. If its detection definitions have
changed, export its associated default rules into a fresh directory, then select
both directories for the scan:

```bash
pqc-scan kb export-rules --kb-dir ./updated-knowledge --out-dir ./updated-rules
pqc-scan scan . --kb-dir ./updated-knowledge --rules-dir ./updated-rules \
  --inventory-json --policy-profile migration-review-v2 --out-dir ./pqc-report
```

Keep your custom rules separately. A copied rule ID alone does not activate a
built-in source adapter; the captured matcher definition must also match.
New API names that fit existing adapters can be added through data. New syntax,
state tracking or protocol parsing needs an executable with that capability.

## Reassess saved observations

The v1 inventory, TLS and SSH input formats remain readable. New assessments use
v2 output: `scan.assessment.v2.json` for scan policy, and
`migration.assessment.v2.json` for saved-evidence review. Update integrations that
read assessment JSON. An explicit retired v1 evaluation profile or catalog is
rejected; use `migration-review-v2` for new scan assessments.

Migration candidates depend on the declared purpose. An RSA reference with an
unknown purpose does not select a signature replacement. Declared RSA signature
use can list ML-DSA and SLH-DSA, with deployment prerequisites still unresolved.
The initial catalog does not propose replacing an already-PQC signature or AES
encryption merely because it was detected.

```bash
pqc-scan assess ./scan.inventory.v1.json --input-format inventory-v1 \
  --as-of 2026-12-03T00:00:00Z --kb-dir ./updated-knowledge --out-dir ./reassessment
```

Replace the example time with your intended evaluation instant, at or after the
recorded collection time. Reassessment preserves collection identity and assurance;
it does not rescan files, reconnect to an endpoint or attest the collector.
Without `--kb-dir`, reassessment uses the current executable's bundled edition.
It does not recreate an earlier assessment merely because the input is unchanged.

## Retain what you used

Keep the executable, exact KB package, actual rule directory, saved inputs and
any assessment context. CLI output includes `scan.knowledge.v1.json`, recording
the KB/schema/catalog editions, content and upstream hashes, rule hash, evaluation
basis and output hashes. Consulted knowledge IDs are audit references; consultation
alone does not mean a claim was applied.

Use the same retained inputs, KB and explicit evaluation date for replay. If the
old package is unavailable, select another edition deliberately and treat the
result as a new assessment. Library versions declared in source files do not
establish installed providers, build options or peer support.

In v2, `classical_concerns`, `standards_restrictions` and
`knowledge_uncertainty` are separate categories. A standard's scope note does not
establish a classical weakness or a project violation. Unresolved applicability
blocks a clean Pass while preserving independent known risks and parameters.


Migration candidates distinguish declared support from work required before
cutover. Implementation and interoperability validation remains a required step
in the human reports and canonical candidate data. Readiness describes the
applicable declarations; it does not report that those checks or deployment have
already succeeded.
