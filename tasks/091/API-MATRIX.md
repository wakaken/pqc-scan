# Task091: real API, version and environment freeze

[Verification protocol](VERIFICATION-PROTOCOL.md) · [Results](RESULTS.md) · [English requirements](../../docs/user/roadmap/v6.1/REQUIREMENTS.md) · [English design](../../docs/user/roadmap/v6.1/REMEDIATION-DESIGN.md)

## Authority and scope

Frozen on 2026-12-06 against develop `6f993143747397ae0b39c649c007e07e2b7b0fb6`. Only task091 is selected in this session. Implementation references are English. pstack and superpowers are not used. Do not start task092 in this session; use the handoff skill and another session when proceeding.

This freezes RG01/RG13/RG14 prerequisites, not C01-C12 implementation or recipe admission. All twelve families and sixteen required language/role subcases have dedicated content-addressed linux/arm64 environments and successful bounded API preflight. No before/after report example has been adopted. Full reference-fixture, negative/compatibility, selection and report acceptance remains owned by tasks095-099.

Machine-readable authority: [api-matrix.json](evidence/20261206-api-freeze-01/api-matrix.json). Exact editions, URIs, SHA-256, retained paths and 1-based symbol/section locators: [source-index.json](evidence/20261206-api-freeze-01/source-index.json). Independent KB admission is reused only for unchanged retained records; newly captured sources and reserved IDs are not new verified production KB records.

[Fixture contracts](evidence/20261206-api-freeze-01/fixture-contracts.json) bind the sixteen future subcases to their actual preflight receipts and immutable environments. Source-index paths are repository-root-relative unless absolute; receipt and index filenames inside api-matrix.json are relative to this evidence directory. Temporary artifact cache paths are absolute.

## Twelve frozen targets

| Clause | Family | Exact target and premises | Owner | Required subcases |
| --- | --- | --- | --- | --- |
| C01 | Java JCA | runtime=Eclipse Temurin; version=24.0.2+12; numeric_version=24.0.2; provider=SUN | [095](../095/task.yaml) | java-jca |
| C02 | Java Bouncy Castle | runtime=Eclipse Temurin 24.0.2+12; library=bcprov-jdk18on; version=1.85; numeric_version=1.85.0; provider=BC | [095](../095/task.yaml) | java-bc |
| C03 | Node crypto | runtime=Node.js; version=25.9.0; backend=OpenSSL 3.5.5; typescript=5.9.3; node_types=25.0.0 | [095](../095/task.yaml) | node-crypto-js, node-crypto-ts |
| C04 | Node WebCrypto | runtime=Node.js; version=25.9.0; backend=OpenSSL 3.5.5; typescript=5.9.3; node_types=25.0.0 | [095](../095/task.yaml) | node-webcrypto-js, node-webcrypto-ts |
| C05 | Go crypto/tls | runtime=Go; version=1.24.0; tls=1.3; implementation=Go standard library | [096](../096/task.yaml) | go-tls |
| C06 | Rust rustls | runtime=Rust 1.93.1; library=rustls 0.23.27; provider=aws-lc-rs 1.13.0; aws_lc_sys=0.28.2; features=aws_lc_rs, prefer-post-quantum, std, tls12; fips=disabled | [096](../096/task.yaml) | rustls-tls |
| C07 | Python cryptography | runtime=Python 3.12.12; library=cryptography 48.0.0; backend=OpenSSL 4.0.0; cffi=2.0.0; pycparser=2.23 | [097](../097/task.yaml) | pyca-mldsa |
| C08 | C# .NET | sdk=10.0.100; runtime=10.0.0; os=Alpine 3.22.2 linux/arm64; backend=OpenSSL libcrypto3 3.5.4-r0 | [097](../097/task.yaml) | dotnet-mldsa |
| C09 | C/C++ OpenSSL | compiler=Debian GCC/G++ 14.2.0; library=OpenSSL 3.5.4; provider=default; tls=1.3 | [098](../098/task.yaml) | openssl-c, openssl-cxx |
| C10 | Ruby OpenSSL | runtime=Ruby 3.4.7; library=openssl gem 4.0.0; backend=OpenSSL 3.5.4 | [098](../098/task.yaml) | ruby-tls |
| C11 | nginx TLS configuration | binary=nginx 1.28.1; os=Debian 13; backend=OpenSSL 3.5.4 | [099](../099/task.yaml) | nginx-tls |
| C12 | OpenSSH client/server configuration | release=OpenSSH portable 10.0p2; backend=OpenSSL 3.5.4; base=Debian 13; install_prefix=/opt/task091/openssh | [099](../099/task.yaml) | openssh-client, openssh-server |

