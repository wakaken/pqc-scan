# TLS and SSH diagnostics

[日本語](PROBING.ja.md) · [README](https://github.com/wakaken/pqc-scan/blob/develop/README.md)

This guide describes the three diagnostic methods available in the `network` variant.
The `static` variant does not include the `probe` command, so use the `network` variant for endpoint diagnostics.

| Goal | Command | What it establishes |
|---|---|---|
| TLS selection and public certificates | [`probe tls`](#tls) | Results of a successfully verified handshake |
| Algorithms supported by an SSH server | [`probe ssh`](#ssh-offers) | The server’s advertised algorithm lists; no key exchange or login |
| Hybrid SSH key exchange | [`probe ssh-kex`](#verified-hybrid-ssh-key-exchange) | Match to a trusted host-key pin and initial exchange using a fixed profile |

Use `probe` only for a host/port the administrator has authorized you to inspect.
It exchanges traffic with the specified endpoint and may be logged there.
Repository `scan` and report generation run locally; source URLs, certificate
SANs and findings do not cause connections to external services.

<a id="install-the-optional-commands"></a>

## Enable the probe commands

The `network` binary includes all three commands. For a source installation,
enable all three diagnostic features with the following command:

```bash
cargo install --locked --path crates/pqc_scan_cli --features probe-tls,probe-ssh,probe-ssh-kex
```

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
following official public website endpoints on port 443. The default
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

<a id="ssh-offers"></a>

## 2. Inspect the algorithms supported by an SSH server

```bash
pqc-scan probe ssh service.example --port 22 --out-dir /path/to/new-ssh-report
```

Connect to an SSH server to collect the algorithms it advertises as available for
key exchange, encryption, signatures and other operations. No key exchange or login is performed.

| Recorded information | Interpretation |
|---|---|
| Server-advertised algorithms and identification | Unauthenticated advertisements, not proof of a selected method, verified host key, completed session or server-wide readiness |
| Diagnostic client proposal | Listing an algorithm does not claim that the client implements it |
| Server version and unknown identifiers | The version is a peer claim; unknown identifiers remain unknown |

No service/userauth/channel requests or `none` authentication are sent. No username,
agent, private key, SSH configuration or system-SSH backend is used.

<a id="verified-hybrid-ssh-key-exchange"></a>

## 3. Verified hybrid SSH key exchange

Supply one OpenSSH
Ed25519 **public host key** from a trusted administrator or another independent
trusted channel. Do not fetch a key from an untrusted server and treat it as trusted.

```sh
pqc-scan probe ssh-kex service.example --port 22 --host-key-file /path/to/trusted-host.pub --out-dir /path/to/new-ssh-kex-report
```

| Check | Condition |
|---|---|
| Host public key | Pins the explicitly requested endpoint. Up to 4096 bytes, validated before DNS/connections |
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

All IP addresses returned for the hostname are checked. If any address is not allowed, the connection is refused.
The probe connects directly to a checked IP address, without automatically switching to another address or retrying.

### Processing limits and cancellation

| Limit | Initial ceiling |
|---|---|
| Targets / attempts / active sockets | 1 / 1 / 1 |
| DNS answers | 8 |
| DNS / TCP / protocol / overall time | 5 / 3 / 5 / 15 seconds |
| Protocol socket received / sent bytes | 512 KiB / 64 KiB |
| SSH banner / complete unencrypted frame | 8 KiB / 256 KiB |

Counters measure bytes delivered through the protocol socket, excluding OS DNS
traffic and TCP overhead/retransmissions.

### Output files and exit codes

| Command | JSON | Default directory |
|---|---|---|
| `probe tls` | `probe.tls.v1.json` | `./pqc-probe/tls` |
| `probe ssh` | `probe.ssh-offers.v1.json` | `./pqc-probe/ssh` |
| `probe ssh-kex` | `probe.ssh-kex.v1.json` | `./pqc-probe/ssh-kex` |

The `probe` commands also output their results to `report.html` and `report.md`.

| Exit code | Meaning |
|---|---|
| 0 | Requested observation completed; not a safety verdict |
| 1 | Setup/output error |
| 3 | Denied, failed, partial, cancelled or unsupported inspection |
