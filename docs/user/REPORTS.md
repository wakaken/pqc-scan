# Understanding reports
[日本語](REPORTS.ja.md) · [README](https://github.com/wakaken/pqc-scan/blob/develop/README.md)

This guide explains how to review scan results and choose a report.

After a scan, use the human report to investigate findings, then choose machine-readable files for tracking or automation. A finding records evidence and suggested checks; it is not an instruction to replace an algorithm without investigating its use.

Reports show findings, locations and suggested next steps. The inspection overview separately identifies incomplete checks and files needing follow-up.

## Contents

- [Review findings](#review)
- [Interpret risk and PQC findings](#pqc-findings)
- [Choose a report, including CBOM and SBOM](#choose-report)
- [Capture richer inventory](#inventory)
- [Investigate PQC migration impact by scheme](#crypto-graph)
- [Export CycloneDX 1.7](#cyclonedx)
- [Compare inventories](#diff)
- [Reassess saved evidence](#saved-assessment)
- [Read SARIF locations](#sarif-locations)

<a id="review"></a>

## Review findings

Open `report.html` in a browser and follow these four steps. The screenshots use v0.6.1 and the same Keycloak, Kubernetes and OpenSSL source locations as the README, with one complete source file per project. They cover selected files, not entire projects. Counts, paths and code do not establish deployed use. The OpenSSL report retains incomplete inspection.

### 1. Check what was inspected

Start with **Inspection scope and completion**: selected files, analyzed files and
files needing follow-up. If inspection is unfinished, open the reasons and file
examples to decide what to inspect next. **Scope and exclusions** records the
size limit, test exclusion and other conditions used for this scan.

![Check inspection scope, completion and severity distribution](../images/v0.6/v061-oss-guide-report-01-overview-en.jpg)

The Keycloak example has one selected and analyzed file. Completed inspection or zero findings
does not establish project-wide safety or completed PQC migration. The top totals
and severity chart continue to show the whole report after filtering.

### 2. Narrow down the findings

Use **Search conditions** to combine an algorithm/description/filename search with
severity, risk, rule and file filters. The Kubernetes example searches `RSA` and selects
`TS_GO_RSA_USAGE` and `cmd/kubeadm/app/util/pkiutil/pki_helpers.go`, leaving two matching findings.
You can also choose a file from the **Files** tree.

![Filter by search text, rule and file](../images/v0.6/v061-oss-guide-report-02-filters-en.jpg)

Use **Show all results** to clear the conditions. PQC references are included in
**Inventory**, so check that view when investigating algorithms already referenced
in the project. Filters change visible results and tree badges, while saved data and the top summary stay unchanged. A file with informational findings can have a zero badge in the candidate view; switch to **All** or **Inventory** before concluding there are no references.

### 3. Open a location and read the evidence and actions

Expand the finding heading, then its filename and position. Read the
source context and **Check** guidance. Establish whether the reference belongs
to application code, configuration, dependencies, an example or a test.
**Matched rules** retains the rules that matched this location.

The source and rule-dialog examples below show OpenSSL `crypto/rsa/rsa_gen.c`, line 42.

![Read the location, source context and checks](../images/v0.6/v061-oss-guide-report-header-en.jpg)

A dependency declaration identifies a library and version, not the cryptographic
operations actually used or enabled. Read the location’s **Guidance** and
**Technical details**, then verify the runtime, library and peer conditions
before considering a change.

Reference selection uses recognized APIs, key provenance and operation purpose,
not project names, paths or application variable names. A supported runtime alone
does not establish a source binding: unresolved aliases, dynamic settings and
unsupported syntax can receive checks without replacement code. Apply the shown
conditions to your own key lifecycle, protocol and caller before adapting a reference.

Recognized nginx, OpenSSH client/server, Apache TLS virtual-host, HAProxy
frontend/backend and Envoy downstream/upstream settings can include reference
configurations for the environment after required updates. Reference before and Reference after are
classical and hybrid communication controls, not patches for your source.
Check the actual product/backend/build and peer support before using them. Keep
CA, DNS-name and SSH host-key/user authentication, and verify each proxy TLS leg
separately. Hybrid key exchange does not imply PQC certificate or host-key
authentication. Includes, templates and ambiguous or unsupported configuration
contexts may receive checks without a concrete example.

Source-bound Envoy examples currently require unambiguous block YAML. JSON, flow
YAML and other unsupported contexts can still produce findings, but do not select
a concrete example. The displayed JSON reference configurations themselves were
executed in the dedicated environment.

Each location has **Overview**, **Guidance** and **Technical details** tabs.
Overview opens first, showing severity, protected source and the next useful
check. It uses the detected line and up to two captured context lines on each
side. For TLS 1.0/1.1 name references, first confirm whether the effective
configuration enables that protocol before considering its removal.
Missing positions and unavailable context remain explicit; the report does
not reopen files. Technical details retains all captured context, each matched rule’s risk and rule evidence. Dependency names, versions and ordinary settings remain readable in source excerpts. Recognized credentials and private values are masked. Encoded or malformed regions that cannot be separated safely remain protected.

Guidance compares the selected **Reference before** and **Reference after** with
a unified diff. Old/new line numbers and −/+ signs distinguish removed and added
lines. Every changed block is included with two context lines; omitted unchanged
lines are labeled. Conditions needed before applying an example appear above
its diff; validation follows below. Advice without code shows the next checks as
steps. Reviewed bundled advice uses concise copy; changed or custom advice keeps
its supplied wording. Each action in Guidance has one **Conditions and sources** link to
Technical details. When a reference is available, general environment and optional
library investigations remain in Technical details. Without a concrete action,
Guidance starts with the check for the detected location. Optional library advice
does not establish that the library is in use.

Technical details owns detection evidence, applicability confirmation states,
sources and tested environments. It links to original steps or validation already
shown in Guidance instead of repeating them. When Guidance uses a reviewed
summary, the original steps and conditions remain in Technical details. The
applicability table retains each scope, typed condition, confirmation state and
numbered source association. Each source is listed once per action. Original step
order and repeated operations are retained. An example for a future environment
does not confirm that an upgrade is complete.

Open **Full reference before and after / Copy** to read complete code. **Copy after
example only** copies the complete after text, including its final newline and
excluding source, before code, labels and line numbers. A separate before-only
button copies the complete before reference. The result is announced next to the
button. If copying is unavailable or denied, a read-only field receives focus
with the full selected reference ready for Ctrl+C or Command+C. Long code scrolls
inside its block. Full references retain their original line endings. The browser may normalize line endings to LF in the manual-copy field; check the full reference when exact CRLF text matters. Identical/partial pairs and unavailable examples are explained;
when comparison limits are exceeded, use the full references instead.

Use Tab to reach the tabs, links, disclosures, code blocks and copy buttons.
Within a tab list, Left/Right switches sections; Home/End selects the first/last
section. Each location keeps its own selection. Deep links reveal the containing
section even when filters or pagination hid it. Enter or Space activates native
buttons and disclosures. Without JavaScript all three sections remain readable.
Language and theme controls work locally; source and reference code are never
translated. Custom text or missing translations retain their original wording.
Markdown retains the same guidance content and occurrence links, with its existing
text layout. Reference comparisons are advisory and are not source patches or
proof of deployment support. No code is applied automatically.

### 4. Check the meaning of a rule

**About this rule**, to the left of severity in the finding header, opens its meaning, category, severity/risk for this scan and
occurrence count. The sidebar's **Rule explanations** link also opens explanations. The rule selector includes short explanations.
In the dialog, click outside, press Escape or choose **Close** to return to the original link while retaining your filters. Without JavaScript, the link opens a separate explanation page; use **Back to report**.

![Open the rule explanation and review its classification and counts](../images/v0.6/v061-oss-guide-report-rule-dialog-en.jpg)

<a id="pqc-findings"></a>

## Interpret risk and PQC findings

The scanner reports both migration concerns and informational references. Severity helps prioritize investigation; confidence describes a heuristic match, not a calibrated probability that the application is vulnerable.
Risk labels describe the matched signal:

| Label | How to read it |
|---|---|
| `quantum-vulnerable` | A quantum-related migration concern for the referenced algorithm or usage |
| `non-quantum-risk` | A conventional weakness, such as a weak algorithm or certificate-related issue; it is a separate concern from PQC migration |
| `quantum-uncertain` | The available evidence is insufficient to determine quantum readiness |
| `quantum-safe` | The referenced primitive is classified as quantum-resistant; this is not a verdict on the application |

TLS guidance prefers TLS 1.3, retaining securely configured TLS 1.2 only for an identified interoperability need. PQC override settings receive setting-specific checks rather than an assertion of RSA usage.

### Why PQC-related references appear

PQC guidance identifies where a reference is used and which operation to test in the deployment environment. An algorithm name alone does not establish execution or completed migration.

HTML group headers show **PQC detected** when every underlying record is classified as PQC, `info` and `quantum-safe`. This identifies a reference in code, a certificate or another input; it does not assert verified runtime support or completed migration. Severity and machine-readable classifications remain unchanged.

The results include references to ML-KEM (key establishment), ML-DSA and SLH-DSA (signatures), as well as old draft names such as Kyber and Dilithium. These help locate code and dependencies that may already be involved in migration work.
For example:

| Observed reference | What still needs checking |
|---|---|
| An ML-KEM name in code | Whether the intended runtime/provider supports it and whether that path is actually used |
| A PQC-capable library in a dependency file | The resolved version, enabled features and actual API calls; dependency presence alone proves none of these |
| A Kyber/Dilithium draft name | Which implementation and specification version it refers to; old and final names are not interchangeable evidence |
| A TLS setting that disables PQC/hybrid groups | The effective configuration and peer support; this is a configuration signal, not an observed negotiated connection |

Informational findings can also appear in CBOM and SARIF. Read `quantum-safe`
as an algorithm classification, not "migration complete." Dependency findings
remain `quantum-uncertain`.

Before applying migration guidance, check runtime and library support, key and
certificate settings, and peer compatibility. A signature change also requires
compatible keys and a way to distribute public keys. Validate operation and
interoperability in a test environment before production deployment.

<a id="choose-report"></a>

## Choose a report

| File | Selection | Use |
|---|---|---|
| `report.html` | `--format html` or `all` | Investigate findings interactively |
| `report.rules.html` | With HTML | Explain the rules found in this report and link back to their evidence |
| `report.md` | `--format md` or `all` | Share text findings and source/action links |
| `report.json` | `--format json` or `all` | Process findings, evidence, recommendations and summary |
| `report.sarif` | `--format sarif` or `all` | Send findings to Code Scanning tools |
| `cbom.json` | Every report format | Track the cryptographic findings by algorithm, location, risk and guidance |
| `dependency-sbom.json` | Every report format | Track dependencies extracted from manifests, locks and supplied SBOMs |
| `scan.inventory.v1.json` | `--inventory-json` | Keep typed observations, assets and links to legacy findings |
| `scan.assessment.v2.json` | Inventory plus `--policy-profile migration-review-v2` | Review a separate local advisory assessment |
| `scan.knowledge.v2.json` | Every scan | Retain the selected KB, sources and exact output hashes |
| `diagnostics.json` | `--diagnostics` | Check inspection scope, coverage and safe failure reasons |
| `cbom.cdx-1.7.json`, `dependency-sbom.cdx-1.7.json` | `--cyclonedx-17` | Exchange separate CycloneDX 1.7 cryptographic and software inventories |

Use `--format all` to save eight files together, including rule explanations and a record of the cryptographic knowledge base used.
Even when you select a single report format, `cbom.json` and `dependency-sbom.json` are still saved.
To add detailed inventory, diagnostics or CycloneDX files, specify the corresponding options in the table.

Choose the HTML and Markdown language with `--lang en|ja`.

CLI JSON actions may include optional `remediation` metadata for the exact selected
recipe: static applicability, prerequisites, cautions, validation, unresolved
conditions, capability descriptions, document citations and a proposed upgrade path when present.
Guidance metadata stays in English with either `--lang` value; source and code
are retained as supplied. Missing metadata means
applicability is unconfirmed. Existing action fields remain available to older
readers; the optional object has a [focused schema](../../schemas/remediation-v2.schema.json).
`matched` describes satisfied static premises; `conditional` requires checking
unconfirmed target conditions. Reference examples are advisory and are not patches.

Remediation format 2 describes checks in words, such as confirming the cryptographic
backend version or peer support. Private knowledge-record keys and development
task numbers are not included. Source citations give document names, editions and
public URLs; local execution evidence is identified as such without repository paths.
Older format-1 reports remain readable using their retained schema.
Files from previous runs are not automatically removed, so use a new output directory for each scan when comparing results.

The following command saves the eight standard files plus native inventory, diagnostics and both
CycloneDX exports, for a total of twelve files:

```bash
pqc-scan scan /path/to/your-product --format all --inventory-json --diagnostics --cyclonedx-17 --lang en --out-dir /path/to/reports/product-scan --rules-dir /path/to/pqc-scan/rules
```

### Why counts differ

HTML and Markdown may group repeated findings for the same location, algorithm
and issue. JSON, SARIF and inventories retain individual records, so counts may
differ. File counts and finding counts are not vulnerability counts.

<a id="inventory"></a>
## Capture richer inventory

`--inventory-json` adds `scan.inventory.v1.json`, recording cryptographic assets
and finding locations in pqc-scan's own JSON format. `--format all` alone does
not save it. To compare inventories later, use the same
`--repository-scope team/project` for both scans. Do not include secrets or
absolute paths in this name. Inventory does not establish actual use or
completed PQC migration.

```bash
pqc-scan scan . --inventory-json --repository-scope team/project --rules-dir ./rules
```

The inventory keeps dependency declarations and resolved-version records distinct.
A declaration alone does not establish the installed version or actual use.
The scanner does not install packages or resolve dependencies.

<a id="crypto-graph"></a>

## Investigate PQC migration impact by scheme

Choose a new output directory on macOS or Linux. The graph requires explicit selection even with `--format all`.

```bash
pqc-scan scan ./payments --inventory-json --crypto-graph --out-dir ./graph-001 --lang en
```

One scan creates both pages with the default format (`all`) or `--format html`. In `report.html`, choose **PQC migration impact graph** at the top. A finding also offers **View dependency path** when its location identifies a single relationship. **← Scan report** returns to that finding. Both pages carry over language and theme. Keep the files in the same folder.

If you skipped graph generation, scan once more into a new folder with the options above. Earlier reports stay unchanged. A graph created without a scan HTML report, including during reassessment, has no return link.

Start with **Review by algorithm family** and choose RSA or **All families**. Families containing a scheme assessed as quantum vulnerable appear first. File totals include leads without a path. Direct sites count only static specifications. These counts do not establish usage or required changes.

- Filter **Evidence** to **Scheme specified**. Select a line and column to inspect the evidence or **View scheme** to review other sites. Calls with an unknown scheme stay separate from named families.
- Check inventory and source leads in the source code. A fresh scan can also show positions of public scheme names in selected Java key API arguments, Java and JS/TS switch cases, JS/TS `subtle` settings and PHP `$supported_algs` maps. These source leads use the remaining per-file analysis budget and are capped at 1,000 overall. Partial inspection and protected lines can prevent display.
- **Operation or scheme purpose** prefers the operation of a unique same-line API in the same implementation at or before the specification. A scheme can have an unknown purpose. Test paths are inferred from names. Other paths can include examples and unused code.
- **Export filtered CSV** saves matching locations across all pages. It includes scheme, operation or purpose, evidence, relative path, line, column, quantum exposure, scheme candidates and KB date. It excludes excerpts and declarations. Cells that could be interpreted as formulas receive a leading apostrophe. Check paths before sharing.

The selected knowledge base (KB) supplies scheme assessments at its reference date for up to 512 distinct names. For example, candidates include ML-DSA for `RSASSA-PSS` signatures and ML-KEM for `ECDH` key establishment. A key type such as `RSA` alone has no universal replacement. Missing guidance does not rule out migration work. Verify actual use, protocol, provider support, parameters and peer interoperability.

In `crypto-graph.html`, select the scheme you plan to investigate under **Cryptographic schemes**. For example, when reviewing `RSASSA-PSS`, use the paths to distinguish test code from implementation files.

- **Change candidates** lists the file, line and column of each specification. Select a row to inspect evidence from that setting or implementation. Independent sites can specify the same scheme. Changing one may leave the others untouched.
- **Readers and callers** shows one reference per upstream implementation traced on the displayed paths. Select a row to check the call and decide what to test. If the diagram reaches its display limit, start again from a specific candidate. An empty list cannot rule out other callers.
- **Inventory leads without a path** shows exact scheme matches among observations that could not be linked to a call. For unknown schemes, start with a library or API. Check whether each scheme actually needs replacement.

Expand **Locations with no verified link to a crypto operation** and select a location for guidance and, when available, up to two lines of context on either side. If the method containing `setAlgorithm` has one recognized signature API, you can compare the two. Check whether anything reads the setting.

Use **Migration overview** to return to the list. A finding link opens its evidence directly. A standalone graph with one setting opens that setting. From a setting or implementation that specifies a scheme, use **Review impact by scheme** to find other sites. Arrows lead from callers to dependencies. On narrow screens, read from top to bottom.

1. Search for `RS256` in the [payment example](../domain/to-be/object-models.md#v07). The results include a setting and a separate verification site.
2. Select `config.ts`. Both `send` and `retry` call `signToken`, which reads `ALG`. That setting specifies `RS256`. The independent specification in `verify.ts` stays outside this path.
3. Select `signToken` to see the import from `./config` and the highlighted call to `jwt.sign` that uses `algorithm: ALG` in `sign.ts`. Select `retry` to see `import { signToken } from './sign';` and the highlighted call together below the diagram. Line and column numbers refer to the original file before masking.
4. Search for `send.ts` and select the function `send` to see the paths to the cryptographic API and library. The API node shows the import location. Select it to see the call site. Choose **Back** to return to the previous starting point.

Open **Display** to switch between English and Japanese or Light and Dark. Switching languages preserves the search, starting point, selected relationship and filters. Function and file names retain their original spelling. The graph and the scan report share the theme preference when they can access the same browser storage.

- Caller counts cannot establish how many uses are active in production. [Add declarations](SAVED-EVIDENCE.md#crypto-graph) to see the status and counterparty for each use. To match observation and finding IDs, see `bindings` in `crypto-graph.v1.json`.
- Choose **Check scheme and evidence** to see the call site, **Reason** and **Where to check**. If the path has several unresolved calls, switch by API, file, line and column. You can also select a linked API location in the unresolved list.
- For example, if the result of `convert(sigAlgName)` in `Signature.getInstance(convert(sigAlgName))` is unknown, check where callers supply `sigAlgName`. The report recognizes selected setting references and conditional expressions in protected excerpts. If an excerpt is missing or redaction could have shifted the call, check the indicated API argument, such as the first argument for the signature algorithm. These hints do not establish the scheme or runtime value.
- **Unresolved locations across the scan** shows the overall count. Selecting a path initially filters the list to exact file, line and column matches with visible nodes or evidence. Clear the checkbox or select a file to investigate other locations. Graph limits and incomplete inspection are reported separately. Ordinary calls with no indication of a cryptographic dependency can be omitted. Fewer stops alone do not establish better coverage.
- Even without a path, scheme search covers the first 1,000 unmatched observations from JS/TS JWT and JOSE rules and the languages below under **Locations with no verified link to a crypto operation**. Matches with the same scheme and location appear together.
- In addition to relative named ESM imports and function declarations, the graph follows direct calls inside methods and callbacks. For `jsonwebtoken` sign and verify, it supports simple `const` bindings using `require` or destructuring, local constants and private single-use options objects. Dynamic selections, potential overrides and ambiguous definitions remain unresolved. The deployed version is unknown.

### Which calls can I follow?

The regular scan can detect a scheme or API without a caller. The graph follows a limited set of direct references within selected files. For example, in Python, follow `from .sign import sign` to `jwt.encode(p, k, algorithm=ALG)`, then follow `from .config import ALG` to the setting. A separate `RS256` in a verification function is searchable independently.

For JS, TS and TSX, the graph also follows selected Node.js `crypto` calls such as `createHash` and direct references such as `crypto.subtle.digest`. A conditional import does not establish that the branch ran. Web Crypto references do not identify the runtime or provider.

A file with unsupported declarations can still show individually verified API calls and their enclosing functions. Its file-level limitation stays visible, and incomplete exports cannot resolve other files’ references. When one API call and its own scheme share a position, the finding links to the call. Multiple competing calls leave no individual link.

| Language | Cross-file evidence | API or setting |
|---|---|---|
| Java | Static members in the same directory and package, or public static members on an explicitly imported public type | Explicit platform imports and factories such as `Signature.getInstance`, `Cipher.getInstance` and `MessageDigest.getInstance`, including a provider argument. Explicitly imported Apache MINA SSHD helpers such as `SecurityUtils.getSignature` |
| Go | Named function or constant in the same directory and package | `crypto/rsa` signing and verification with PKCS1v15 or PSS and an explicit hash such as `crypto.SHA256`. `crypto/sha256`, `crypto/sha512`, `crypto/ed25519` and internal CIRCL SHAKE constructors |
| Python | Single named import from a sibling module, relative or at scan root | `import jwt` with `jwt.encode` or `jwt.decode` and one allowed scheme. Direct and named imports of hash constructors such as `hashlib.sha256` and `hashlib.md5`. For `hashlib.new`, only a supported literal name in the first argument identifies a scheme |
| Rust | Single `use super::module::name` or simple root-level `use crate::module::name` from a sibling file | Direct imports of `jsonwebtoken` types for `Header::new` and `Validation::new` with an `Algorithm` variant. `Sha256::digest` with explicit imports of the type and `Digest` from `sha2`, and graviola’s `Sha256Context::new` |
| Ruby | One literal `require_relative` and a top-level method or constant | `require 'jwt'` with `JWT.encode` or an explicit verification algorithm in `JWT.decode`. Qualified references such as `OpenSSL::Digest.new` and `OpenSSL::HMAC.digest` |
| PHP | One literal `require` or `require_once` and a global function or constant | Imported OpenSSL signing and verification functions or explicit `\openssl_sign` and `\openssl_verify` inside a namespace. A dynamic digest remains unknown. Explicit global calls such as `\hash_hmac` and `\sodium_crypto_sign_detached` |
| C# | Class-qualified static method or field in the same directory and namespace | `using System.Security.Cryptography`, an `RSA` parameter and `SignData` or `VerifyData` with a hash name. Static APIs such as `SHA256.HashData` and `RSA.Create`. Type annotations and the property name in `HashAlgorithmName.SHA256` are distinguished from variables with the same name |
| C and C++ | One quoted local header with a function definition or constant character array | `<openssl/evp.h>` with `EVP_DigestSignInit_ex` or `EVP_DigestVerifyInit_ex` and a digest name, or a direct digest selector in the corresponding non-`_ex` call. Selectors and calls such as `EVP_sha256`, `EVP_MD_fetch` and `PKCS5_PBKDF2_HMAC` |

The graph also shows direct calls such as Java’s fully qualified `java.security.MessageDigest.getInstance`, Go’s `aes.NewCipher`, Python’s `AES.new`, Rust’s `Sha256::new`, Ruby’s `OpenSSL::Cipher.new` and C#’s `RandomNumberGenerator.Fill`. In PHP, use an explicit global name such as `\hash` or a matching `use function hash;` in a namespace. In C and C++, check the corresponding OpenSSL header for calls such as `RAND_bytes` and `EVP_DigestUpdate`. In JS, TS and TSX, `crypto.getRandomValues` identifies a source of randomness. A call alone may leave the algorithm unknown. Conflicting names or conditional definitions can prevent a link. Open a saved graph with the version that produced it. Older builds may reject unfamiliar API or library names.

For C and C++, the graph follows EVP includes through up to four sibling headers, including simple forwarding headers. Conditional calls inside functions retain an unresolved location. A compatibility header can support an API reference without establishing an OpenSSL library dependency. Calls may survive unrelated syntax errors in an implementation file. Other files cannot use declarations from that damaged file.

In PHP methods within a single namespace, the graph checks scanned files for same-named functions before showing a possible fallback to selected global hash or OpenSSL functions. The location remains unresolved because definitions outside the scan and runtime loading can affect dispatch.

Review conditional C and C++ calls and PHP fallbacks as unconfirmed references. In JSON, a `dynamic` stop marks the exact position of each such `calls` edge to an API. Default forward and reverse walks skip these references. They alone cannot establish a scheme or library dependency. Reassessment preserves saved paths. Rescan older inputs to apply this distinction.

The graph counts enumerated files excluded from inspection separately from read failures. It shows exclusions even when inspection completed within the selected scope.

When checking callers, consider how each language resolves names.

- JS, TS and TSX include direct calls from nested functions. When a conditional expression loads Node.js `crypto` or returns `null`, the graph can show the loader location if the binding is neither overwritten nor passed to an alias.
- Go includes direct calls from methods to functions in the same package. The declaration locations distinguish a method from a function of the same name.
- PHP follows `self::` calls to a `private static` method in the same class with matching arity. Late static binding through `static::` remains unresolved.
- In Java, including inside enums, follow a `Type.CONSTANT` argument to `SecurityUtils.getSignature` or `SecurityUtils.getMessageDigest` to find the scheme setting. A variable shadowing the type name can prevent this link.

Java also supports unqualified and `this` calls to a unique private, static or final method with matching arity. In types with explicit inheritance or implemented interfaces, only zero-argument calls qualify for this check. If a wrapper only returns a factory call on its sole unchanged `String` parameter, a recognized literal belongs to that caller. Other callers and the shared factory can still have an unknown scheme.

For C and C++ files that include `<openssl/evp.h>`, the graph locates registered constants or literal names passed directly to `EVP_PKEY_CTX_new_id` (first argument) or `EVP_PKEY_CTX_new_from_name` (second argument). For example, the call that receives `EVP_PKEY_RSA` or `"RSA"` selects the algorithm. Subsequent calls to `EVP_PKEY_keygen_init`, `EVP_PKEY_keygen` and `EVP_PKEY_generate` do not count as additional selections. An unresolved context leaves a stop in the graph.

Scan both the caller and its quoted local header to follow a definition in that header. The graph recognizes a whole-header `#ifndef NAME_H` or `#if !defined(NAME_H)` followed by the matching definition. An alternative branch or a nested condition on the definition can stop the path. When one quoted sibling header directly includes `<openssl/evp.h>`, some APIs can be traced to the include line in the caller. Unresolved declarations in the header remain visible as a gap.

C++ files with one matched pair of standalone `NAME_NAMESPACE_BEGIN` and `NAME_NAMESPACE_END` markers may retain direct calls inside the pair. This does not establish macro expansion or export the enclosed definitions. In C and C++, a call to an earlier `static` function in the same scope can be traced when the name is unique and the argument count matches.

Direct API calls can also appear inside functions returning pointers and C++ functions defined with a qualified name such as `namespace_name::function_name`. The graph does not infer a key or digest algorithm from arguments to `EVP_PKEY_sign`, `EVP_PKEY_verify`, `EVP_DigestSign` or `EVP_DigestVerify`.

An unknown verification key type leaves the file partially inspected even when the graph has no stops. For example, if `EVP_DigestVerifyInit_ex` receives `SHA256` and a key supplied as a function parameter, check where the caller creates or loads the key.

A hash name identifies only the digest. A header or validation constructor identifies a setting. Neither establishes which key was used or whether signing took place. The graph does not perform linking, macro expansion, package resolution or dynamic dispatch. Ambiguous bindings, unsupported imports, overrides and missing files can stop a path. A failed or partial inspection can leave only a location. The JS/TS example above also supports TSX. All languages share the same limits.

`crypto-graph.v1.json` stores the same relationships. IDs are local to the document. HTML shows unmatched observations separately from the inventory.

**Before sharing a graph**, review the code included in both HTML and JSON. The optional `snippets` field holds each target line with up to two lines on either side. Ordinary relative paths and package names remain visible when identified as module sources in imports, re-exports or calls such as `require()`. URLs, paths with queries, known secret key files and ambiguous module strings stay masked. The graph applies scan report protections and also masks comments, numeric literals and strings of unknown purpose. Long lines may be shortened. The graph reserves up to about 2 MiB for excerpts within the overall size limit. If protection or size limits prevent capture, the report shows the location.

Graph analysis covers up to 512 files of 64 KiB each, with up to 128 calls and stop sites combined per file. Nodes and relationships each have a limit of 10,000 and JSON has a 16 MiB limit. The diagram shows the nearest relationships first, up to depth 32 in each direction and 200 relationships in total. At the limit, narrow the view to callers or dependencies, or move the starting point to see more. Analysis cutoffs appear separately. Output failure prevents publication of the set.

<a id="cyclonedx"></a>
## Export CycloneDX 1.7

To use cryptographic asset and dependency information in tools that support CycloneDX 1.7, add `--cyclonedx-17`:

```bash
pqc-scan scan . --cyclonedx-17 --rules-dir /path/to/pqc-scan/rules --out-dir /path/to/new-output
```

`cbom.cdx-1.7.json` carries observed algorithm/public-key/certificate assets;
`dependency-sbom.cdx-1.7.json` carries software dependency assertions. To also save
`scan.inventory.v1.json`, add `--inventory-json`. Neither `--format all` nor input SBOM detection enables
this export automatically. The two legacy arrays retain their names and shape.

Read the `pqc-scan` properties and conversion-loss notes as well as the standard
fields. A declared constraint or a version reported in an input SBOM is not proof
of installation. Static references are not runtime protocol observations; missing
facts, trust validation, security strength and certification are not invented.

<a id="diff"></a>
## Compare inventories

Capture both scans with `--inventory-json --repository-scope team/project`, then:

```bash
pqc-scan diff /path/to/before/scan.inventory.v1.json /path/to/after/scan.inventory.v1.json --repository-scope team/project --out-dir /path/to/new-diff
```

Both inputs must use the same repository scope and compatible output formats.
The command writes `scan.diff.v1.json` and `scan.diff.v1.md`. Check changes to
rules, assessment policy and inspection scope as well.

A finding that disappears is not proof of remediation. Ambiguous matches and
differences without evidence of inspection remain unresolved. If a possible file
move is suggested, check the original records and the change.

<a id="saved-assessment"></a>

## Review an organization's migration response from saved evidence

`assess` combines detected cryptographic references with declared organization and
system context to explain where attention is needed, what blocks migration and
what to check next. The scan HTML investigates source findings; the assess HTML
supports migration decisions using saved evidence and business assumptions.

Replace the input and context filenames and choose an evaluation time at or after collection.
Replace `YYYY-MM-DDTHH:MM:SS+09:00` with the actual time, including seconds and timezone offset.
See the [saved-input guide](SAVED-EVIDENCE.md) to prepare the context JSON.

```console
pqc-scan assess saved.inventory.v1.json --input-format inventory-v1 \
  --as-of 'YYYY-MM-DDTHH:MM:SS+09:00' --context migration-context.json \
  --out-dir ./migration-report --lang ja
```

Open `migration.assessment.html` in the output directory using a browser. This
is generated directly by assess; no Markdown conversion, QA server or `serve`
command is required. The browser does not open automatically. The command also
writes `migration.assessment.md` and `migration.assessment.v2.json`. See the
[saved-input guide](SAVED-EVIDENCE.md) for formats and context preparation.

For browser input through saving, follow the [eight illustrated steps](SCANNING.md#web-migration-walkthrough). The sections below explain the generated migration review.

Migration Markdown links each record to shared check lists and candidate details.
Each target retains its own decision and candidate references. Expand its details to read evidence, declarations and reference IDs.

### Read the migration decisions

Check the evaluation time and schedule, then review **Urgent** items. Read each
card's **What to do** and **When to proceed**. Depending on purpose and usage,
cards show migration steps, further investigation or continued review.

Open **Other checks**, when present, to review the remaining items. Undetermined
urgency needs more information and does not mean low risk. A test-only declaration
alone does not resolve known concerns. Work items are paged 20 at a time.

The example below uses four Kubernetes source records with a demonstration declaration of Certificates / PKI and Unknown usage. Urgency remains undetermined. Check the effective algorithm and settings at the listed locations, then reassess.

![Kubernetes migration decisions and next checks](../images/v0.6/v061-oss-guide-web-06-review-en.jpg)

### Check dates and declarations

The top of the report shows evaluation time. An active deadline and lead time on
the same record produce separate **Start by**, **Lead time** and **Migration
deadline** fields in Japan time. Passing the start-by date and passing the
migration deadline have separate labels. The top shows up to three date pairs;
remaining pairs are available in the cards. A goal month is planning information
shown under **Assessment details → Applied declarations and planning**; it does
not set a deadline or change urgency. Declared blockers also appear in details
and, for migration plans, in the compatibility step.

**Applied declarations** summarizes values and record counts. Open a card's
**Assessment details** for its reasons, evidence and planning assumptions.
Counts distinguish assessment records from distinct recorded locations; neither
is a count of deployed uses or confirmed vulnerabilities.

### Inspect locations and save the result

Open **View detection locations** and search by algorithm or filename. Locations
are paged 20 at a time. Use each row's **Details** to read the evidence. When the
original scan report remains in the same local job, details also link to the
original finding.

Use **Save assessment data** at the bottom to save the complete assessment JSON.
CLI `assess` writes HTML, Markdown and JSON. See the
[saved-results guide](SAVED-EVIDENCE.md) to reassess saved inputs.

Switch language and light/dark display on the page. `--lang ja` selects Japanese
for the HTML initial language and Markdown. Assessment uses saved inputs without
rescanning or contacting endpoints.

Distinguish declared purpose and usage from facts checked by the scanner.
"Ready" is also based on declarations and requires deployment and compatibility
validation. For exclusions and continued review, check each card's reassessment
conditions. Zero assessment targets do not establish absence of cryptography,
safety or that no action is needed.

<a id="sarif-locations"></a>

## Read SARIF locations

SARIF 2.1.0 lets compatible development tools display finding locations.
File, line and column are included when known; an unknown column leaves the line
available. Selecting SARIF does not change finding IDs or locations in other outputs.
See the [actual JSON examples](#export-examples) below for reading fields.

Each result's `properties.guidance` retains every occurrence action, including
steps, references, reference code and optional remediation metadata. Existing
messages and `properties.recommended_actions` title summaries remain unchanged.
Rule `help.text` contains advisory reading guidance and only action payloads shared
by every occurrence of that rule; different conditions stay with their own results.
No reference example is emitted as `fixes` or `artifactChanges`.

<a id="export-examples"></a>

### Inspect actual SARIF and CBOM JSON

The images below use Kubernetes `cmd/kubeadm/app/util/pkiutil/pki_helpers.go`. To generate the same formats for your own Kubernetes checkout, specify its path and the bundled rules. The pictured scan includes only this file; counts depend on your selected scope and revision:

```sh
pqc-scan scan /path/to/kubernetes --rules-dir /path/to/pqc-scan/rules \
  --format all --out-dir /path/to/reports/kubernetes
```

Open `report.sarif` and `cbom.json` in a JSON-capable editor or viewer. The images
below are JSON excerpts of actual v0.6.1 output, displayed in a generic local
viewer. They are not pqc-scan HTML screens or GitHub Code Scanning screenshots.
Both languages use the same machine-readable field names and values.

![Actual first SARIF result with rule ID and source location](../images/v0.6/v061-oss-guide-sarif-json.jpg)

In `runs[0].results`, read `ruleId`, `level`, `message` and `locations` together.
The shown result is `GO_TLS_RSA_IMPORT` at `cmd/kubeadm/app/util/pkiutil/pki_helpers.go`, line 25, column 3.
`level: "error"` is a SARIF finding level, not a CLI execution failure.
The message includes the evidence limits and migration guidance. A location
is a static reference, not verified runtime use. See the original file before acting.

![Actual first entry of the flat CBOM with algorithm, usage and location](../images/v0.6/v061-oss-guide-cbom-json.jpg)

`cbom.json` is an array. Each entry records `component`, `algorithm`,
`usage_type`, `location`, `quantum_risk` and `migration_hint`. The example records
`crypto/rsa` at the same location. `component` here is a grouping label, not proof of
an installed software package; `usage_type` is the finding category, not a
verified deployment purpose. `quantum_risk` classifies the reference.

For SARIF alone, select `--format sarif`; the flat `cbom.json` and
`dependency-sbom.json` are still written, together with the KB receipt.
For a CycloneDX CBOM, add `--cyclonedx-17` and open **`cbom.cdx-1.7.json`**.
It uses `bomFormat: "CycloneDX"`, `specVersion: "1.7"`, typed components and
`cryptoProperties`; it is a different document from the flat `cbom.json` shown
above. Read its `pqc-scan` properties and conversion-loss notes too.

<a id="versions-and-identity"></a>

## Product versions and record identity

Identical findings produced with the same binary, rules, input and settings can
be compared by ID. Version upgrades or changes to inputs and settings can change
IDs and counts. Compare binary/rule versions, selected scope and settings together.
See the [v0.6.0 compatibility notes](../releases/v0.6.0.md#compatibility).

## Interpreting source-only records

Algorithm and implementation references help locate possible cryptographic use.
Read the code or configuration at the finding location and confirm its purpose
and use in the deployed system before acting. Informational findings are also
available, but a reference alone does not establish a vulnerability or completed PQC migration.

Several findings at one location do not necessarily represent independent uses
of cryptography. A test path or dependency-file classification alone does not
establish that no action is needed.

<a id="source-excerpts"></a>

## Protected source excerpts

From v0.6, known private-key paths and keystores are excluded before reading and
private-key header findings are retired. Excluded paths belong to the scope and
diagnostics, not to completed inspection or findings proving secret exposure.
Masking remains necessary for unidentified files, mixed bundles and secrets embedded
in source/configuration. See [secret file exclusions and limits](SCANNING.md#secret-files).

Source excerpts show the detected line and up to two lines before and after it.
Ordinary code remains visible while recognized credentials and private or shared
key values are masked. Regions that cannot be inspected sufficiently may be
withheld more broadly. A mask alone does not establish that a valid private key was found.

For a directly imported jsonwebtoken signing call whose three arguments are fully
inspectable literal data, the module/API and recognized RSA JOSE `algorithm` /
header `alg` remain readable. The key, nonempty payload and other option values
stay masked.

For an explicit setting such as `jwt.sign(p, k, { algorithm: ALG })`, excerpts
can also show a named relative import or a local constant with a recognized
algorithm. The names `p` and `k` remain visible when they are formal parameters.
Inline payloads, keys and other options stay masked. Shadowed bindings,
potential option overrides or inspection limits can hide the entire argument
list. This protection cannot identify every secret.
