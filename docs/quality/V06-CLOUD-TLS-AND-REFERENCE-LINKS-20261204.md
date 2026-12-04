# Cloud TLS interoperability and reference-link repair — 2026-12-04

**Result: all ten representative provider websites have a verified TLS observation
from the newly packaged network executable. Reference-link data and delivered
report views are updated. Independent implementation and test reviews approve
the completed request within the stated scope.**

Evidence root: [/Users/waka/development/pqc/pqc-scan-evidence/v06-cloud-links-20261204](/Users/waka/development/pqc/pqc-scan-evidence/v06-cloud-links-20261204). The user requested ten external cloud-provider TLS
probes with actual commands, and removal/replacement of inaccessible links in
references/examples. This report records these two checks separately. Prior
release/readiness records remain unchanged; no publication operation occurred.

## Ten-site TLS communication check

| Provider | Website host | TLS | Selected group | Successful target mode |
| --- | --- | --- | --- | --- |
| AWS | `aws.amazon.com` | 1.3 | `X25519MLKEM768` | IPv4 + hostname/SNI |
| Microsoft Azure | `azure.microsoft.com` | 1.3 | `X25519` | hostname |
| Google Cloud | `cloud.google.com` | 1.3 | `X25519MLKEM768` | IPv4 + hostname/SNI |
| Cloudflare | `www.cloudflare.com` | 1.3 | `X25519MLKEM768` | hostname |
| Oracle Cloud | `www.oracle.com` | 1.3 | `X25519` | hostname |
| IBM Cloud | `www.ibm.com` | 1.3 | `X25519` | hostname |
| Alibaba Cloud | `www.alibabacloud.com` | 1.3 | `X25519MLKEM768` | hostname |
| DigitalOcean | `www.digitalocean.com` | 1.3 | `X25519MLKEM768` | hostname |
| Akamai | `www.akamai.com` | 1.3 | `X25519` | hostname |
| OVHcloud | `www.ovhcloud.com` | 1.2 | `X25519` | hostname |

These are official public website endpoints on port 443. They are not tenant
workload endpoints or a survey of the providers' whole infrastructure. Each probe
uses the default implemented client profile, mandatory certificate-chain/name/time
validation and the bundled Mozilla roots. No HTTP application request, credential,
login, client certificate or insecure verification override is used by probe.

The accepted final matrix contains **12 attempts**, not ten successful hostname
attempts: eight DNS-hostname handshakes complete; AWS and Google Cloud fail
closed before TCP with `local_resource_limit`, no resolved-address list and zero
protocol traffic. Supplemental DNS lookups return 12 and 10 unique addresses,
consistent with rejection by the existing eight-answer DNS gate. These counts
come from supplemental resolution, not an address list retained by the failed
native attempts. Their preserved supplemental attempts use one explicit
public IPv4 from that resolution with `--server-name` set to the original hostname.
Both supplemental handshakes complete and validate the original name/SNI.

Five providers select X25519MLKEM768 in the observed connection; five select
classical X25519. OVHcloud selects TLS 1.2; the other nine successful observations
select TLS 1.3. A selected classical group does not prove absence of hybrid support,
and hybrid key exchange does not establish PQC certificate authentication or
migration completion. Observations can differ by time, location, DNS/CDN edge and
client profile. Revocation remains `not_checked`.

All exact commands, ports, selected IPs, cwd, times, exits, native results and
artifact hashes are retained in [COMMANDS.md](/Users/waka/development/pqc/pqc-scan-evidence/v06-cloud-links-20261204/COMMANDS.md),
`cloud-final-runs.json` and `cloud-final-ipv4-runs.json`. An earlier 12-attempt run
with the previously latest `a859…` binary remains separately retained as
`cloud-runs.json` / `cloud-ipv4-runs.json`; it is not presented as execution of the
new executable.

A normal command example from the extracted network package root is:

```sh
./bin/pqc-scan probe tls www.cloudflare.com --port 443 --lang ja \
  --kb-dir ./knowledge --out-dir ./pqc-probe/cloudflare
```

For the AWS supplemental attempt, the actual selected address was `18.65.168.18`:

```sh
./bin/pqc-scan probe tls 18.65.168.18 --server-name aws.amazon.com \
  --port 443 --lang ja --kb-dir ./knowledge --out-dir ./pqc-probe/aws-ipv4
```

