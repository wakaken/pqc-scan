# Task 099 expanded middleware execution plan

Status: **planned**, 2026-12-07. Scope revision explicitly requested by the user:
add Apache HTTP Server, HAProxy and Envoy examples verified through actual communication.
This document plans execution; it does not implement/admit a recipe, prepare an image,
run a server or establish support in a user's installation. No commit/publication is selected.

## Scope and acceptance authority

[task.yaml](task.yaml) retains original C11/C12 acceptance and adds C13-C15.
[Requirements](../../docs/user/roadmap/v6.1/REQUIREMENTS.md),
[design](../../docs/user/roadmap/v6.1/REMEDIATION-DESIGN.md) and
[migration policy](../../docs/user/roadmap/v6.1/MIGRATION-POLICY.md) apply to every family.
Task 099 now owns five families/eight mandatory role subcases; the integrated floor
is fifteen families/twenty-one language/role subcases. 102 independently reconciles
final applicable component evidence; it cannot replace a missing 099 execution.

| Clause | Required subcase | Dedicated communication and configuration scope |
| --- | --- | --- |
| C11 nginx | `nginx-tls` | Keep frozen nginx 1.28.1/OpenSSL 3.5.4 premises; effective HTTP server TLS configuration, trusted dedicated client and actual request/response. |
| C12 OpenSSH | `openssh-client` | Keep frozen portable 10.0p2 edition; load a dedicated client configuration and connect to a dedicated trusted server; verify host identity, negotiated KEX and fixed application/session output. |
| C12 OpenSSH | `openssh-server` | Load a dedicated server configuration and exercise it with a trusted dedicated client; verify effective server KEX and fixed session output independently of the client subcase. |
| C13 Apache HTTP Server | `apache-server` | Freeze exact httpd/mod_ssl/linked TLS build; verify effective server/virtual-host configuration, dedicated authenticated client and actual HTTP response. Reverse-proxy/upstream TLS is not covered by this server example. |
| C14 HAProxy | `haproxy-frontend` | Freeze exact distribution/build/TLS backend; load frontend/bind configuration and defaults/overrides; verify the client-to-proxy TLS leg and application response with a dedicated backend. |
| C14 HAProxy | `haproxy-backend` | Independently configure backend/server TLS, dedicated origin CA and DNS identity checks; verify proxy-to-origin negotiation and end-to-end application response. |
| C15 Envoy | `envoy-downstream` | Freeze exact Envoy distribution/build and actual TLS implementation revision; validate/load downstream transport socket and prove authenticated client-to-proxy negotiation/application response. |
| C15 Envoy | `envoy-upstream` | Independently validate/load upstream transport socket, trusted CA and explicit DNS identity verification; prove proxy-to-origin negotiation and end-to-end response. |

For proxy tests, record each TLS leg separately. Keep the other leg fixed while
varying the tested leg; a successful frontend/downstream handshake does not prove
backend/upstream support. TLS passthrough does not satisfy TLS termination/origination
acceptance. Hybrid key exchange is not PQC certificate or SSH host-key authentication.

## 1. Freeze exact sources and environments before implementation

Reuse [task 091 API matrix](../091/API-MATRIX.md),
[verification protocol](../091/VERIFICATION-PROTOCOL.md) and their machine-readable
pins for C11/C12 only while actual hashes, loaded binaries and environments match.
Do not overwrite completed 091 records or infer new-family support from 098 OpenSSL runs.

Create an additive task 099-owned API/environment matrix, source index and fixture
contracts for C13-C15. New exact releases are **not yet selected or verified**.
Before writing an adoptable example, record:

- Exact product release/distribution, platform, compiler/build flags/modules, linked
  or bundled TLS implementation and its version/revision, provider/build/FIPS premises
  where relevant; image digest or reproducible artifact hashes and dependency lock.
- Official English source edition, section/symbol and retained content hash for each
  configuration directive/API, validation command and negotiation observation actually used.
  Moving `current`/`latest` links below are discovery starting points, not pinned evidence.
