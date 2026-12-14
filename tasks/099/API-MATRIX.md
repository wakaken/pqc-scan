# Task099 additive environment and API freeze

This task-owned freeze supplements, and does not modify, task091. It is a
preflight contract, not recipe admission. Immutable image identities and actual
environment observations are in [environments.json](evidence/20261207-middleware-01/environments.json)
and the corresponding `*-environment1.json` receipts. Platform is linux/arm64.

| Family / required role | Exact environment | Setting and observation |
| --- | --- | --- |
| C11 nginx TLS | task091 nginx 1.28.1 / OpenSSL 3.5.4 | `ssl_protocols TLSv1.3`, `ssl_conf_command Groups`; `nginx -t/-T`, authenticated OpenSSL single-group client and HTTP body |
| C12 SSH client | task091 portable 10.0p2 / OpenSSL 3.5.4 | client `KexAlgorithms`, `ssh -G/-F`, authenticated session and negotiated KEX log |
| C12 SSH server | same installed task091 environment, including session helpers | server `KexAlgorithms`, `sshd -t/-T/-f`, independently varied server and session output |
| C13 Apache server | official httpd 2.4.66 trixie, mod_ssl / linked OpenSSL 3.5.5 | server/virtual-host `SSLOpenSSLConfCmd Groups`, TLS1.3; `httpd -t/-M`, authenticated single-group peer and HTTP body |
| C14 HAProxy frontend | Community 3.2.6-81568b2, USE_OPENSSL / linked OpenSSL 3.5.1 | `ssl-default-bind-curves`, bind `curves`; `haproxy -c/-f`, single-group client, `ssl_fc_curve` and HTTP body |
| C14 HAProxy backend | same image, independent client TLS role | `ssl-default-server-curves`, server `curves`, `verify required ca-file`, `verifyhost`; single-group origin, HTTP body, `ssl_bc_curve` |
| C15 Envoy downstream | official non-FIPS 1.36.4, commit bad8280de85c25b147a90c1d9b8a8c67a13e7134, bundled BoringSSL 0.20250514.0 | DownstreamTlsContext, common_tls_context.tls_params.ecdh_curves; min/max TLSv1_3; validate/load, single-group trusted client and HTTP body |
| C15 Envoy upstream | same image, independent client TLS role | UpstreamTlsContext with trusted_ca and DNS SAN exact matcher, explicit SNI; min/max TLSv1_3; single-group origin and HTTP body |

Classical Before uses X25519 / curve25519-sha256. Hybrid After uses
X25519MLKEM768 / mlkem768x25519-sha256. No classical alternative is permitted
on the peer when proving the hybrid result. TLS certificate/hostname and SSH
host-key/user authentication remain enabled. Hybrid KEX is not PQC authentication.
For proxies keep the other leg fixed and collect separate per-leg evidence.

HAProxy 3.2.6 `verify required` verifies the certificate name against the SNI
expression when SNI is supplied. `verifyhost` supplies the fallback identity only
when SNI is absent. Wrong-SNI and no-SNI/wrong-verifyhost controls must reject;
correct-SNI/wrong-verifyhost is an expected successful precedence control. Keep
this product-specific behavior distinct from Envoy's explicit DNS SAN matcher.

## Exact primary sources

[Source index](evidence/20261207-middleware-01/source-index.json) hashes retained
publisher bytes under `primary-sources/`. Fetch receipts preserve unsuccessful
attempts. Apache sources use the 2.4.66 tag. HAProxy raw GitHub retrieval failed;
the official 3.2.6 archive was verified against independently obtained publisher
SHA256 `ad630b6b0b73e1d118acce458fec1bf1e7d0e429530f2668ec582f4f8bb78e65`;
only its exact `doc/configuration.txt` and `INSTALL` were retained. HAProxy manual
locators: lines3166/3237 (role defaults), 16607/17652 (curves), 18787/18804
(backend verification), 24070/24502 (negotiated group fetches). OpenSSL
SSL_CONF_cmd sources are pinned separately to 3.5.5 and 3.5.1; task091 supplies
3.5.4. Envoy common.proto, tls.proto, context_impl.cc and dependency manifest
are pinned to v1.36.4; BoringSSL key-share source to 0.20250514.0. Do not reuse
later documentation defaults as claims about these builds.

The Envoy banner identifies commit `bad8280de85c25b147a90c1d9b8a8c67a13e7134`;
the BoringSSL revision above is derived from the v1.36.4 source dependency pin,
not a runtime revision getter. Binary hash, official image provenance, tag/commit
correspondence and dependency source are separate evidence, not interchangeable
observations. The fixture must check the actual bundled backend behavior.

## Execution contract

Only reviewed owned fixtures and fixed runner commands may execute. No scanned
source/dependencies or KB commands are executed. Dedicated peers run in an owned
network-disabled container namespace; a sidecar may join that namespace only.
Private keys live solely in container tmpfs, never evidence or served paths.
Bound CPU, memory, process count and command timeout; remove only owned containers.
Record fixture, runner, executable and image hashes, argv, exits and necessary
nonsecret observations. Preserve failures. Validation/startup alone is not success.

Every role needs Before/After transfer, no-common-group, invalid/unsupported name,
wrong trust/identity, real unavailable-module/backend/setting controls (distinguish
injected branches), and effective role/default/override checks. Unavailable required
cases remain unfinished. Configuration scope/include/template/conflict selection
and report/export/privacy/resource compatibility remain separately required.

## Admission status

No examples or capabilities are admitted by this freeze. Independent factual
review must cover these exact environments and sources before new-family
implementation; independent fixture/correctness/test assessment and successful
communication/rejection evidence must precede production knowledge admission.

The freeze statement above is retained as preflight history. Execution follow-up
uses [source-index-v3](evidence/20261207-middleware-01/source-index-v3.json), which
adds rehashed091 C11/C12 sources, exact OpenSSL3.5.4 and the Envoy bootstrap,
certificate-validation and HTTP-manager APIs used by the strengthened controls.
The original source index is unchanged. [Independent admission2](evidence/20261207-middleware-01/independent-admission2.json)
passes factual/working-fixture/data correspondence for the exact eight roles;
final scanner correctness, integrated verification and task completion remain
separate. See [results](RESULTS.md) for the current execution state.
