<!-- README hero -->
<p align="center">
  <img src="docs/images/pqc-scan-banner.webp" alt="pqc-scan / Post-Quantum Cryptography Migration Scanner" width="100%">
</p>

<p align="center">
  <a href="https://github.com/wakaken/pqc-scan/actions/workflows/pqc-scan.yml"><img alt="CI" src="https://github.com/wakaken/pqc-scan/actions/workflows/pqc-scan.yml/badge.svg?branch=develop"></a>
  <a href="https://github.com/wakaken/pqc-scan/releases"><img alt="Release" src="https://img.shields.io/github/v/release/wakaken/pqc-scan?display_name=tag"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-blue"></a>
  <img alt="Rust" src="https://img.shields.io/badge/built%20with-Rust-CE422B?logo=rust&logoColor=white">
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="#report-preview">Report preview</a> ·
  <a href="docs/user/COVERAGE.md">Coverage & limits</a> ·
  <a href="README.ja.md">日本語</a>
</p>

| Discover | Investigate | Report |
| :--- | :--- | :--- |
| Identify supported cryptographic references in local source, config, certificates, and manifests. | Review locations, migration guidance, and inspection completeness. | Read results in HTML/Markdown and share JSON/SARIF with other tools. |

<!-- /README hero -->

# pqc-scan

[日本語](README.ja.md)

`pqc-scan` is a Rust command-line tool for investigating migration to post-quantum cryptography (PQC).
It reads local project files, finds references to cryptographic algorithms and libraries, and reports the locations and suggested follow-up work.
Use it to decide what to investigate before changing JWT, TLS, PKI, SSH or other cryptographic components.

`pqc-scan` is local-first: scanning and report generation run entirely in your local environment. During these operations, it does not connect to external services over the internet. It does not automatically connect to external AI services or LLMs, and it does not send the scanned source code to external services.

## Contents

