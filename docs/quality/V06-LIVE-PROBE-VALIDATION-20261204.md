# Latest distribution live-probe validation — 2026-12-04

**Result: PASS for the completed localhost macOS/aarch64 verification matrix.**
The latest normally extracted network distribution executed all three probe
commands against actual owned TCP endpoints. The 32 accepted cases comprise
11 completed observations, 20 expected protocol rejection/failure/cancellation
results (exit 3), and one expected invalid-pin setup rejection (exit 1).
Expected failures are successful negative tests, not successful handshakes.

This supplements [the release readiness result](V06-RELEASE-READY-20261204.md)
with fresh actual probe execution. That earlier final completion checked the
probe command surface and reused older protocol execution evidence; this report
records new real communications by the latest packaged executable.

Evidence root: [/Users/waka/development/pqc/pqc-scan-evidence/v06-live-probes-20261204](/Users/waka/development/pqc/pqc-scan-evidence/v06-live-probes-20261204).
No product source, rule, KB, dependency, schema or generated release archive was
changed for this verification. Earlier records and incomplete helper attempts
remain in place.

## Executable and environment binding

- Source HEAD: `f839cc796b0b347989ad7a0d7925d3ab8dfe6709` plus the previously recorded dirty worktree.
  `source.json` preserves status and hashes; 514 product/build/test/data/schema,
  19 guide and one additional controller-test hashes still match.
- Executed binary: `/Users/waka/development/pqc/pqc-scan-evidence/v06-final-completion-20261204/installed-network/pqc-scan-0.6.0-aarch64-apple-darwin-network/bin/pqc-scan`.
- Executable SHA-256: `a859c9bfa4cd8211d84db2546421b1409368c1f6f6c44511164c87c4851b4e36`.
  Each invocation checks this binding. This is the ordinarily extracted network
  candidate from the final-completion archive, not a rebuilt substitute or a
  development-target executable. Final version is `pqc-scan 0.6.0`.
- Selected KB: `/Users/waka/development/pqc/pqc-scan-evidence/v06-final-completion-20261204/installed-network/pqc-scan-0.6.0-aarch64-apple-darwin-network/knowledge`;
  digest `46b6636b9c905f3879021ba5c70d28df906d01cc43d20e723ab0dbda98174954`.
- Servers: local OpenSSL 3.6.3 `s_server` and installed OpenSSH 10.5p1 `sshd`.
  Test certificates and Ed25519 host keys were generated in private temporary
  directories. Only public certificates/public keys were retained.
- All hosts were the literal `127.0.0.1`, on ephemeral high ports. Each allowed
  invocation used `--allow-cidr 127.0.0.1/32`. Denial cases omit that permission.
  No external service, production endpoint, user authentication or login was used.

## Actual communication matrix

| Probe | Accepted cases | Completed observations | Expected exit 3 | Expected exit 1 |
| --- | ---: | ---: | ---: | ---: |
| `probe tls` | 12 | 5 | 7 | 0 |
| `probe ssh` | 10 | 5 | 5 | 0 |
| `probe ssh-kex` | 10 | 1 | 8 | 1 |
| Total | 32 | 11 | 20 | 1 |

TLS establishes certificate-chain/name-verified TLS 1.3 with X25519 and with
X25519MLKEM768, both with default knowledge and explicit installed KB selection,
and TLS 1.2 with X25519 and explicit KB. The hybrid TLS handshake includes an
actual HelloRetryRequest. The server receives no application plaintext.
Untrusted CA and wrong verification-name cases fail certificate validation.

SSH offers uses actual classical-only and hybrid-only OpenSSH configurations,
with default and selected KB. The server receives only SSH KEXINIT (message 20),
not key exchange, service, userauth or channel requests. A separate bounded
synthetic SSH server advertises an unknown algorithm, which remains `unknown`.
These observations remain explicitly unauthenticated advertisements.

SSH key exchange completes `mlkem768x25519-sha256` against OpenSSH, verifies
both the signature and pre-provisioned Ed25519 public host-key pin, and records
`host_identity_verified=true`, `handshake_complete=true` and
`user_authentication_attempted=false`. Host authentication remains classical
Ed25519 (`host_authentication_pqc=false`). A wrong pin fails with
`host_key_untrusted`; a classical-only server fails with `no_common_algorithm`
without fallback. A loopback TCP proxy changes the final signature byte in the
server's unencrypted KEX reply, preserving packet framing; the correctly pinned
client rejects it with `host_signature_invalid`. No raw packets are retained.

All three commands also exercise address denial, connection refusal, a stalled
peer, malformed/oversized input and SIGINT after an accepted TCP connection.
Denial has zero sent/received bytes and no accepted connection. Stall cases end
with `deadline_exceeded` at approximately five seconds. TLS malformed data is
`protocol_mismatch`; oversized SSH packets are `local_resource_limit`. SIGINT
produces `cancelled` and bounded termination. Failed TLS/KEX observations never
publish a verified negotiated result. Partial SSH observations remain partial.

## Outputs, provenance and rendering