These readable examples abbreviate output/KB paths relative to the extracted
package; COMMANDS.md retains the literal executed arguments. Obtain a fresh
public DNS address rather than treating a captured CDN IP as a permanent endpoint.

## Reference-link audit and repair

The current curated message `references` and detection/probe reference values
supply 72 unique human-facing HTTP(S) URLs. Additionally, the actual anchor URLs
in all 35 currently viewed OSS reports were extracted: their 42 unique URLs are
all within this 72-URL set. Thus the current OSS-view reference anchors are covered,
not merely a representative report. Preserved source acquisition/original URLs,
immutable upstream content and historical review citations are not navigation
replacements and were not rewritten. This is not an audit of all 328 arbitrary
URLs embedded across all source/evidence metadata or every fragment target.

The bounded explicit HTTP GET audit follows up to five HTTP redirects, validates
HTTPS, limits time/downloads and stores response status, effective URL, title,
retrieval time and content digest. Initial results are 70 HTTP 200 and two HTTP
404. The NIST URL reported by the user and the OpenSSL 3.5 announcement URL are
confirmed 404. Two additional Traefik URLs return small HTTP-200 JavaScript/meta
redirect pages; the old routers `#tls` URL now routes to unrelated rules/priority
content. They are updated to relevant direct TLS documentation. They are not
misreported as additional 404s.

| Previous displayed URL | New official URL |
| --- | --- |
| `https://www.nist.gov/itl/post-quantum-cryptography` | `https://csrc.nist.gov/projects/post-quantum-cryptography` |
| `https://openssl-library.org/post/2025-04-08-openssl-3.5-final/` | `https://openssl-library.org/post/2025-04-08-openssl-35-final-release/` |
| `https://doc.traefik.io/traefik/https/tls/` | `https://doc.traefik.io/traefik/reference/routing-configuration/http/tls/tls-certificates/` |
| `https://doc.traefik.io/traefik/routing/routers/#tls` | `https://doc.traefik.io/traefik/reference/routing-configuration/http/tls/overview/` |

All four replacements return HTTP 200 with the expected official page topic.
Combining the retained successful unchanged URLs and replacement checks yields
72/72 accessible configured URLs at the recorded audit time. `link-check-initial.json`,
`replacement-link-check.json`, inventories and captured public bodies retain the
witnesses. A future availability guarantee or exhaustive content/anchor validation
is not claimed. The check is an explicit maintenance operation; scans/report
rendering gain no automatic URL fetching.

Product changes are restricted to `knowledge/curated/messages/recommendations.yml`
and its manifest checksum. Four URL replacements affect ten records (five paired
English/Japanese actions). Factual statements, steps, claims, rule definitions,
identities, schemas, provenance/admission metadata and all other records stay
unchanged. `knowledge-before` preserves the original full snapshot and
`link-changes.json` records exact before/after references. The old KB digest is
`46b6636b9c905f3879021ba5c70d28df906d01cc43d20e723ab0dbda98174954`;
the updated digest is `25e1002cf61ad9c363b1dd61e0dcf2a178bc6dda44a65e867e5157a63bfd6d9e`. Publishable validation retains
3,271 verified records, zero drafts/rejections, 110 declared files and the same
compiled rule digest. This reference-only maintenance introduces no new scientific
admission or engine capability.

## Fresh packages and compatibility checks

The final source is `f839cc796b0b347989ad7a0d7925d3ab8dfe6709` plus recorded dirty changes. Relative to the
previous validation, all 514 tracked product/build/test/data/schema input hashes
are identical except the two KB files above; all 19 guide and additional controller
test hashes remain unchanged. `source-after.json` binds the final inputs and
extracted network executable. No Rust, Cargo/dependency, rule, schema, report
controller or stylesheet was edited.

| Variant | Executable SHA-256 | Archive SHA-256 |
| --- | --- | --- |
| static | `16ba2333f584f40281c5a68237685e62f26ef1adae038142fd72864c6f8b06c1` | `a69563cf1c1ac471da98e21379bf04fbc82bd192123dec47352e946127bd0433` |
| network | `fa49e7b7637b24d6934d3e726a771e3f6cde57fece47b084ac98bc31f06197c4` | `1827d5606bd192f111b07f30f39366eb1b0ce38825421343c30f1d630718a760` |

