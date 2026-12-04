# Explicit TLS and SSH diagnostics

[日本語](PROBING.ja.md) · [README](https://github.com/wakaken/pqc-scan/blob/develop/README.md)

This guide describes the three diagnostic commands in the `network` variant.
The `static` variant has no `probe` command. See [choosing a variant](DISTRIBUTION.md#release-status).

| Goal | Command | What it establishes |
|---|---|---|
| TLS selection and public certificates | [`probe tls`](#tls) | Results of a successfully verified handshake |
| SSH advertised methods | [`probe ssh`](#ssh-offers) | Unauthenticated advertisements; no key exchange |
| Hybrid SSH key exchange | [`probe ssh-kex`](#verified-hybrid-ssh-key-exchange) | Match to a trusted host-key pin and initial exchange using a fixed profile |

Use `probe` only for a host/port the administrator has authorized you to inspect.
It exchanges traffic with the specified endpoint and may be logged there.
Repository `scan` and report generation run locally; source URLs, certificate
SANs and findings do not cause connections to external services.

### Select local knowledge

`probe tls` and `probe ssh` accept `--kb-dir /path/to/reviewed-knowledge`.
The selected immutable KB supplies descriptive group/name classification, SSH
provenance and public certificate attribute interpretation. Missing or draft
knowledge remains unknown or incomplete; it does not borrow bundled facts.
The default uses bundled knowledge. This selection does not add provider-supported
handshakes, change connection authorization, replace trusted CAs or waive host-key
verification. `probe ssh-kex` keeps its fixed implemented profile.

With an explicit `--kb-dir`, the output directory also contains
`scan.knowledge.v1.json`, binding the selected KB, consulted records/sources and
the exact published, redacted report bytes. No rule or assessment policy is
invented for this receipt. Without this option, the existing three probe report
files are unchanged. Offline KB validation does not contact the endpoint;
executing the probe still exchanges the traffic described above.

<a id="install-the-optional-commands"></a>

## Enable the probe commands

The `network` binary includes all three commands. For TLS and SSH offers in a
source installation, enable the following features with `--features`:

```bash
cargo install --locked --path crates/pqc_scan_cli --features probe-tls,probe-ssh
```

Hybrid SSH key exchange uses the [separate feature below](#verified-hybrid-ssh-key-exchange).
For all commands, pass `probe-tls,probe-ssh,probe-ssh-kex` to `--features`.

<a id="tls"></a>

## 1. TLS

Run the command with the hostname and port as shown below.

```bash
pqc-scan probe tls service.example --port 443 --out-dir /path/to/new-tls-report
```

One fresh TLS 1.2/1.3 handshake records the selected version, suite, key-exchange
group, bounded public certificate facts and configured client profile.

### Select a trusted CA

The default uses a fixed local Mozilla root bundle. To replace it with a local public CA:

```bash
pqc-scan probe tls 127.0.0.1 --port 8443 --allow-cidr 127.0.0.1/32 --server-name localhost --ca-file /path/to/public-ca.pem --out-dir /path/to/new-local-tls-report
```

| Item | Behavior or condition |
|---|---|
| `--ca-file` | Replaces the root bundle; public certificate PEM only, up to 16 blocks/256 KiB. No private keys or passwords |
| Certificate validation | Ordinary chain/name/time validation is mandatory. OS trust constraints and revocation checking are not supplied |
| `--server-name` | Selects the verification name. DNS names also provide SNI; IP verification sends no SNI. The pinned destination does not change |
| Certificate collection | Up to 16 certificates/256 KiB; other processing limits may be reached first |
| Operations not performed | Application requests, client credentials, session resumption, 0-RTT and key logging. Client-authentication requests are unsupported |

Verification failures are not shown as verified negotiated results. Failures and
limits mean incomplete inspection, not that the server lacks PQC or is unsafe.
A TLS 1.3 suite alone does not distinguish classical from hybrid key exchange.

<a id="cloud-tls-observations"></a>

### Recorded TLS observations for ten provider websites

On December 4, 2026 (Japan time), v0.6.0's `network` variant inspected the
following official public website endpoints on port 443. These are saved results
from that date, not a new run whenever this guide is read. The default
`default_secure_fresh` client profile and bundled Mozilla roots were used, with
mandatory certificate chain, name and time verification.

| Provider | Website host | TLS | Selected key-exchange group | Successful target mode |
|---|---|---|---|---|
| AWS | `aws.amazon.com` | 1.3 | `X25519MLKEM768` | IPv4 + SNI |
| Microsoft Azure | `azure.microsoft.com` | 1.3 | `X25519` | hostname |
| Google Cloud | `cloud.google.com` | 1.3 | `X25519MLKEM768` | IPv4 + SNI |
| Cloudflare | `www.cloudflare.com` | 1.3 | `X25519MLKEM768` | hostname |
| Oracle Cloud | `www.oracle.com` | 1.3 | `X25519` | hostname |
| IBM Cloud | `www.ibm.com` | 1.3 | `X25519` | hostname |
| Alibaba Cloud | `www.alibabacloud.com` | 1.3 | `X25519MLKEM768` | hostname |
| DigitalOcean | `www.digitalocean.com` | 1.3 | `X25519MLKEM768` | hostname |
| Akamai | `www.akamai.com` | 1.3 | `X25519` | hostname |
| OVHcloud | `www.ovhcloud.com` | 1.2 | `X25519` | hostname |

The accepted set has 12 attempts: eight of the ten hostname attempts succeeded.
AWS and Google Cloud stopped before TCP with `local_resource_limit` because of
the eight-answer DNS ceiling. Supplemental resolution returned 12 and 10 unique
addresses respectively; these counts are from that separate lookup, not the
failed probe output. One observed public IPv4 per site was then supplied with
the original `--server-name`; both supplemental handshakes succeeded. Every
site therefore has a verified successful observation, but the ten hostname
attempts did not all succeed.

The following repeats the recorded hostname command with generalized paths.
Run from an extracted `network` bundle, replacing the output directory. Selecting
`./knowledge` explicitly records the KB receipt. Repeat only with authorization.

```sh
PQC_SCAN_NO_KB_CACHE=1 ./bin/pqc-scan probe tls www.cloudflare.com --port 443 \
  --lang ja --kb-dir ./knowledge --out-dir /path/to/reports/cloudflare-tls
```

For the supplemental form below, first set `PUBLIC_IPV4` to a currently resolved,
authorized public IPv4 for `aws.amazon.com`. This illustrates the recorded method;
it deliberately does not retain an old CDN address as a permanent destination.
The verification name and SNI remain the original hostname.

```sh
PQC_SCAN_NO_KB_CACHE=1 ./bin/pqc-scan probe tls "$PUBLIC_IPV4" --server-name aws.amazon.com \
  --port 443 --lang ja --kb-dir ./knowledge --out-dir /path/to/reports/aws-tls-ipv4
```

Five successful observations selected `X25519MLKEM768`, and five selected
`X25519`. These describe one time, client profile and website/CDN edge, not all
services, regions or tenant workloads of a provider. Classical selection does
not prove absence of hybrid support. Hybrid key exchange does not establish
PQC certificate authentication or completed migration. Revocation was
`not_checked`. No HTTP request, authentication or private-key transmission was
performed, and trust verification was not disabled. Read the native
`probe.tls.v1.json` alongside the human report to distinguish success, failure
and the selected parameters.

<a id="ssh-offers"></a>

## 2. SSH offers

```bash
pqc-scan probe ssh service.example --port 22 --out-dir /path/to/new-ssh-report
```

Identification and KEXINIT are exchanged; all ten ordered remote name lists and
extension markers are recorded. The connection closes before executing key exchange.

| Recorded information | Interpretation |
|---|---|
| Remote methods and banner | Unauthenticated advertisements, not proof of a selected method, verified host key, completed session or server-wide readiness |
| Diagnostic client proposal | Listing an algorithm does not claim that the client implements it |
| Banner version and unknown identifiers | The version is a peer claim; unknown identifiers remain unknown |

No service/userauth/channel requests or `none` authentication are sent. No username,
agent, private key, SSH configuration or system-SSH backend is used.

<a id="verified-hybrid-ssh-key-exchange"></a>

## 3. Verified hybrid SSH key exchange

For source installation, specify `--features probe-ssh-kex` as shown below. Supply one OpenSSH
Ed25519 **public host key** from a trusted administrator or another independent
trusted channel. Do not fetch a key from an untrusted server and treat it as trusted.

```sh
cargo install --locked --path crates/pqc_scan_cli --features probe-ssh-kex
pqc-scan probe ssh-kex service.example --port 22 --host-key-file /path/to/trusted-host.pub --out-dir /path/to/new-ssh-kex-report
```

| Check | Condition |
|---|---|
| Host public key | Pins the explicitly requested endpoint. Up to 4096 bytes, validated before DNS/connections; Unix symlinks and nonregular files are rejected |
| Key exchange | Fixed to `mlkem768x25519-sha256` (ML-KEM768+X25519), without classical-only fallback |
| Host signature | Fixed to `ssh-ed25519`. Verify the exchange signature, match the pin and complete the initial exchange, then disconnect |
| Inputs and operations not used | Private keys, host certificates, known_hosts, ambient SSH configuration/agents. No authentication service request, username, password, `none` authentication, login, channel or remote command |

Unknown or mismatched keys are rejected; failed/partial observations leave verified
selection fields null. Failure or no overlap does not establish server-wide lack
of PQC. Ed25519 authentication is classical, so this does not establish PQ host
signatures or completed migration. The shared conditions below cover the single
attempt, pinned peer, address authorization, time/traffic limits and cancellation.

## Authorization, limits and outputs

### Allowed addresses

| Destination | Condition |
|---|---|
| Public unicast | Allowed by default |
| Internal/loopback/special-purpose unicast | Requires `--allow-cidr` |
| Unspecified, multicast and limited broadcast | Cannot be allowed |

Every DNS answer is checked, including mapped IPv6; mixed denied results fail
closed. The validated socket address is pinned and its actual peer checked.
No proxy, redirect, config expansion, address retry or re-resolution is used.

### Processing limits and cancellation

| Limit | Initial ceiling |
|---|---|
| Targets / attempts / active sockets | 1 / 1 / 1 |
| DNS answers | 8 |
| DNS / TCP / protocol / overall time | 5 / 3 / 5 / 15 seconds |
| Protocol socket received / sent bytes | 512 KiB / 64 KiB |
| SSH banner / complete unencrypted frame | 8 KiB / 256 KiB |

Counters measure bytes delivered through the protocol socket, excluding OS DNS
traffic and TCP overhead/retransmissions. Cancellation closes the connection, but
OS name resolution already in progress may continue. Unsupported or oversized
data never silently becomes complete.

### Output files and exit codes

| Command | JSON | Default directory |
|---|---|---|
| `probe tls` | `probe.tls.v1.json` | `./pqc-probe/tls` |
| `probe ssh` | `probe.ssh-offers.v1.json` | `./pqc-probe/ssh` |
| `probe ssh-kex` | `probe.ssh-kex.v1.json` | `./pqc-probe/ssh-kex` |

Each also writes `report.html` and `report.md`. SSH KEX HTML presents the result
and reason first, with technical details closed. Its JSON contract is
`schemas/probe-ssh-kex-v1.schema.json`. Choose a fresh directory to avoid stale
outputs. `--lang ja` changes human copy only; outputs do not replace the static scan
reports or `scan.inventory.v1.json`. Known secret syntax is masked in every export;
`redaction_applied` indicates that affected original strings are unavailable.

| Exit code | Meaning |
|---|---|
| 0 | Requested observation completed; not a safety verdict |
| 1 | Setup/output error |
| 3 | Denied, failed, partial, cancelled or unsupported inspection |

Existing `scan` exit codes 0/1/2/3 remain unchanged; see [scan exit codes](SCANNING.md#diagnostics).