- Source and target group/KEX names, intended protocol and role, actual support
  boundaries, effective configuration precedence and complete fixed commands/inputs.
- Exact source occurrence, configuration context/role and scoped declarations needed
  to select the recipe. A sibling package, global runtime hint, installed OS OpenSSL
  command or declaration alone cannot establish the loaded backend or method.
- Available local immutable environments and estimated additional peak/retained size.
  Follow storage policy before downloads/builds; keep the 5GiB reserve and default 100MiB
  report/log allowance unless a necessary larger budget is explained first. Reuse compatible
  caches sequentially; isolate incompatible configurations/concurrent writers.

Official discovery starting points reviewed for this plan:
[Apache mod_ssl](https://httpd.apache.org/docs/current/mod/mod_ssl.html#sslopensslconfcmd),
[HAProxy configuration manual](https://www.haproxy.com/documentation/haproxy-configuration-manual/new//latest/),
[Envoy TLS overview](https://www.envoyproxy.io/docs/envoy/latest/intro/arch_overview/security/ssl.html),
[Envoy TLS parameters](https://www.envoyproxy.io/docs/envoy/latest/api-v3/extensions/transport_sockets/tls/v3/common.proto.html).
Choose Community/Enterprise and Envoy distribution explicitly rather than borrowing
settings across editions. Do not transfer OpenSSL group syntax/provider assumptions
to another TLS implementation. Independently assess exact factual claims, command
ownership and test adequacy; environment/API preflight alone is not recipe admission.

If no reproducible supported environment exists for a mandatory family, record the
concrete blocker and keep 099 unfinished. Do not silently remove a family, substitute
another proxy or represent a strategy-only response as its working example.

## 2. Build reviewed owned Before/After fixtures and trusted peers

For each of eight subcases, keep the product/configuration family and role. Provide
complete loadable Before/After configurations and a fixed provisioning harness,
including modules/listeners/routes/origins, CA/certificate/host-key provisioning and
trust transfer, initialization, required environment and shutdown. Pin fixed application
response/session output; an accepted socket alone is insufficient.

Use ephemeral keys in isolated temporary storage, authenticated trust provisioning
and no private key/session-secret output. Keep certificate-chain and DNS identity
verification enabled on every TLS client, including proxy upstream clients. Preserve
SSH host-key checking and dedicated user authentication. Never use verification bypasses
to make a test pass. A configured server name/SNI alone is not an identity check.

The harness runs only allowlisted fixed commands and reviewed owned fixtures.
Never execute scanned files, obtain their dependencies or execute commands/code
from an external KB. Bound runtime, memory, process count, reads, paths and network
access to the dedicated peers. Secure necessary evidence before retiring only new
run-owned disposable intermediates after processes exit.

## 3. Execute effective configuration, negotiation and rejection cases

| Case | Required observable result |
| --- | --- |
| Classical Before | Actual trusted TLS/SSH communication and fixed application output; prove the intended classical group/KEX. |
| Hybrid After | Actual trusted TLS1.3/SSH communication and fixed output; prove the intended hybrid group/KEX for the tested role. |
| Effective configuration | Parse/validate and load the exact fixture; prove relevant virtual-host/listener/transport-socket/default/override/role selection. A successful syntax check is not connection proof. |
| No common group/KEX | Restrict the dedicated peer to a disjoint supported choice; connection rejects with a separately attributed negotiation failure. |
| Invalid/unsupported setting | Unknown name, unsupported group/obsolete identifier or unsupported directive is rejected at the appropriate configuration/runtime boundary. Distinguish these failures. |
| Wrong trust/identity | Wrong CA and hostname reject separately for each TLS client; wrong SSH host key and unauthorized client/session reject where applicable. |
| Unsupported environment | Actual unavailable backend/build/module/setting controls reject; distinguish real edition comparisons from explicitly labeled injected branch controls. No skip counts as positive success. |
| Role/precedence mistake | Wrong role, wrong context and overriding/default configuration cannot produce a false claim for the intended role or route. |
| Partial/unknown context | Ambiguous includes/templates, missing/conflicting declarations, truncated/excluded input or unsupported configuration remains honest unknown/strategy; do not infer safety or installed support. |

Prove negotiated group/KEX with a documented safe observation. If no public getter
exists, restrict the peer to exactly one supported group with no classical alternative
and bind that peer configuration plus successful authenticated protocol/application
exchange. Record requested/allowed/actually negotiated choices separately. For proxy
chains, independently bind the evidence to each TLS leg. A setting, offer, compile,
startup or skipped check cannot substitute for negotiation.

Retain exact fixture/display/environment/dependency hashes, commands, expected and
actual exits, assertions, loaded executable identities before/after, peer observations
and necessary nonsecret raw logs. Preserve failed attempts with their disposition.

## 4. Add source-bound guidance and independently admit paired EN/JA examples

Add concrete source/context binding only for existing trusted findings and recognized
configuration roles. Inspect whether current descriptors provide sufficient context;
any necessary executable change needs final-source verification and independent
correctness/test-adequacy assessment. Reuse bounded parsed facts; never re-resolve
an occurrence through shared detection fuel just to choose guidance. Preserve
existing detections, inspection states, IDs/order, masking, APIs/formats and limits.

Create operation-specific Capability/Source references and paired EN/JA messages
only after the exact fixture passes meaningful communication/rejection tests and
independent factual admission. Bind the whole displayed Before/After to executed
fixture bytes or an explicitly mapped complete excerpt; never use fictitious helpers.
Explain required upgrades, backend/build/module and peer conditions while keeping
current declarations distinct from the proposed verified target. Known false or
conflicting conditions suppress concrete examples; unknown deployment conditions
may yield conditional only for a proven working recipe. Keep honest fallback guidance
for Kubernetes/Terraform/Helm and unsupported/ambiguous contexts.

## 5. Validate final integration and record completion

- Cover exact/below/at/above supported boundaries, missing/unresolved/conflicting
  declarations, wrong product/library/purpose/configuration/role, comments, sibling
  projects and explicit override precedence; preserve negative selection and finite
  resource/path/symlink behavior. Exercise fixed low-budget controls and inspect
  shared-fuel call paths so new guidance cannot change legacy detection/status.
- Validate knowledge schema/references/manifests, `kb validate --publishable`, semantic
  diff and EN/JA parity. Preserve all old records unless an explicit reviewed change
  is required; do not silently broaden capability ranges. Check old/new KB and engine
  capability compatibility as affected.
- Follow [verification policy](../../docs/agent/VERIFICATION.md) with the fixed Rust
  toolchain, applicable workspace tests/format/Clippy/builds and optional TLS/SSH/KEX
  configurations. Bind actual driven binaries/inputs/rules/KB and source/dirty state.
  The historical original-root task_ids failure remains distinct from approved
  selected-source full-suite results; do not delete/fabricate historical task files.
- Drive actual CLI exports and compare detection/risk/assurance, finding/asset IDs,
  ordering, CBOM/inventory, reference integrity and secret/injection controls. Verify
  whole displayed configurations and intended role/version routes across formats.
- Perform required actual EN/JA browser/viewport/keyboard/manual-copy/offline-loaded
  acceptance under [report policy](../../docs/agent/REPORTS.md). Preserve the current
  report UI and095 rollback; this plan does not restart the rejected UI redesign.
- Obtain independent implementation-correctness and test-adequacy assessment on the
  final integrated source and evidence. Record original-criterion mapping, source-bound
  results and blockers in 099; only mark done when C11-C15 and all eight subcases pass,
  followed by final record reconciliation. 102 must include the added C13-C15 evidence.

All original C11/C12 criteria and historical 091-098 evidence remain binding and retained.
Planning changes do not authorize work on100+ or release/push/merge/publication.