## Content-addressed environments

Registry platform digests below were resolved and inspected as linux/arm64. Locally prepared image IDs are immutable Docker content IDs on this host, not published images. Retain them for later sessions; if unavailable, reconstruct them from the frozen base/artifacts/lock and rerun affected preflight instead of changing versions silently. No project root, credentials or private inputs were mounted. BC uses only its verified jar, mounted read-only from the task-owned OS temporary cache.

Dependency locks: [Rust](evidence/20261206-api-freeze-01/rustls-preflight.Cargo.lock), [Node](evidence/20261206-api-freeze-01/node-preflight.package-lock.json), [Python wheel report](evidence/20261206-api-freeze-01/pyca48-pip-report.json). Publisher checksums, artifacts and temporary paths: [dedicated-artifacts.json](evidence/20261206-api-freeze-01/dedicated-artifacts.json). Commands and image preparation are retained in the preflight receipts.

| Clause | Frozen reference |
| --- | --- |
| C01 | `library/eclipse-temurin@sha256:17d462a07d699a28ebe022c8ff0cff296e14116e6b583ab5c2423b21e35c4a32` |
| C02 | `library/eclipse-temurin@sha256:17d462a07d699a28ebe022c8ff0cff296e14116e6b583ab5c2423b21e35c4a32` |
| C03 | `sha256:234b2cd925508f5011545b63389bd4e2952b1ba4c5753bf4bda79650600f09c9` |
| C04 | `sha256:234b2cd925508f5011545b63389bd4e2952b1ba4c5753bf4bda79650600f09c9` |
| C05 | `library/golang@sha256:5c88f55fef728fd89659bc38ec611b43cc2e8447fa0457ba854002eb95c487b7` |
| C06 | `sha256:12d04ee9e5af5923299dba58fd7a3844235ecd8dad9c71abc96377ae9089c1b6` |
| C07 | `sha256:35ce61e64e1d62eef8a392860521901d1bd5c84b9d9cebe25e72ede1eaca0b3d` |
| C08 | `mcr.microsoft.com/dotnet/sdk@sha256:1c9afeabb5a1f5456a722ba5d3df679a8330958627b9e57400796fc3054e745b` |
| C09 | `library/ruby@sha256:edf1f6e936dc8b8c82ae06dee6ff9e473867eed1768a3b9650dba9a25863242a` |
| C10 | `sha256:9b9dfd8a7d83b2c79deda2da35964737fb378820f8775ecf92563041ee832e9f` |
| C11 | `library/nginx@sha256:461d2bbc6118cd63b963712017a7b709c69af54803c4579f764157c8b053873c` |
| C12 | `sha256:0b216227954761650ae609a4575102eafd88cf5f9eb1bbdde497c6599a131f43` |

The generated Rust lock resolves aws-lc-sys 0.28.2 and rustls-webpki 0.103.3, not the versions in the upstream workspace lock. Use this lock with `--locked`. Python 48.0.0 uses its wheel's OpenSSL 4.0.0, not system libssl; that does not broaden the native OpenSSL-3.5 records.

## API contracts and operation references

