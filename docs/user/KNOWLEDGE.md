# Select and retain cryptographic knowledge

[日本語](KNOWLEDGE.ja.md) · [Scanning](SCANNING.md)

Scans and assessments use a fixed, bundled cryptographic knowledge base (KB)
unless you select a complete local package with `--kb-dir`. The KB supplies
supported names, API mappings, assessment facts and migration guidance.
Scanning does not fetch or update knowledge over the network.

The optional `probe tls` and `probe ssh` commands can also select this local KB
for descriptive classification and public-attribute interpretation. They retain
their network/trust boundaries.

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

Packages containing structured remediation guidance also check complete example
pairs, EN/JA consistency, operation references and their sources and dates. A
required engine capability that your executable does not support stops loading;
use an executable that supports the selected package. KB validation does not run
examples. Working examples require a separately reviewed and executed fixture.
This KB contract does not by itself add new working reference examples to reports.

API names and project version declarations are separate evidence. A static API
reference does not prove execution; a manifest does not prove the installed
runtime or backend. Missing, ambiguous or conflicting declarations cannot confirm
that a reference example applies. Check the effective deployment separately.
Java compiler source/release settings are compilation-target declarations, not
the running JVM version. An arbitrary `java.version` property does not establish
the effective compiler target either.


Scanner-selected replacement code requires a reviewed execution receipt and known
source API, algorithm and purpose. An execution-verified recipe is `matched` only
when its target conditions are satisfied, and `conditional` when target conditions
are unconfirmed. Known incompatibility or conflict excludes it. Otherwise guidance
stays a code-free strategy. Existing Java/JWT placeholders are no longer selected
as replacement code; framework and configuration guidance provides checks instead.
The bundled edition includes executed Java JCA/BC and Node crypto/WebCrypto
ML-DSA-65 signing references, with separate JavaScript and TypeScript examples.
The examples generate fresh keys and provision public SPKI for verification.
The first candidate keeps the recognized API/implementation family. Explicit
standard-JDK and BC providers select separate Java routes; recognized imports are
supported, while ambiguous, provider-less or dynamic provider selection keeps
code-free checking guidance. Node crypto and Node-owned WebCrypto have separate
routes. Node crypto currently follows an explicitly bound signing object and RSA key;
chained `createSign(...).update(...).sign(...)` expressions remain code-free when
the bounded analysis cannot establish that binding. WebCrypto selection requires recognized RSA-PSS key generation
that is already detected by the key-size rule; a standalone `subtle.sign` call
does not gain a new detection. Other implementations appear as code-free alternatives.

Python cryptography and built-in .NET also have executed ML-DSA-65 signature
references. Python selection currently requires direct module-level RSA generation
and signing with the same unmodified key and recognized PSS import; aliases,
nested scopes and ambiguous bindings remain code-free. .NET selection requires a
direct built-in RSA.Create binding followed by SignData; a class name or key
generation alone does not establish signature purpose. These routes keep their
original library family and describe any required upgrade separately.
Python execution used Python 3.12.12 / cryptography 48.0.0 and its wheel's OpenSSL
4.0.0, with a raw public-only verifier. The wheel backend can differ from system
libssl. .NET execution used SDK 10.0.100 / runtime 10.0.0 / Alpine 3.22.2 linux/arm64 /
OpenSSL 3.5.4-r0, with a public-only SPKI verifier. In this .NET release, SPKI
import/export is experimental (SYSLIB5006); the example acknowledges only those
API diagnostics and promises no stable encoding or protocol interoperability.
Provision new public keys through an authenticated channel. Check actual signing,
verification, tamper/wrong-key rejection and invalid encodings; distinguish
unsupported backend/platform failures from input failures. A false support check
or skipped operation is not success.

The Go crypto/tls and Rust rustls references address a recognized classical-only
group override in the same configuration as an existing TLS suite finding. They
keep standard Go TLS or the explicitly selected rustls aws-lc-rs provider. They do
not add detection of every group setting. Unknown, shadowed, dynamic or modified
configurations stay code-free. The examples use authenticated TLS 1.3 with a
trusted root and expected hostname; hybrid key exchange does not establish PQC
certificate authentication. X25519 fallback is explicitly permitted and must be
reported separately. Go execution used 1.24.0, non-FIPS TLS with tlsmlkem enabled;
Go 1.24 has no public ConnectionState.CurveID, so verification uses a hybrid-only
peer. Rust execution used rustls 0.23.27 / aws-lc-rs 1.13.0 / aws-lc-sys 0.28.2,
non-FIPS, with the frozen lock and aws_lc_rs, prefer-post-quantum, std and tls12
features. Without prefer-post-quantum, hybrid is still available; default preference
and actual negotiated groups are separate checks. The TLS1.2 suite is not replaced
by a hybrid suite. Retain mandatory FIPS policy and assess a separate supported route.

The C/C++ OpenSSL and Ruby OpenSSL references keep their original interface and
configure a hybrid-only TLS 1.3 group. C and C++ were separately compiled and run
with GCC/G++ 14.2.0 and OpenSSL 3.5.4, default provider and EC/ECX/ML-KEM support.
Ruby execution used Ruby 3.4.7, openssl gem 4.0.0 and linked OpenSSL 3.5.4; gem
methods and backend support are separate checks. The C source route uses a known
group setter and recognized X25519 setting; Ruby additionally requires a direct,
unmodified SSLContext binding. Unknown or dynamic receiver ownership remains
code-free. Supply an authenticated CA file, port and nonempty expected hostname;
preserve peer and hostname verification. Confirm X25519MLKEM768 after the actual
handshake. Invalid/unsupported groups, non-overlap, untrusted peers and hostname
mismatches must fail distinctly. Hybrid key sharing does not migrate certificate
signatures. The exact releases record testing; revalidate the supported release
being deployed rather than downgrading to a test pin.