- All 31 report-producing attempts emit the expected JSON/HTML/Markdown set.
  The invalid-pin setup rejection emits no probe JSON. Explicit KB TLS/SSH
  attempts additionally emit 18 knowledge receipts; fixed-profile `ssh-kex`
  intentionally has no `--kb-dir` option or receipt.
- All 49 local schema validations pass (31 native probe records and 18 knowledge
  receipts), using the previously pinned QA `jsonschema` environment with format
  checks. Probe/receipt schemas are self-contained; no remote retrieval occurs.
- All 111 artifact SHA-256 checks pass. Every receipt-listed byte length/hash
  matches its actual file. Selected KB digests agree; rules/evaluation are null.
  Default/selected successful TLS and SSH interpretations agree exactly on the
  relevant native protocol facts and classifications.
- 1,974 native leaf values are represented in the generated technical HTML
  tables; observed assurance, diagnostics and failure facts agree with JSON.
  All attempts stay within 64 KiB sent / 512 KiB received. Maximum observed
  traffic is 1806 bytes sent and 2584 bytes received; these are fixture
  observations, not performance measurements.
- All 31 generated reports were actually loaded and captured in the in-app
  browser at 1280×720; rendered outcome matches JSON and no horizontal overflow
  occurs. Screenshots and accessibility text are retained under `browser/`.
  Representative TLS, SSH advertisement and verified/failed KEX screens were
  visually inspected. All three successful protocol reports also pass 390×844
  first-screen and expanded-table layout and native Tab/Enter operation.
  `verified:false` in the signature-negative keyboard observation means the
  expected `host_identity_verified=false`, not a keyboard failure; its explicit
  interpretation is retained in `browser/interaction-clarifications.json`.
- With only this audit's HTTP server stopped (port 55153 confirmed refused),
  already-loaded TLS, SSH and KEX reports still expand the technical table by
  keyboard and retain their results. The viewport was reset, temporary tabs
  were closed and the server was stopped. The existing user OSS viewer was
  preserved. Captures are in `browser/offline*.json` and per-case files.

## Commands and evidence accounting

[COMMANDS.md](/Users/waka/development/pqc/pqc-scan-evidence/v06-live-probes-20261204/COMMANDS.md) lists all 32 exact invocations, including actual
ports and arguments. [accepted-runs.json](/Users/waka/development/pqc/pqc-scan-evidence/v06-live-probes-20261204/accepted-runs.json) records cwd,
environment override, timestamps, elapsed time, exit status, stdout/stderr,
complete native records, fixture observations and output hashes.
[validation.json](/Users/waka/development/pqc/pqc-scan-evidence/v06-live-probes-20261204/validation.json) records the independent aggregate checks.

Accepted case sources are 15 completed per-case entries in `live-runs-v3.json`,
13 in `live-runs-v4.json` and four in `live-runs-extra.json`. The earlier standalone
hybrid KEX success is retained separately and excluded from the 32-case total.
The v3 address-denial attempt has incomplete fixture teardown and is excluded;
its corrected v4 replay passes. Initial helpers expected a different TLS version
label, used an earlier CA file path, or assumed a flat SSH offers field; these
helper errors and their logs remain preserved and are not counted as passes.
The fixture-only corrections changed no product logic or acceptance condition.

Helper source is retained in `run_live_v3.py`, `run_live_v4.py`,
`run_live_extra.py` and `validate_live.py`. Helpers intentionally reject existing
output directories. Reproduction requires a fresh evidence directory, available
local server tools, fresh matching public trust fixtures and the bound installed
executable; transient ports and certificates are expected to differ.
Temporary private-key directories were deleted; fixture server processes were
reaped and socket/proxy threads joined. No fixture private-key bytes were logged,
served in the dedicated report directory or retained as evidence.

## Independent assessment and release implication

Independent implementation-correctness and test-adequacy assessment is assigned
to the existing separate reviewers, both `codex:gpt-6.1-sol@high`.
Their new records are `implementation-live-review.md` and `test-live-review.md`
in this evidence root; prior readiness/HOLD reviews remain unchanged.

Final independent disposition: **APPROVED by both reviewers** for the reported
32-case localhost macOS/aarch64 matrix, with no blocking finding:
[implementation/output review](/Users/waka/development/pqc/pqc-scan-evidence/v06-live-probes-20261204/implementation-live-review.md) and
[test-adequacy review](/Users/waka/development/pqc/pqc-scan-evidence/v06-live-probes-20261204/test-live-review.md). No additional product fix is
required by this supplemental verification. The original-scope READY / GO
assessment remains unchanged.

This is fresh localhost interoperability and failure-boundary evidence for the
latest macOS/aarch64 network candidate. It adds no claim of arbitrary remote
server interoperability, DNS/IPv6-path execution, revocation checking, other OS
binaries, every server algorithm combination, exhaustive cryptographic proof,
performance improvement or new 35-OSS scanning. The existing original-scope
release assessment remains the governing roadmap verdict. Publication, signing,
tagging and source capture in the intended release commit remain separate.