These are real API names, not complete remediation examples. Raw preflight receipts retain commands, source/stdin hashes, exits and nonsecret outputs. No private key or signature values were printed. Full version/provider/backend/build conditions for existing capabilities are copied verbatim in api-matrix.json; an upper bound is not automatically a deprecation date.

### C01 — Java JCA

- API: `KeyPairGenerator.getInstance("ML-DSA-65", "SUN")`; `KeyPairGenerator.generateKeyPair()`; `Signature.getInstance("ML-DSA-65", "SUN")`; `Signature.initSign/update/sign and initVerify/update/verify`.
- Existing operation-specific capabilities: `cap:openjdk24-ml-dsa-65-generate-keypair`, `cap:openjdk24-ml-dsa-65-sign`, `cap:openjdk24-ml-dsa-65-verify`.
- Sources and exact locators: `src:history-jep497`, `new:jdk24-standard-names`, `new:jdk24-provider` in source-index.json.
- Bounded preflight: [java-bc-api-feasibility.json](evidence/20261206-api-freeze-01/java-bc-api-feasibility.json).
- Provider is SUN in this image; not a claim about every JDK distribution or provider.
- Provision a new ML-DSA key pair; never reuse RSA private keys.

### C02 — Java Bouncy Castle

- API: `Security.addProvider(new BouncyCastleProvider())`; `KeyPairGenerator.getInstance("ML-DSA-65", "BC")`; `Signature.getInstance("ML-DSA-65", "BC")`; `Signature.initSign/update/sign and initVerify/update/verify`.
- Existing operation-specific capabilities: `cap:bcjava185-ml-dsa-65-generate-keypair`, `cap:bcjava185-ml-dsa-65-sign`, `cap:bcjava185-ml-dsa-65-verify`.
- Sources and exact locators: `src:library-history-bcjava185-mldsa`, `src:library-history-bcjava185-provider` in source-index.json.
- Bounded preflight: [java-bc-api-feasibility.json](evidence/20261206-api-freeze-01/java-bc-api-feasibility.json).
- Use the checksum-pinned BC jar from dedicated-artifacts.json.
- BC general provider is not BCPQC or BCFIPS; do not substitute providers.

### C03 — Node crypto

- API: `generateKeyPairSync('ml-dsa-65')`; `sign(null, data, privateKey)`; `verify(null, data, publicKey, signature)`.
- Existing operation-specific capabilities: `cap:node-keygen-ml-dsa-65`.
- Reserved new IDs, **not present or admitted in the KB**: `cap:guidance-node259-ml-dsa-65-sign`, `cap:guidance-node259-ml-dsa-65-verify`. Independently source/admit them in the owner task; freeze new claims to the tested exact release unless a wider range is explicitly reviewed.
- Sources and exact locators: `src:node-25.9.0-crypto`, `new:node259-crypto` in source-index.json.
- Bounded preflight: [node-js-ts-api-feasibility03.json](evidence/20261206-api-freeze-01/node-js-ts-api-feasibility03.json).
- Signing algorithm must be null/undefined for ML-DSA; do not invent SHA256withML-DSA.
- No JWT/JOSE migration or browser-runtime claim follows.

### C04 — Node WebCrypto

- API: `webcrypto.subtle.generateKey({name:'ML-DSA-65'}, false, ['sign','verify'])`; `webcrypto.subtle.sign('ML-DSA-65', privateKey, data)`; `webcrypto.subtle.verify('ML-DSA-65', publicKey, signature, data)`.
- Existing operation-specific capabilities: `cap:node-webcrypto-keygen-ml-dsa-65`.
- Reserved new IDs, **not present or admitted in the KB**: `cap:guidance-node-webcrypto259-ml-dsa-65-sign`, `cap:guidance-node-webcrypto259-ml-dsa-65-verify`. Independently source/admit them in the owner task; freeze new claims to the tested exact release unless a wider range is explicitly reviewed.
- Sources and exact locators: `src:history-node25.9.0-webcrypto`, `new:node259-webcrypto` in source-index.json.
- Bounded preflight: [node-js-ts-api-feasibility03.json](evidence/20261206-api-freeze-01/node-js-ts-api-feasibility03.json).
- Node emits an ExperimentalWarning for this algorithm; preserve the stability qualification.
- @types/node 25.0.0 lacks the ML-DSA key-pair overload; use the tested, fully defined runtime type guard rather than unchecked invented APIs.
- This is the Node webcrypto import, not browser support or JWT interoperability.