Both release builds use the pinned Rust toolchain, locked/offline dependencies and
separate feature target directories. Package generation, archive verification,
ordinary full extraction, link count 1, installed version and installed publishable
KB validation pass for both variants. Archives are retained below `package-static`
and `package-network`; no signing, tagging, upload or publication was performed.
The earlier distribution copies remain in place for historical evidence.

Using the same previous executable with explicit before/after snapshots, four
English/Japanese controlled scans show that ten findings, order and meanings are
unchanged after mapping only the intended reference arrays. Native inventory
semantics, stable identities and reference integrity agree using the retained
independent helper that derives the expected run/observation/run-local IDs.
Generation timestamps cause those run-local IDs to differ by design. Four more
scans use each newly extracted variant's **default bundled KB**, in English and
Japanese, and match the updated reference outputs. All four replacement URL types
occur in these generated JSON/Markdown/HTML reports; old forms are absent.

`validation-final.json` records 40 local schema validations, 20 knowledge receipts
and 108 receipt-listed artifact length/hash checks. Native cloud results match
stored JSON and binary/output hashes. Same-executable update checks, new packaged
outputs and real cloud protocol execution are separate evidence, not substituted
for each other. No full Rust workspace rerun is claimed for this data-only change;
the engine and its existing validation remain byte-applicable to source.

## Delivered HTML and original records

All 12 final TLS reports and four packaged English/Japanese reference reports
were loaded in the in-app browser with retained captures. Native complete/failed
states match the visible summary. NIST/OpenSSL/Traefik references are visible in
expanded action sections; native keyboard expansion and already-loaded offline
language/reference display pass. The optional 390px override was requested but
not applied by the browser (actual viewport remained 1174/1280px), so no new
390px acceptance is claimed. The report layout/CSS is unchanged; the earlier
responsive acceptance applies only to that unchanged layout. The failed optional
viewport attempt is preserved in `browser/viewport-override-attempt.json`.

The 35 saved OSS reports are historical results, not rescanned repositories.
New **presentation copies** replace only the same four reference URL byte strings
in the previous controller-updated views. All 35 copies pass exact inverse
replacement equality, preserving findings, scan times, counts, identity, controller
and other markup. The 20,088 substitutions are URL occurrences including repeated
href/label pairs, not unique URLs or detections. `saved35-view-bindings.json` binds
both byte versions and explains that original knowledge receipts bind original
outputs, not these updated presentation copies. No original report or receipt is
overwritten. All 35 new views were also loaded in the browser and checked for
absence of old reference anchors, with captures retained. The prior full tree/filter
acceptance is not claimed to have been freshly repeated.

The existing right-panel OSS tab now points to
[the updated 35-report viewer](http://127.0.0.1:56084/oss/index.html).
[The ten-site TLS result viewer](http://127.0.0.1:56084/index.html) is separate.
The dedicated loopback server was stopped for the loaded-offline check and resumed
for delivery; source/evidence roots and fixture inputs are not served. The original
historical viewer on port 51295 remains available. Browser kernel timeout during
an overlarge batch was recovered by bounded five-page batches with per-page saved
progress; the final accepted record covers exactly all 35 unique report IDs.

## Independent disposition

Implementation/reference maintenance is approved by the retained independent
reviewer (`codex:gpt-6.1-sol@high`):
[implementation-review.md](/Users/waka/development/pqc/pqc-scan-evidence/v06-cloud-links-20261204/implementation-review.md).
The separate retained test reviewer uses the same assigned model and is reviewing
final source, commands, outputs and browser delivery.

Final test disposition: **APPROVED**, with no blocking finding:
[test-review.md](/Users/waka/development/pqc/pqc-scan-evidence/v06-cloud-links-20261204/test-review.md). The implementation and test approvals
cover the final source/data, new package executions, output comparisons and
actual reference-view delivery described above.

This supplements the original-scope release assessment with external-site TLS and
link-maintenance evidence. It does not broaden that verdict to arbitrary cloud
services, every algorithm combination, full provider PQC readiness, other platforms,
new accuracy/performance measurements or a fresh 35-OSS scan. The intended release
commit must capture the tested dirty source and reference the new package hashes.
