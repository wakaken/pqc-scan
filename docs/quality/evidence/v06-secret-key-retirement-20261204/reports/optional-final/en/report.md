# PQC Migration Scan Report

Generated: 2026-12-04 12:09:17 +09:00 (UTC+09:00)

Findings to review (items): 7 / Informational findings (items): 0 / Files inspected: 5

|Severity|Count (all findings)|
|---|---:|
|critical|3|
|high|1|
|medium|3|

## Risk candidate index

|Rule / description|Severity|Risk|Hits|Files|
|---|---|---|---:|---:|
|[CERT_RSA_2048](#rule-0) Certificate subject public key is 2048-bit RSA.|critical|quantum-vulnerable|1|1|
|[CERT_RSA_SIGNATURE](#rule-1) Certificate signed with an RSA-based algorithm detected.|critical|quantum-vulnerable|1|1|
|[JWT_RS256](#rule-2) RS256 algorithm name referenced; active signing and effective policy are not established.|critical|quantum-vulnerable|1|1|
|[SSH_RSA_ALGO](#rule-3) ssh-rsa algorithm usage detected.|high|quantum-vulnerable|1|1|
|[SSH_AUTHORIZED_KEYS_RSA](#rule-4) A line beginning with the ssh-rsa token was found; file purpose and key-body validity are unverified...|medium|quantum-vulnerable|1|1|
|[SSH_CONFIG_HOSTKEY_RSA](#rule-5) SSH HostKey text references a path containing ssh_host_rsa_key; the actual key type is unverified.|medium|quantum-vulnerable|1|1|
|[TS_PY_RSA_USAGE](#rule-6) RSA-related usage detected from Python AST.|medium|quantum-vulnerable|1|1|

## Informational inventory index

|Rule / description|Severity|Risk|Hits|Files|
|---|---|---|---:|---:|

<a id="rule-0"></a>

## CERT_RSA_2048

Certificate subject public key is 2048-bit RSA.

Check: Plan supported PQC certificate signatures with issuer and peer compatibility checks; larger classical keys alone do not remove quantum exposure.

|Location|Evidence|Next action / details|
|---|---|---|
|<a id="finding-0"></a>[public.der:1:1](#finding-0)|RSA 2048-bit|Plan supported PQC certificate signatures with issuer and peer compatibility checks; larger classical keys alone do not remove quantum exposure. / Source unavailable|

Shared checks for these locations (not verified facts about each line):

- [Adopt a phased hybrid PQC migration plan](#action-0)
- [Plan certificate algorithm and trust-store migration](#action-1)

Detection records at this location: 2 · Review the distinct rules and evidence. These records are not necessarily independent cryptographic uses.


### public.der:1:1 — Matched rules

- `CERT_RSA_2048` (critical): Certificate subject public key is 2048-bit RSA. — Plan supported PQC certificate signatures with issuer and peer compatibility checks; larger classical keys alone do not remove quantum exposure.

<a id="rule-1"></a>

## CERT_RSA_SIGNATURE

Certificate signed with an RSA-based algorithm detected.

Check: Verify issuer, verifier and key-format support before evaluating standardized PQC certificate signatures.

|Location|Evidence|Next action / details|
|---|---|---|
|<a id="finding-1"></a>[public.der:1:1](#finding-1)|sha256WithRSAEncryption|Verify issuer, verifier and key-format support before evaluating standardized PQC certificate signatures. / Source unavailable|

Shared checks for these locations (not verified facts about each line):

- [Adopt a phased hybrid PQC migration plan](#action-0)
- [Plan certificate algorithm and trust-store migration](#action-1)

Detection records at this location: 2 · Review the distinct rules and evidence. These records are not necessarily independent cryptographic uses.


### public.der:1:1 — Matched rules

- `CERT_RSA_SIGNATURE` (critical): Certificate signed with an RSA-based algorithm detected. — Verify issuer, verifier and key-format support before evaluating standardized PQC certificate signatures.

<a id="rule-2"></a>

## JWT_RS256

RS256 algorithm name referenced; active signing and effective policy are not established.

Check: Confirm whether this reference belongs to active signing, verification, tests or documentation; assess JOSE formats and peer/library support before selecting PQC signatures.

|Location|Evidence|Next action / details|
|---|---|---|
|<a id="finding-2"></a>[mixed.txt:1:1](#finding-2)|RS256|Review whether the JOSE reference is used for signing, verification, tests or documentation / [Review whether the JOSE reference is used for signing, verification, tests or documentation](#action-2) / [Source](#source-2)|

Shared checks for these locations (not verified facts about each line):

- [Adopt a phased hybrid PQC migration plan](#action-0)
- [Introduce crypto abstraction boundary for algorithm agility](#action-3)

Detection records at this location: 2 · Review the distinct rules and evidence. These records are not necessarily independent cryptographic uses.


### mixed.txt:1:1 — Matched rules

- `JWT_RS256` (critical): RS256 algorithm name referenced; active signing and effective policy are not established. — Confirm whether this reference belongs to active signing, verification, tests or documentation; assess JOSE formats and peer/library support before selecting PQC signatures.
- `API_JOSE_RSA_ALG` (high): An RSA-family JOSE algorithm identifier reference was found. — Confirm the exact JOSE algorithm identifier, key encoding, JWT/JOSE library and all verifiers before selecting a migration path; primitive PQC support alone does not establish compatibility.

<a id="source-2"></a>

### mixed.txt:1:1

    > 1 RS256
      2 [masked-sensitive-value]
      3 [masked-sensitive-value]

<a id="rule-3"></a>

## SSH_RSA_ALGO

ssh-rsa algorithm usage detected.

Check: Plan PQC host authentication separately from hybrid key exchange; ssh-ed25519 remains a classical signature algorithm.

|Location|Evidence|Next action / details|
|---|---|---|
|<a id="finding-3"></a>[id_rsa.pub:1:1](#finding-3)|ssh-rsa|Plan PQC host authentication separately from hybrid key exchange; ssh-ed25519 remains a classical signature algorithm. / [Source](#source-3)|

Shared checks for these locations (not verified facts about each line):

- [Adopt a phased hybrid PQC migration plan](#action-0)

Detection records at this location: 2 · Review the distinct rules and evidence. These records are not necessarily independent cryptographic uses.


### id_rsa.pub:1:1 — Matched rules

- `SSH_RSA_ALGO` (high): ssh-rsa algorithm usage detected. — Plan PQC host authentication separately from hybrid key exchange; ssh-ed25519 remains a classical signature algorithm.

<a id="source-3"></a>

### id_rsa.pub:1:1

    > 1 ssh-rsa SYNTHETIC_PUBLIC_REFERENCE

<a id="rule-4"></a>

## SSH_AUTHORIZED_KEYS_RSA

A line beginning with the ssh-rsa token was found; file purpose and key-body validity are unverified.

Check: Identify the file and use, then validate the public key and access requirements before planning rotation.

|Location|Evidence|Next action / details|
|---|---|---|
|<a id="finding-4"></a>[id_rsa.pub:1:1](#finding-4)|ssh-rsa|Identify the file and use, then validate the public key and access requirements before planning rotation. / [Source](#source-4)|

Shared checks for these locations (not verified facts about each line):

- [Adopt a phased hybrid PQC migration plan](#action-0)

Detection records at this location: 2 · Review the distinct rules and evidence. These records are not necessarily independent cryptographic uses.


### id_rsa.pub:1:1 — Matched rules

- `SSH_AUTHORIZED_KEYS_RSA` (medium): A line beginning with the ssh-rsa token was found; file purpose and key-body validity are unverified. — Identify the file and use, then validate the public key and access requirements before planning rotation.

<a id="source-4"></a>

### id_rsa.pub:1:1

    > 1 ssh-rsa SYNTHETIC_PUBLIC_REFERENCE

<a id="rule-5"></a>

## SSH_CONFIG_HOSTKEY_RSA

SSH HostKey text references a path containing ssh_host_rsa_key; the actual key type is unverified.

Check: Check the referenced file, actual key type, effective SSH configuration and clients before planning key rotation.

|Location|Evidence|Next action / details|
|---|---|---|
|<a id="finding-5"></a>[sshd_config:1:1](#finding-5)|HostKey ***sa_key|Check the referenced file, actual key type, effective SSH configuration and clients before planning key rotation. / [Source](#source-5)|

Shared checks for these locations (not verified facts about each line):

- [Adopt a phased hybrid PQC migration plan](#action-0)

### sshd_config:1:1 — Matched rules

- `SSH_CONFIG_HOSTKEY_RSA` (medium): SSH HostKey text references a path containing ssh_host_rsa_key; the actual key type is unverified. — Check the referenced file, actual key type, effective SSH configuration and clients before planning key rotation.

<a id="source-5"></a>

### sshd_config:1:1

    > 1 HostKey /etc/ssh/ssh_host_rsa_key

<a id="rule-6"></a>

## TS_PY_RSA_USAGE

RSA-related usage detected from Python AST.

Check: Inventory Python RSA API usage as PQC migration targets.

|Location|Evidence|Next action / details|
|---|---|---|
|<a id="finding-6"></a>[api.py:2:7](#finding-6)|rsa.gene***te_key|Inventory Python RSA API usage as PQC migration targets. / [Source](#source-6)|

Shared checks for these locations (not verified facts about each line):

- [Adopt a phased hybrid PQC migration plan](#action-0)
- [Introduce crypto abstraction boundary for algorithm agility](#action-3)
- [Verify deployed runtime and protocol PQC capabilities](#action-4)

### api.py:2:7 — Matched rules

- `TS_PY_RSA_USAGE` (medium): RSA-related usage detected from Python AST. — Inventory Python RSA API usage as PQC migration targets.

<a id="source-6"></a>

### api.py:2:7

      1 from cryptography.hazmat.primitives.asymmetric import rsa
    > 2 key = rsa.generate_private_key(public_exponent=65537, key_size=2048)

## Action details

Each location links only to its applicable action. Identical payloads are printed once.

<a id="action-0"></a>


#### Adopt a phased hybrid PQC migration plan (near-term)

Classical public-key primitives face cryptographically relevant quantum attacks. Plan staged migration and verify protocol and peer compatibility before selecting a hybrid deployment.

1. Inventory all call sites using this algorithm and owner teams.
2. Check for an existing classical + PQC composition; if migration is needed, evaluate compatible staged or hybrid modes before hard cut-over.
3. Define retirement dates for legacy classical algorithms.

References:

- https://csrc.nist.gov/projects/post-quantum-cryptography
- https://csrc.nist.gov/pubs/fips/203/final
- https://csrc.nist.gov/pubs/fips/204/final
<a id="action-1"></a>


#### Plan certificate algorithm and trust-store migration (near-term)

PKI updates require coordinated CA, chain, and relying-party compatibility planning. FIPS 204/205 standardize signature primitives, not a universal hybrid certificate format.

1. Inventory certificate signature algorithms and key sizes from CBOM/report output.
2. Identify the exact certificate construction and encoding, then verify provider, CA, client and trust-store support before planning issuance.
3. Pilot only a supported construction in non-production trust stores; if format or ecosystem support is unavailable, keep issuance unverified and evaluate another supported migration path.
4. Define reissuance plan for quantum-vulnerable roots/intermediates/end-entity certs.

References:

- https://csrc.nist.gov/pubs/fips/204/final
- https://csrc.nist.gov/pubs/fips/205/final
<a id="action-2"></a>


#### Review whether the JOSE reference is used for signing, verification, tests or documentation (near-term)

JWT signatures using classical public-key algorithms become long-term high risk under quantum adversaries.

1. Restrict accepted alg values and explicitly deny weak/legacy defaults.
2. Introduce short-lived tokens during the migration phase.
3. Prepare verifier rollout before signer rollout to avoid compatibility outages.
4. Confirm JOSE algorithm identifiers, key encoding, JWT library support and all verifiers before changing token signatures; primitive support alone is insufficient.

References:

- https://www.rfc-editor.org/rfc/rfc7519
<a id="action-3"></a>


#### Introduce crypto abstraction boundary for algorithm agility (near-term)

Direct algorithm calls create high migration cost. A boundary layer enables staged classical-to-PQC transitions.

1. Wrap signing, verification, keygen, and key exchange behind stable interfaces.
2. Add policy controls to select classical, hybrid, or PQC paths at runtime.

References:

- https://csrc.nist.gov/projects/post-quantum-cryptography
<a id="action-4"></a>


#### Verify deployed runtime and protocol PQC capabilities (planned)

Source declarations and primitive availability do not establish deployment or peer support.

1. cryptography 48.0.0 adds OpenSSL 3.5.0+ support for ML-KEM/ML-DSA; 47.0.0 introduced APIs requiring AWS-LC/BoringSSL. Confirm resolved version and backend.
2. Check resolved versions, provider/features and interoperability before changing production policy.

References:

- https://cryptography.io/en/48.0.0/changelog/
- https://cryptography.io/en/48.0.0/hazmat/primitives/asymmetric/mlkem/
- https://cryptography.io/en/48.0.0/hazmat/primitives/asymmetric/mldsa/

## Inventory exports

- [CBOM](cbom.json): 8
- [Dependency SBOM](dependency-sbom.json): 0


## Inspection coverage

Completeness covers supported inspection within the declared scope, after ignore settings, exclusions and size limits. It does not prove runtime use, certificate trust or security. Unenumerated files remain unknown.

|Item|Value|
|---|---|
|Status|Inspection complete within declared scope (complete_within_scope)|
|Selected files|5|
|Read successfully|5|
|Read failed|0|
|Analyzed|5|
|Partial|0|
|Analysis failed|0|
|Unsupported|0|
|Not applicable|0|
|Unknown|0|
|Enumerated exclusions|8|
|Enumeration failures|0|
|Unenumerated population|Unknown|

## Inspection diagnostics

Counts and up to three example paths per reason; full records remain in diagnostics JSON.

|Item|Value|
|---|---|
|Excluded by default policy (excluded_path): Path is excluded by the default scan policy.|8 records; id_ed25519_sk; id_rsa; privkey.pem|

## Observation assurance and usage

Assurance describes how evidence was collected; usage describes what was observed. Static references and parsed certificates do not prove runtime use or verified trust.

|Item|Value|
|---|---|
|observation-v1-1bc19dce40b602e53f2727329616606b53ba0cd803acdd3c852a1f9b72c55bb2|Assurance: Syntactic pattern (syntactic); Usage: Referenced (referenced)|
|observation-v1-5fb79191a25d832eef2eda8f0500d19838011bd74b0033d011146a79a9dc450b|Assurance: Lexical match (lexical); Usage: Referenced (referenced)|
|observation-v1-8ea8039aa9d0b911db758069fe599521625dc2452d7be955c7cf990fa702c9e1|Assurance: Lexical match (lexical); Usage: Referenced (referenced)|
|observation-v1-3a1f36c608b929285e207f521ade2a6894f37e1d1a8fe83e1bb3ab2f6d9e406d|Assurance: Lexical match (lexical); Usage: Referenced (referenced)|
|observation-v1-ce7a3def08eb4b6ce3c074611ab68713c24af8bf28d163dfea9025a899985737|Assurance: Lexical match (lexical); Usage: Referenced (referenced)|
|observation-v1-093d9fcd144f5a9c7ad32e29c7e63b5d5482727dd4d3ea4b3e9992305baf00c5|Assurance: Parsed public data (parsed); Usage: Unknown (unknown)|
|observation-v1-05322bd8275097ab14b8edaa1c7116fdb75f7c7c3ec01ed176060d3ec2c84de5|Assurance: Lexical match (lexical); Usage: Referenced (referenced)|

## Local advisory assessment

This versioned local policy uses collected facts and unverified operator context. It does not guarantee runtime operation or migration completion. A pass applies only to the stated policy conditions.

|Item|Value|
|---|---|
|Profile|migration-review-v2|
|Overall decision|Local policy concern (fail)|
|Reason codes|inventory_not_exhaustive, applicable_asset_violation|
|asset-v1-dae48197d26ca7335bd9cfb1cb9f7777aaeedd585645f6cf68af6b5450eff8d8|Local policy concern (fail); observed_primitive_quantum_vulnerable|
|asset-v1-21bb03bffb268e7b5726fdb5ff7bfc95036a64a99256d51d55fc7af879da6cb5|Local policy concern (fail); observed_primitive_quantum_vulnerable|
|asset-v1-f9b0807c83fcd58d4c493d946e52184ab54da923f01d82b0a4d4e7fd59f8658e|Local policy concern (fail); observed_primitive_quantum_vulnerable|
|asset-v1-7bbf1f29e19625b0e55aab993b0f879f9b6e4412b02839f7727cae2aadf29cd3|Local policy concern (fail); observed_primitive_quantum_vulnerable|
|asset-v1-8f840a694ce3a2aabc09a6c926ba150227da1967ad9ea770b8d1da6e8d9e7fa1|Local policy concern (fail); observed_primitive_quantum_vulnerable|
|asset-v1-70040dd83548ebe9db3bc9797c050f9e331241f6289c246b0d2a0e3c0c3e80a0|Local policy concern (fail); observed_primitive_quantum_vulnerable|
|asset-v1-2ba7a4faa481ace59786bd0dfdadb51b2cca75c2fb70bacee8b68c5cae66a0ad|Not applicable (not_applicable); not_a_primitive_policy_target|
|asset-v1-f39ef111ca6f99ac9782de150d5ce94283f19606058d9bfac352f72f6ee5644d|Not applicable (not_applicable); not_a_primitive_policy_target|
|asset-v1-a618015884f9f0a565c84138597bb06f479b248184d44b26df3aa9fb8c4d9eb2|Not applicable (not_applicable); not_a_primitive_policy_target|
|asset-v1-a09c4aa4c8de1a99cfa5e9945b9d7c393d1742372db177091b9b6f1c597719d4|Not applicable (not_applicable); not_a_primitive_policy_target|
|asset-v1-67a8ff79c45cf991c06e2b3ef4fb50b13f2f8a96e3f6303713a87231d99c0081|Not applicable (not_applicable); not_a_primitive_policy_target|
|asset-v1-b01f775548d695169c7de18f816a8d475c74863f0d1b638f1561da027eaccbbc|Not applicable (not_applicable); not_a_primitive_policy_target|
|asset-v1-fbdd489c4e4900c07ff6e6a00bebd370f7cfc35cfbd4bcfcc53843f76cd7c722|Not applicable (not_applicable); not_a_primitive_policy_target|