### C05 — Go crypto/tls

- API: `tls.Config.MinVersion`; `tls.Config.CurvePreferences`; `tls.X25519MLKEM768`; `tls.X25519`; `tls.Conn.ConnectionState().Version`.
- Existing operation-specific capabilities: `cap:go124-tls-x25519mlkem768-default-offer`.
- Reserved new IDs, **not present or admitted in the KB**: `cap:guidance-go124-explicit-hybrid-group-configuration`. Independently source/admit them in the owner task; freeze new claims to the tested exact release unless a wider range is explicitly reviewed.
- Sources and exact locators: `new:go124-release`, `new:go124-tls-api` in source-index.json.
- Bounded preflight: [go-tls-api-feasibility.json](evidence/20261206-api-freeze-01/go-tls-api-feasibility.json).
- Go 1.24 has no public ConnectionState.CurveID; do not invent that observation API.
- Use a trusted peer permitting only X25519MLKEM768 plus TLS 1.3 to prove the group; label fallback separately.

### C06 — Rust rustls

- API: `rustls::crypto::aws_lc_rs::default_provider()`; `CryptoProvider.kx_groups`; `rustls::NamedGroup::X25519MLKEM768`; `ClientConfig::builder_with_provider`; `CommonState::negotiated_key_exchange_group()`.
- Existing operation-specific capabilities: `cap:rustls27-hybrid-offer`, `cap:rustls27-hybrid-preferred`.
- Sources and exact locators: `src:library-history-rustls27-cargo`, `src:library-history-rustls27-provider`, `new:rustls027-common-state`, `new:rustls027-root-cargo` in source-index.json.
- Bounded preflight: [rustls-api-feasibility.json](evidence/20261206-api-freeze-01/rustls-api-feasibility.json).
- Freeze the generated Cargo.lock; do not substitute the upstream workspace lock or assume transitive versions.
- Provider availability and default preference differ; no FIPS claim or negotiation from mere dependency presence.

### C07 — Python cryptography

- API: `MLDSA65PrivateKey.generate()`; `private_key.sign(data)`; `private_key.public_key().verify(signature, data)`; `cryptography.exceptions.InvalidSignature`.
- Existing operation-specific capabilities: `cap:pyca48-openssl-ml-dsa-65-generate-keypair`, `cap:pyca48-openssl-ml-dsa-65-sign`, `cap:pyca48-openssl-ml-dsa-65-verify`.
- Sources and exact locators: `src:history-pyca48-changelog`, `src:pyca48-mldsa-docs` in source-index.json.
- Bounded preflight: [dedicated-api-preflights.json](evidence/20261206-api-freeze-01/dedicated-api-preflights.json), [pyca-ruby-api-feasibility.json](evidence/20261206-api-freeze-01/pyca-ruby-api-feasibility.json).
- Wheel backend is observed OpenSSL 4.0.0, not the system OpenSSL; retain exact pip artifact hashes.
- This does not extend the separate OpenSSL-3.5 native API records to OpenSSL 4.

### C08 — C# .NET