References labeled **after upgrade** explain the scoped declared version, required
update and remaining deployment checks. Their target conditions are evaluated
separately from the current environment. They do not mean the current environment
supports the API or that an upgrade has happened. Known-incompatible future
targets are excluded. A declaration meeting the documented version boundary does
not prove provider/backend/build support. Do not downgrade to a fixture's version.

Exact tested editions are execution provenance, not a requirement to switch JDK
distribution. The BC example does not require JDK 24: execution covered Java 21
and 24; compilation for Java 8 does not establish runtime success on Java 8.
Node WebCrypto ML-DSA remains experimental. These signature examples do not establish browser, JWT,
certificate or Java TLS support.

An invalid explicitly selected package stops the operation. It does not fall
back to the bundled edition. Custom rules continue to use `--rules-dir`.

## Reuse KB initialization

`scan`, `serve`, `assess`, `probe tls` and `probe ssh` can reuse a private local cache of validated KB data
on macOS and Linux, including across separate CLI invocations. Original package
files and their content hashes are checked on every load. Changed KB bytes or a
changed loader build invalidate the cached data. The cache does not contain
scanned source, findings or assessment context. A running web session keeps its
captured snapshot; cache updates do not change that session's knowledge.

External packages selected with `--kb-dir` use this cache by default. Bundled KB
loading is faster without disk caching on the measured seed, so it uses normal
loading unless `PQC_SCAN_KB_CACHE_DIR` is explicitly set. Cache validation has a
cost; caching does not guarantee lower latency or memory use for every package.

By default the cache is under `~/Library/Caches/pqc-scan/knowledge-v1` on macOS,
or `~/.cache/pqc-scan/knowledge-v1` on Linux. An absolute `XDG_CACHE_HOME` takes
precedence. Use `PQC_SCAN_KB_CACHE_DIR=/absolute/private/path` to choose another
trusted cache directory. Do not use a downloaded KB or scanned repository as the
cache location. The directory and files must be accessible only to their owner;
unsafe permissions, extended macOS ACLs, unavailable storage or corrupt data
cause normal validated loading. Other platforms use normal loading.

To disable cache use for a command:

```bash
PQC_SCAN_NO_KB_CACHE=1 pqc-scan scan ./src --format json --out-dir ./pqc-report
```

`kb info` and `kb validate` perform normal validation without this cache. Keep the
original KB for replay; the cache is not a backup or a published data package.
The cache has bounded entries and payloads. Once full, new entries are not stored;
old loader editions can occupy the slots. You may remove the dedicated cache
directory to reclaim it; subsequent operations rebuild entries as needed.

## Scan with an updated package

Use a reviewed package from a source you trust. If its detection definitions have
changed, export its associated default rules into a fresh directory, then select
both directories for the scan:

```bash
pqc-scan kb export-rules --kb-dir ./updated-knowledge --out-dir ./updated-rules
pqc-scan scan . --kb-dir ./updated-knowledge --rules-dir ./updated-rules/default \
  --inventory-json --policy-profile migration-review-v2 --out-dir ./pqc-report
```

Keep your custom rules separately. A copied rule ID alone does not activate a
built-in source adapter; the captured matcher definition must also match.
New API names that fit existing adapters can be added through data. New syntax,
state tracking or protocol parsing needs an executable with that capability.

Within supported engine capabilities, a reviewed KB update can change reference
examples, explanatory text and prerequisites without replacing the executable.
An unchanged finding ID does not mean its guidance is unchanged. Compare the KB
editions and read the new prerequisites, cautions and validation steps before
using a reference example; the scan does not apply it or run its commands.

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
any assessment context. CLI output includes `scan.knowledge.v2.json`, recording
the KB/schema/catalog editions, content and upstream hashes, rule hash, evaluation
basis and output hashes. The v2 receipt lists readable descriptions, exact consulted
record-content hashes and numbered document citations instead of internal KB keys.
Consultation alone does not mean a claim was applied. Source numbers refer to the
same receipt's source list; local example evidence is distinguished from public
documentation. Prior `scan.knowledge.v1.json` files retain their original format;
new runs write `scan.knowledge.v2.json`. Use a fresh output directory when comparing
versions because old files are not deleted automatically.

Use the same retained inputs, KB and explicit evaluation date for replay. If the
old package is unavailable, select another edition deliberately and treat the
result as a new assessment. Library versions declared in source files do not
establish installed providers, build options or peer support.

In assessment format 2, `classical_concerns`, `standards_restrictions` and
`knowledge_uncertainty` are separate categories. A standard's scope note does not
establish a classical weakness or a project violation. Unresolved applicability
blocks a clean Pass while preserving independent known risks and parameters.


Migration candidates distinguish declared support from work required before
cutover. Implementation and interoperability validation remains a required step
in the human reports and canonical candidate data. Readiness describes the
applicable declarations; it does not report that those checks or deployment have
already succeeded.