- [What can I scan?](#targets)
- [What does it do?](#features)
- [Run your first scan](#quick-start)
- [Scan in your browser](#web-scan)
- [Report preview](#report-preview)
- [Read the results](#results)
- [Use migration review](#migration-review)
- [Inspect TLS/SSH endpoints](#endpoint-probing)
- [User guides](#guides)
- [Limits and privacy](#limits)
- [License](#license)

<a id="targets"></a>

## What can I scan?

Point the scanner at a local repository. It inspects the following artifacts within its supported patterns and formats:

| Artifact | Languages or file examples | What the scanner looks for |
|---|---|---|
| Source code | Java, Go, JavaScript, TypeScript/TSX, Python, Rust, Ruby, PHP, C#, C, C++ | Cryptographic APIs, algorithm names and related usage patterns |
| Middleware configuration files | Kubernetes/Ingress, nginx, Apache httpd, Envoy, Istio, HAProxy, Traefik | TLS/cipher/group settings and other cryptographic configuration signals |
| Certificate files | `.pem`, `.crt`, `.cer`, `.der` | Signature and subject-key algorithms, supported key sizes/curves, validity periods and public fingerprints |
| Dependency manifests and locks | `Cargo.toml`, `Cargo.lock`, `package.json`, npm/pnpm locks, Python/Ruby/Java/Go files, Composer, NuGet/MSBuild, vcpkg, Conan and literal CMake references | Relevant libraries, declared version constraints and supported resolution records |
| SBOM files | CycloneDX JSON and SPDX JSON | SBOMs used for the scanned project, describing its dependency components and packages |

File selection defaults to 2 MiB per file. See [file-size limits](docs/user/SCANNING.md#file-size-limit).

Starting with v0.6, private-key file scanning and private-key header findings are removed.
Known private-key filenames/formats and keystores, including PKCS#12/PFX, are excluded before reading,
even with `--include-non-scannable`. Public keys, public certificates, cryptographic API calls and key references remain supported.
See [excluded secret files and limits](docs/user/SCANNING.md#secret-files).

<a id="features"></a>

## What does it do?

- Locates cryptographic references and attaches severity, risk labels and source context.
- Provides checks for migration to post-quantum cryptography (PQC), tailored to the language and runtime.
- Writes HTML/Markdown for investigation and JSON/SARIF for integration with other tools.
- Lists cryptographic scan results and software dependencies separately.
- Uses a fixed offline [cryptographic knowledge base](docs/user/KNOWLEDGE.md), with explicit local package selection and recorded editions.
- Lets you enter the purpose and usage of cryptography to organize the checks needed for migration to PQC.

v0.6.1 includes 137 built-in rules. See the [v0.6.1 release notes](docs/releases/v0.6.1.md)
for changes. Use the scanner, rules and cryptographic knowledge base from the same bundle; follow the [cryptographic knowledge base update procedure](docs/user/KNOWLEDGE.md) when selecting another edition.

Reports retain ordinary arguments and surrounding code while masking recognized
secret values. See [source excerpts](docs/user/REPORTS.md#source-excerpts).

A reference to a PQC algorithm is useful evidence, but it does not establish that the application uses it successfully. The [report guide](docs/user/REPORTS.md#pqc-findings) explains these findings with examples.

<a id="quick-start"></a>

## Run your first scan

Choose one of three ways to run the tool.

| Method | Requirements and instructions |
|---|---|
| Install from source | Requires Rust. Follow the installation and scan steps below |
| Use a macOS Apple Silicon binary | No Rust installation is required. Follow the [installation guide](docs/user/DISTRIBUTION.md) to download and extract a published archive |
| Run from source without installing | Requires Rust. Use `cargo run` to build and run instead of `cargo install`. See the [instructions](docs/user/SCANNING.md#from-source) |

The following steps cover **installing from source and running a scan**.

### 1. Install

Obtain this repository and install with the following commands:

```bash
cd /path/to/pqc-scan
cargo install --locked --path crates/pqc_scan_cli
```

The executable embeds the default rules and knowledge, so it works on its own.
The updated v0.6.1 downloads include this behavior; replace earlier downloads
using the [installation guide](docs/user/DISTRIBUTION.md#standalone-executable).
Check the installation with `pqc-scan --help` or `pqc-scan --version`.
If the command is not found, check that `~/.cargo/bin` is in `PATH`.

### 2. Scan

Use the `pqc-scan` command installed above. Replace these paths for your environment:

- `/path/to/your-product`: the project folder to inspect
- `/path/to/reports/product-scan`: a new report directory outside the scanned project

```bash
pqc-scan scan /path/to/your-product --format all --out-dir /path/to/reports/product-scan
```

Add `--lang ja` to produce Japanese HTML and Markdown.

### 3. Open the report

Open `report.html` from the output directory in your browser to review the results.
Keep `report.rules.html` alongside it when moving the HTML report elsewhere.
Use `report.md` to read or share a text version.

See the [scanning guide](docs/user/SCANNING.md) for output formats, input selection
and output paths, and the [report guide](docs/user/REPORTS.md) for interpretation.
To select folders and scan in your browser, continue with the next section.

<a id="web-scan"></a>

## Scan in your browser

After installing from source, start the local server with the command below. For a binary archive, see the [installation guide](docs/user/DISTRIBUTION.md#use-the-browser-interface).

```bash
pqc-scan serve --root /path/to/projects
```

1. The default browser opens the start page. If it does not, copy the complete `http://127.0.0.1:8787/<session>/` URL printed in the terminal into your browser.
2. Select one or more folders within `--root` using the rows or checkboxes. On macOS and Linux, optionally enable **Generate PQC migration impact graph** in **Scan settings** (off by default). Then choose **Scan selected folders**. Double-click to open a folder; use Back/Forward or the path above the list to navigate. You cannot move outside the root, and symbolic links are not shown.
3. Folders are scanned in selection order, and each keeps its own results. For multiple folders, use each folder's result to open its scan report or continue to migration review when available. Browser Back lets you scan another folder.
4. Stop the server with **Ctrl+C** in the terminal where you started it. Reports remain in the printed `pqc-scan-web-*` directory. Keep `report.html` and `report.rules.html` together for offline reading. If you generated a graph, keep `crypto-graph.html` alongside them and open it from the scan report.

The server listens only on `127.0.0.1` and runs the same static scan as the CLI.
Scanning stays on the machine running the server, without sending source code or
reports to external services. See [local web scanning](docs/user/SCANNING.md#local-web-scanning)
for constraints and options.

<a id="report-preview"></a>

## Report preview

The scan HTML report includes a severity summary, rule groups, search/filters, and a file tree with finding counts. Expand findings for locations, source evidence and recommended checks; follow the rule guide for explanations. Language (English/Japanese), light/dark theme and browser-local time display work offline.

These examples were scanned with v0.6.1, selecting the file shown for each project. Findings are expanded to show the matching source lines and surrounding code. Counts refer to the selected file; the OpenSSL example includes incomplete inspection.

### Keycloak

RSA key handling in `KeyUtils.java`, line 70.

![Keycloak finding and source code in light mode](docs/images/v0.6/v061-oss-keycloak-light-en.jpg)

<details>
<summary>Show dark mode</summary>

![Keycloak finding and source code in dark mode](docs/images/v0.6/v061-oss-keycloak-dark-en.jpg)

</details>

### Kubernetes

RSA key generation in `pki_helpers.go`, line 597.

![Kubernetes finding and source code in light mode](docs/images/v0.6/v061-oss-kubernetes-light-en.jpg)

<details>
<summary>Show dark mode</summary>

![Kubernetes finding and source code in dark mode](docs/images/v0.6/v061-oss-kubernetes-dark-en.jpg)

</details>

### OpenSSL

RSA key-generation API definition in `rsa_gen.c`, line 42.

![OpenSSL finding and source code in light mode](docs/images/v0.6/v061-oss-openssl-light-en.jpg)

<details>
<summary>Show dark mode</summary>

![OpenSSL finding and source code in dark mode](docs/images/v0.6/v061-oss-openssl-dark-en.jpg)

</details>

<a id="results"></a>

## Read the results

Open `report.html` in your browser and review it in this order:

1. Check **Inspection scope and completion** to see what was inspected and which files need follow-up.
2. Open a finding and review its file location, surrounding code and suggested checks. Investigate its actual use before deciding whether to make a change.
3. Use search and filters for repeated findings. Follow the report's rule explanations to understand a matched rule.

With `--format all`, the CLI saves these files:

| File | Purpose |
|---|---|
| `report.html` | Review findings and inspection status in a browser |
| `report.rules.html` | Read matched rule explanations; keep it alongside `report.html` |
| `report.md` | Read or share findings and inspection status as text |
| `report.json` | Use findings with other tools |
| `report.sarif` | Pass findings to SARIF-compatible tools |
| `cbom.json` | Review the cryptographic findings inventory |
| `dependency-sbom.json` | Review the software dependency inventory |
| `scan.knowledge.v2.json` | Retain the cryptographic knowledge base edition, sources and output hashes |

HTML and Markdown combine equivalent findings at the same location and retain
matched rules in the details. Inspection totals count files.

See the [report guide](docs/user/REPORTS.md) for additional inventory, assessment
and diagnostic output, CycloneDX 1.7 exports (`--cyclonedx-17`) and inventory
comparison (`diff`).

Test code is included by default. See [scanning](docs/user/SCANNING.md#exclude-test-code)
for `--exclude-tests`, the **Exclude test code** option and custom `.pqcignore` paths.

<a id="migration-review"></a>

## Use migration review

Enter the purpose and usage of detected cryptography to see what to do for
migration to PQC and when to proceed. After installing from source, start it with:

```bash
pqc-scan serve --migration --root /path/to/projects
```

1. Select folders in the opened page and scan them, then choose **Review migration**.
   For multiple folders or history, check the target name before selecting its card.
   **Open scan report ↗** opens the original findings.
2. Enter the purpose and usage of cryptography, then choose **Prepare review items**.
3. Check the evaluation time and schedule, starting with urgent investigations.
   Read each decision's **What to do** and **When to proceed**, then use
   **View detection locations** to inspect its evidence.

Normally, leave **When to evaluate** at **Current time when preparing items**.
Choose **a specific time** to review a past situation.
The page warns when an assertion is later than the evaluation time and will not apply to that assessment.

Choose the save action for the content you need:

| Action | Saved content |
|---|---|
| Save report (HTML) | The migration review report for later reading |
| Save input (JSON) | Purpose, usage and other input for reassessment |
| Save assessment data | The complete evaluation; separate from the input JSON used for reassessment |
| Save cryptographic knowledge base version and sources | `scan.knowledge.v2.json` for retaining the assessment basis |

**Save input (JSON)** shows retrieval status.
After the download starts, check your browser’s download location for `migration-context.json`.
If it fails, follow the message and try again from the current result.

Follow the [eight illustrated steps](docs/user/SCANNING.md#web-migration-walkthrough)
for the workflow and [reading the migration report](docs/user/REPORTS.md#saved-assessment)
for decision meanings. See [input and reassessment](docs/user/SCANNING.md#optional-migration-context-and-reassessment)
and [saved evidence and declarations](docs/user/SAVED-EVIDENCE.md) to reuse saved input.

Use [assessment by operation](docs/user/SAVED-EVIDENCE.md#review-cryptographic-uses-by-operation) with `assess --use-context` to review operations sharing a change site separately.

Export the [PQC migration impact graph](docs/user/REPORTS.md#crypto-graph) with `scan --inventory-json --crypto-graph`. Open it from the scan report and choose a scheme to review where it is specified and which callers to test. If the scheme is unknown, start with a library or cryptographic API. Verify migration needs and production use separately.

Under **Review by algorithm family**, select a family such as RSA, filter locations by operation or purpose, evidence and test path, and export the selection as CSV. Each scheme shows quantum exposure and migration candidates when supported by the knowledge base.

<a id="endpoint-probing"></a>

## Inspect TLS/SSH endpoints

Endpoint diagnostics (`probe`) connect to an authorized endpoint to inspect the cryptographic algorithms used by TLS or SSH.

### 1. Get the diagnostic commands

For a binary installation, choose `network` in the [installation guide](docs/user/DISTRIBUTION.md).
Replace `pqc-scan` below with the path to `bin/pqc-scan` in the extracted bundle.

For a source installation, run this from the repository root:

```bash
cargo install --locked --path crates/pqc_scan_cli --features probe-tls,probe-ssh,probe-ssh-kex
```

### 2. Inspect an authorized endpoint

Replace `service.example` and the port with an endpoint whose administrator has authorized the inspection.
Use a new report directory for each diagnostic run.

Establish a TLS connection and inspect the selected version, algorithms and public certificates:

```bash
pqc-scan probe tls service.example --port 443 --out-dir /path/to/reports/tls
```

Collect the algorithms advertised by an SSH server. This command performs no key exchange or login:

```bash
pqc-scan probe ssh service.example --port 22 --out-dir /path/to/reports/ssh
```

To check SSH hybrid ML-KEM768+X25519 key exchange, supply a trusted Ed25519 public host key.
Obtain it from the administrator or another independently trusted channel. Do not supply a private key.

```bash
pqc-scan probe ssh-kex service.example --port 22 --host-key-file /path/to/trusted-host.pub --out-dir /path/to/reports/ssh-kex
```

`ssh-kex` verifies the public host key and key exchange, then disconnects without user authentication or login.

### 3. Open the report

Open `report.html` in the chosen output directory to inspect the result and reasons for failure or incomplete inspection.
Use `report.md` for text, or the JSON in the same directory for other tools.

TLS verifies the certificate and endpoint name. `probe ssh` records unauthenticated advertisements.
None of these checks certifies the safety or completed PQC migration of the entire server.
See the [TLS/SSH guide](docs/user/PROBING.md) for internal/local endpoint authorization, public CA selection, supported algorithms and diagnostic limits.

See the [ten-provider TLS observations](docs/user/PROBING.md#cloud-tls-observations) for the website endpoints checked on December 4, 2026.

<a id="guides"></a>

## User guides

| Guide | What you can learn |
|---|---|
| [Installation and local packages](docs/user/DISTRIBUTION.md) | Install a binary or build from source, upgrade, and return to an earlier version |
| [Scanning repositories](docs/user/SCANNING.md) | Select folders, run scans, choose an output directory, and check files that could not be fully inspected |
| [Understanding reports](docs/user/REPORTS.md) | Interpret findings and migration decisions, and choose the right output files |
| [Supported inputs and inspection limits](docs/user/COVERAGE.md) | Check supported languages and files, excluded inputs, and what to review before sharing reports |
| [Saved evidence and declarations](docs/user/SAVED-EVIDENCE.md) | Save and reuse purpose and usage input, set its expiry, and reassess saved findings |
| [TLS/SSH diagnostics](docs/user/PROBING.md) | Use the `network` variant to inspect an authorized endpoint over TLS or SSH |
| [Cryptographic knowledge](docs/user/KNOWLEDGE.md) | Validate/select a local cryptographic knowledge base and retain the basis for replay |


<a id="limits"></a>

## Limits and privacy

### When interpreting findings

Findings identify algorithm references and places to investigate; they do not establish runtime use.
False positives and missed references are possible, so check the actual purpose before deciding what to change.
Zero findings do not establish safety or completed PQC migration.

Artifact scans do not contact endpoints, install dependencies or validate certificate trust chains.
Invoke `probe` explicitly for endpoint diagnostics as shown above.

### When choosing scan inputs

Known private-key paths and keystores are excluded before reading, even with expanded scan options.
Other selected regular files are read within the configured size limit. Git-ignore rules, excluded directories and known binary formats also limit the scope.
Ambiguously named files and embedded secrets may still be read; see [secret file exclusions and limits](docs/user/SCANNING.md#secret-files).
If parsing stops partway through a file, available findings are retained. Check **Inspection scope and completion** in the report for unfinished inspection.

See [supported inputs and inspection limits](docs/user/COVERAGE.md) for languages, formats and bounds,
and [inspection status](docs/user/SCANNING.md#diagnostics) for ways to investigate incomplete checks.

### Before sharing reports

Supported private-key and credential syntax is masked, but this is not a universal secret detector.
Unknown or obfuscated content, and information in paths or identifiers, can remain visible.
Inspect the report before sharing and review the [privacy and scan-scope limits](docs/user/COVERAGE.md#privacy).

<a id="license"></a>

## License

[MIT](LICENSE). Bundled dependencies have their own licenses; see the archive’s
`DEPENDENCY-LICENSES.json` and `licenses/` directory.