- API: `MLDsa.IsSupported`; `MLDsa.GenerateKey(MLDsaAlgorithm.MLDsa65)`; `MLDsa.SignData(byte[])`; `MLDsa.VerifyData(byte[], byte[])`; `MLDsa.ExportSubjectPublicKeyInfo()`; `MLDsa.ImportSubjectPublicKeyInfo(byte[])`.
- Existing operation-specific capabilities: `cap:dotnet10-ml-dsa-65-generate-keypair`, `cap:dotnet10-ml-dsa-65-sign`, `cap:dotnet10-ml-dsa-65-verify`.
- Reserved new IDs, **not present or admitted in the KB**: `cap:guidance-dotnet100-spki-public-export`, `cap:guidance-dotnet100-spki-public-import`. Independently source/admit them in the owner task; freeze new claims to the tested exact release unless a wider range is explicitly reviewed.
- Sources and exact locators: `src:dotnet10-mldsa`, `src:dotnet10-mldsaalgorithm`, `src:library-history-dotnet-platform-doc`, `new:dotnet100-api` in source-index.json.
- Bounded preflight: [dotnet-api-feasibility.json](evidence/20261206-api-freeze-01/dotnet-api-feasibility.json), [dotnet-native-backend.json](evidence/20261206-api-freeze-01/dotnet-native-backend.json).
- The default Ubuntu SDK image has OpenSSL 3.0 and is rejected; the selected Alpine image has 3.5.4 and executes the APIs.
- SPKI import/export has Experimental SYSLIB5006 annotations in this exact source; disclose the qualification, do not promise a stable protocol or hide it in user guidance.
- IsSupported false or a skipped operation is not positive evidence.

### C09 — C/C++ OpenSSL

- API: `SSL_CTX_new(TLS_client_method())`; `SSL_CTX_set_min_proto_version`; `SSL_CTX_set1_groups_list`; `SSL_get0_group_name`.
- Existing operation-specific capabilities: None for this exact operation/configuration; do not invent an admitted record.
- Reserved new IDs, **not present or admitted in the KB**: `cap:guidance-openssl354-configure-hybrid-tls-groups`, `cap:guidance-openssl354-report-negotiated-group`. Independently source/admit them in the owner task; freeze new claims to the tested exact release unless a wider range is explicitly reviewed.
- Sources and exact locators: `new:openssl35-groups`, `new:openssl35-sslconf` in source-index.json.
- Bounded preflight: [native-c-cxx-api-feasibility.json](evidence/20261206-api-freeze-01/native-c-cxx-api-feasibility.json).
- Compile and execute both C and C++; require set-groups return 1 and reject invalid groups.
- API acceptance alone is not a TLS handshake or PQ certificate/authentication claim.

### C10 — Ruby OpenSSL

- API: `OpenSSL::SSL::SSLContext#groups=`; `OpenSSL::SSL::SSLSocket#group`; `OpenSSL::SSL::VERIFY_PEER`; `OpenSSL::SSL::SSLContext#verify_hostname=`.
- Existing operation-specific capabilities: `cap:ruby-openssl4-configure-groups`.
- Sources and exact locators: `src:library-history-ruby-openssl4-history`, `src:library-history-ruby-openssl4-ssl` in source-index.json.
- Bounded preflight: [dedicated-api-preflights.json](evidence/20261206-api-freeze-01/dedicated-api-preflights.json), [pyca-ruby-api-feasibility.json](evidence/20261206-api-freeze-01/pyca-ruby-api-feasibility.json).
- The base image gem 3.3.0 has no groups=; use the prepared checksum-pinned 4.0.0 environment.
- A backend group alone does not prove the wrapper method; preserve hostname and peer verification.

### C11 — nginx TLS configuration

- API: `ssl_protocols`; `ssl_conf_command Groups`; `nginx -t`; `nginx -V`.
- Existing operation-specific capabilities: None for this exact operation/configuration; do not invent an admitted record.
- Reserved new IDs, **not present or admitted in the KB**: `cap:guidance-nginx1281-openssl354-sslconf-groups`. Independently source/admit them in the owner task; freeze new claims to the tested exact release unless a wider range is explicitly reviewed.
- Sources and exact locators: `new:nginx1281-ssl-module`, `new:nginx-ssl-doc`, `new:openssl35-sslconf` in source-index.json.
- Bounded preflight: [nginx-env-api-feasibility.json](evidence/20261206-api-freeze-01/nginx-env-api-feasibility.json).
- The attempted 1.28.0-alpine3.22 tag does not exist and is not selected.
- Use an actual http/server SSL context; account for ssl_conf_command inheritance and preserve certificate validation.

### C12 — OpenSSH client/server configuration

- API: `KexAlgorithms mlkem768x25519-sha256`; `ssh -G -F <owned-client-config>`; `sshd -t/-T -f <owned-server-config>`; `ssh -Q kex`.
- Existing operation-specific capabilities: None for this exact operation/configuration; do not invent an admitted record.
- Reserved new IDs, **not present or admitted in the KB**: `cap:guidance-openssh100p2-client-hybrid-kex`, `cap:guidance-openssh100p2-server-hybrid-kex`. Independently source/admit them in the owner task; freeze new claims to the tested exact release unless a wider range is explicitly reviewed.
- Sources and exact locators: `new:openssh100-release`, `new:openssh100p2-client`, `new:openssh100p2-server`, `new:openssh100p2-defaults` in source-index.json.
- Bounded preflight: [openssh-build-preflight.json](evidence/20261206-api-freeze-01/openssh-build-preflight.json), [openssh-full-environment.json](evidence/20261206-api-freeze-01/openssh-full-environment.json), [openssh-source-correspondence.json](evidence/20261206-api-freeze-01/openssh-source-correspondence.json).
- Release artifact is 10.0p2 although its archive root says openssh-10.0p1; version.h, checksums and built banners agree on p2.
- Do not derive the actual portable revision from the Debian package string alone or strip p2 into an unrelated semver.
- Use installed sshd-session and ssh-keygen helpers; install-nokeys generated no host private keys.
- Keep StrictHostKeyChecking and exact owned known_hosts trust; key exchange is not host-key signature migration.

## Version, stability and observation rules

- Preserve full release strings, package editions, provider/backend versions and digests separately. OpenSSH 10.0p2 is an exact release qualifier, not guessed semver. Its official archive retains a p1 directory; the version header, publisher checksum and executed client/server banners prove p2. Do not infer the portable revision solely from a distro package name.
- Node crypto requires null/undefined digest selection for ML-DSA. Node WebCrypto is a Node extension with an observed ExperimentalWarning, not browser support or JWT/JOSE interoperability. The tested TypeScript guard is fully defined and runtime-checked; the earlier failed narrowing/conversion attempts are not passing fixtures.
- Go 1.24 has no public ConnectionState.CurveID. Use an authenticated TLS1.3 peer allowing only X25519MLKEM768 and no alternative group for positive proof; do not access testingOnlyCurveID or invent an API. Full Rust/native/Ruby fixtures may use their documented negotiated-group getters.
- .NET 10 SPKI import/export carries Experimental SYSLIB5006 annotations in the exact source. The bounded probe acknowledges that diagnostic; future guidance must disclose the encoding/API qualification instead of promising a stable interoperable certificate/JWT protocol. IsSupported=false or a skipped operation is not a successful positive test.
- Hybrid TLS/SSH key agreement and certificate/host-key authentication are distinct. Preserve peer/hostname/host-key trust. A setter, configured string, offered group or build result is not negotiation proof.

## Failed-candidate dispositions

Keep all failures: nonexistent image tags, the default .NET/OpenSSL-3.0 image, the Ruby base gem without groups=, JShell syntax errors despite exit zero, two TypeScript typing failures and the unavailable aggregate OpenSSH checksum URL. They are not successes. Selected replacements have explicit successful receipts. OpenSSH uses the checksum from its captured official release announcement, not the nonexistent aggregate URL.

No production KB, rule, schema, Cargo or scanner code was changed. Reserved IDs have no engine effect until admitted. The twelve-family floor is unchanged; no reference example is declared verified. The protocol freezes sixteen owned fixture subcases, meaningful negatives, displayed-code binding and before/after measurements.
