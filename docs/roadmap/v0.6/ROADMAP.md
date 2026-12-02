# v0.6 Cryptographic Knowledge Base

[日本語](ROADMAP.ja.md) · [Design](KB-DESIGN.md)

Status: implementation complete; original v0.6 acceptance and both independent review stages passed. See [task088 results](../../../tasks/088/RESULTS.md).
Owner: task [088](../../../tasks/088/task.yaml).
Baseline: `04719d48d811e305d7ff37d8ae861515271bd2ad` (develop).

This roadmap implements the plan accepted by the user in this chat on
2026-12-02. It is independent of the other worktree's v0.6 documents and code.
The user prohibited skills and reuse of those earlier plans. The main agent
owns all investigation, implementation, testing and documentation. Only the
two repository-required implementation/test reviewer identities may be used.

## Outcome and boundaries

Separate cryptographic knowledge from the existing scanning and evaluation
logic. Ship usable, primary-source-checked seed data and one immutable Rust
Knowledge API. Supported additions must work with the same hashed executable
and changed local KB/rule data, without rebuilding Rust.

Use Git-managed files. Retain upstream JSON verbatim, author curated YAML,
validate with local JSON Schemas and typed semantic checks. No database,
vector index, RAG, online inference, automatic runtime updates or mutable
global knowledge selection is introduced.

Keep parsing, scope resolution, aliases/reassignment, file selection, bounded
work, privacy, observed assurance, usage state, identities, policy execution,
aggregation and rendering in Rust. Move algorithm/API/identifier tables,
descriptive parameters, safety/standards facts, capability conditions,
migration knowledge and their factual explanation inputs into the KB.
New language syntax, a new analysis method, an ASN.1 parser or a handshake
implementation remains executable code work.

New agility assessments, dependency graphs, protocol analyzers, enterprise
management, hosted distribution and fully automated updates are excluded.
Existing inventory relationships are retained; their existence does not
authorize implementing the excluded dependency graph.

## Baseline and coverage accounting

See [CURRENT-STATE](CURRENT-STATE.md), the machine-readable rule/handler
inventory and primary-source acquisition receipts under task088 evidence.
Every knowledge use must receive a migration destination, justified removal,
or a reviewed correction with an explicit compatibility disposition.
Candidate discovery and source acquisition alone do not verify knowledge.

The seed floor includes all 139 current rules and 20 source handler bindings,
all existing normalized names/OIDs/parameters, certificate descriptors,
classical and PQC assessment knowledge, existing TLS/SSH mappings, runtime
and library advice, migration candidates/requirements, and factual English
and Japanese report messages. Library history beyond the versions needed by
these uses is not an initial completeness claim.

Registry intake and scanner support are separate denominators. Import the
complete pinned registry but do not infer detection, safety, deployment,
encoding or protocol support from registry membership.

## Implementation sequence and gates

| Phase | Deliverable | Exit evidence |
| --- | --- | --- |
| 0 | Independent worktree, preserved accepted scope, source inventory, design and compatibility baseline | Exact develop revision; no inherited v0.6 edits; complete rule/handler counts; concrete human decisions recorded |
| 1 | Independent `pqc_scan_knowledge` crate, strict bounded loader, immutable snapshot, indices and pure API | Positive queries; malformed/duplicate/conflicting/dangling/unavailable inputs; offline operation; deterministic hashes/order |
| 2 | Pinned upstream and usable verified curated seed | Every existing knowledge use accounted for; field-scoped primary citations and review; no draft assertion admitted to formal evaluation |
| 3 | Detection/observation integration and generated legacy rules | API/type/value mappings are data-driven; normalization accepts data additions; binding, budgets, identity and privacy regressions pass; old authoring tables removed |
| 4 | Assessment, capability, migration and message integration | Common facts consumed across paths; versioned correction ledger; no inference from package presence to runtime support; old knowledge tables removed |
| 5 | Explicit KB selection, metadata, package and maintenance | Same executable accepts updated local data; per-run snapshot; offline install/run; provenance bound to actual rules and output bytes; paired user docs |
| 6 | Integrated regression and quality assessment | Required implementation review, final-source checks, test review, data-only demonstrations, meaningful OSS accuracy comparison and actual browser observations |

Implementation of each later phase does not waive any earlier seed or
compatibility gate. Keep one task and combined change; do not create a new
task merely for each phase or deferred criterion.

## Primary-source construction

1. Extract existing candidates with their source revision, path, location,
   consumers and held output expectations.
2. Map to an exact registry family/pattern or retain an explicit unmapped
   family/construction with a primary-source reason. No index-based IDs.
3. Pin publication editions, status, relevant clauses and acquired bytes.
4. Distinguish literal source facts, interpretations and local advisory policy.
5. Obtain independent confirmation before formal `verified` admission.
6. Connect every consumer and remove the superseded authored tables.

| Knowledge | Primary sources | Mechanical work | Required judgment |
| --- | --- | --- | --- |
| Names, primitives, curves | CycloneDX defs and matching schema | Immutable retrieval, hashes, shape and identity indices | Crosswalk of existing ambiguous names; supported pattern meaning |
| Parameters and standards | Relevant NIST FIPS 197/180/186/202/203/204/205, CSOR and encoding RFCs | Extract explicit tables/OIDs and compare values | Purpose, pure/prehash distinctions, encoding and errata scope |
| Quantum/classical facts | NIST PQC publications, SP800-57/131A and necessary original research | Candidate/value extraction | Threat-model bounds, operation-specific thresholds; no invented security bits |
| Migration | Current IR8547, relevant SPs and application RFCs | Edition/status/section capture | Conditional candidates; no universal deadline or unsupported substitution |
| Protocol identifiers | IANA and the cited RFCs | XML/CSV identity/reference conversion | Role, obsolete/draft status, components and combiner limits |
| APIs/capabilities | Pinned official library/runtime documentation, release notes, headers | Named API/constant/version extraction | Provider, OS, enabled build, operation and integration conditions |

AI may collect, compare and propose structured records/PR content. It cannot
self-approve assertions or register guesses as facts. Source `draft` status
and transcription `verified` status remain separate. Mutable publisher pages
need acquisition hashes; current source knowledge is not established by an
old URL alone. Check the actual edition/status/errata during seed authoring.

## Data-only demonstrations

Use separate minimal A/B KB fixtures, not an incomplete production seed.
Record one executable SHA-256 before and after every A/B run. Record the
selected data and rule hashes; no Rust changes or rebuild between runs.

| Change | Required observed behavior |
| --- | --- |
| Register Java Ed448 via the existing getInstance analysis | Detection, normalized observation, assessment and presentation all follow the new record; do not pretend current Java analysis proves full symbol resolution |
| Add AES-256-CTR to an existing cipher-name analysis | Preserve mode/key size and reference assurance; do not recommend replacing symmetric encryption with a KEM |
| Add facts for an OID already captured by DER parsing | New classification/evaluation with the same parser; unknown encoding remains unknown |
| Change library/provider/version capability | Boundary inputs change; missing runtime facts stay unknown |
| Change a migration candidate/requirement | Only matching purpose/context changes; no signature/KEM interchange |
| Request an unknown adapter capability | Reject at validation, without silent generic fallback |

## Regression and compatibility

Retain public Rust functions and constructible public types, custom rules,
existing identity formulas, scope and assurance, exit precedence and published
machine contracts unless a concrete amendment is reviewed by the maintainer.
KB IDs are separate from current algorithm asset identity inputs.

The accepted plan allows source-backed corrections. Each correction needs
before/after behavior, source, affected outputs and explicit tests. Do not
bulk-update goldens to conceal regressions. Formal evaluation may use only
verified assertions; absence of a claim is unknown rather than safety.

Reuse current detector, normalization, certificate, dependency, policy,
migration, output-contract and privacy tests. Run Rust1.93.1 workspace build,
tests, fmt and Clippy plus applicable isolated optional-feature configurations.
Keep binary/source/input/configuration bindings for final evidence.

Compare the existing 27 main and eight comparison OSS inputs separately at
matching source commits, scope and settings. Applicable source-backed labels,
not finding counts alone, determine accuracy. Record unavailable evidence.
Do not unhold performance measurements or enable disabled CI automatically.

Render English/Japanese outputs and use a dedicated loopback HTTP report
directory for actual browser checks. Inspect changed copy, unknown states,
keyboard/layout and offline behavior. DOM tests do not replace browser evidence.

## Maintenance and release

An explicit maintenance operation retrieves candidate bytes, pins hashes,
shows upstream/curated semantic differences and creates a reviewable update
with citations and regression cases. No auto-merge or runtime network path.
Keep superseded IDs and Git history; generated rule files are compatibility
outputs, not a second knowledge authoring source.

KB data version starts at `0.6.0`; KB schema starts at `1`. Distinguish these
from engine capabilities and assessment/policy versions. The new
`scan.knowledge.v1.json` binds KB/upstream/rule hashes, applicable versions,
evaluation reference time, used records/sources and actual report hashes.
Do not silently replace an unavailable explicitly requested older KB.

Release only after all original task088 acceptance criteria, usable seed,
consumer migration, data-only proofs, compatibility/accuracy/report checks
and both reviews are satisfied. A partial foundation is not v0.6 completion.

## Adopted assessment output amendment

The initial plan did not capture that assessment-v1 *fixes* its catalog and
profile version strings with JSON Schema `const`; the saved-evidence public
loader also accepts only one catalog/version pair. Changing these values is
not compatible with all existing readers. Retaining old labels while changing
their semantics is also unacceptable.

See the exact alternatives and recommended amendment in
[KB-DESIGN](KB-DESIGN.md#assessment-version-contract-decision).
The user explicitly selected v2 KB assessment outputs and retained v1 input
reading on2026-12-02; assessment-output integrations require updating. The
approved general roadmap is retained; this issue is not permission to narrow
its correction or backward-compatibility requirements.

Historical intermediate checkpoint (superseded by the completion below):
the seed then included draft
signature/key-establishment migration rows and paired guidance. Their presence
is not formal admission, complete recommendation/runtime coverage or release
readiness. See task088 RESULTS and per-field/disposition receipts for current
source checks, remaining standards applicability and final gates.


## Implementation completion

Task088 implements phases0–6 against product source48665789 and the explicitly
recorded annotation-only metadata delta196. All original criteria are reconciled
in [RESULTS](../../../tasks/088/RESULTS.md); the retained implementation and test
reviewers accepted their respective stages. The initial package contains3217
verified records in102declared files, with27 exact content admissions. Evidence
includes fixed-binary37 extension cases, full workspace/optional-feature checks,
actual offline packages and all35 source-bound OSS comparisons. Accuracy claims
remain scoped to the recorded57 labels/12token intervals and source-backed
regressions; no new holdout independence or performance claim is made. No new
agility assessment, dependency graph or hosted KB service was implemented.


## Executed verification and OSS regression

The implementation stage executed both the exact develop baseline04719d48 and
final product48665789 on35 fixed OSS inputs:27primary and8comparison repositories.
Every final scan succeeded, and all35 pairs passed the unmodified comparison
harness's input/scope/configuration/environment/artifact compatibility checks.
The final executable SHA256 is
`2ea2ee5781ba7cc3bcc35bc68c312767e57bc713f4f7c2bbc957cf5af524a595`.
These are actual scans, not mocked command results. This documentation follow-up
checks their recorded evidence and does not rerun the scans.

Both versions use one scanner thread, the same pinned source manifests and a2MiB
file limit, with all required JSON/HTML/Markdown/SARIF/CBOM/inventory/diagnostic
outputs. The ordinary timeout is600seconds; Node uses the same3600second recovery
protocol on both versions after the original baseline timeout. Performance
collection remains disabled. Existing exclusions and incomplete input/analysis
are preserved:4repositories have Complete inspection and31have Partial inspection.
No inspection state changed. Succeeded means process/output validation succeeded;
it does not mean every source construct or every repository file was analyzed.

| Repository | Population | Baseline findings | Final findings | Inspection (both versions) |
| --- | --- | ---: | ---: | --- |
| AzureAD/azure-activedirectory-identitymodel-extensions-for-dotnet | primary | 451 | 453 | Partial |
| Eugeny/russh | primary | 93 | 93 | Complete |
| Keyfactor/ejbca-ce | primary | 617 | 617 | Partial |
| apache/airflow | comparison | 56 | 56 | Partial |
| apache/mina-sshd | primary | 447 | 447 | Partial |
| aws/aws-lc-rs | primary | 994 | 994 | Partial |
| bcgit/bc-csharp | primary | 6200 | 6200 | Partial |
| bcgit/bc-java | primary | 10495 | 10495 | Partial |
| certbot/certbot | primary | 292 | 292 | Partial |
| cloudflare/circl | primary | 269 | 269 | Partial |
| digitalbazaar/forge | primary | 163 | 163 | Partial |
| discourse/discourse | comparison | 72 | 72 | Partial |
| firebase/php-jwt | primary | 289 | 289 | Partial |
| google/boringssl | primary | 14380 | 14380 | Partial |
| gravitational/teleport | primary | 798 | 798 | Partial |
| jwt/ruby-jwt | primary | 537 | 537 | Partial |
| keycloak/keycloak | comparison | 4072 | 4072 | Partial |
| kubernetes/kubernetes | comparison | 1989 | 1989 | Partial |
| lcobucci/jwt | primary | 78 | 78 | Partial |
| n8n-io/n8n | comparison | 282 | 280 | Complete |
| net-ssh/net-ssh | primary | 688 | 688 | Partial |
| nodejs/node | comparison | 5978 | 5977 | Partial |
| openiddict/openiddict-core | primary | 115 | 115 | Partial |
| openpgpjs/openpgpjs | primary | 37 | 37 | Partial |
| openssl/openssl | primary | 6031 | 6031 | Partial |
| panva/jose | primary | 973 | 973 | Partial |
| paramiko/paramiko | primary | 263 | 263 | Complete |
| phpseclib/phpseclib | primary | 195 | 195 | Partial |
| pyca/cryptography | primary | 2979 | 2979 | Partial |
| rails/rails | comparison | 8 | 8 | Partial |
| ruby/openssl | primary | 238 | 238 | Partial |
| rustls/rustls | primary | 792 | 792 | Partial |
| smallstep/certificates | primary | 1472 | 1472 | Complete |
| vectordotdev/vector | comparison | 185 | 185 | Partial |
| wolfSSL/wolfssl | primary | 3359 | 3359 | Partial |

The two added findings are real .NET ML-DSA import references. Three removed
findings inferred an RSA key type from a digest alias without sufficient evidence.
Every other material classification, advisory, identity and masking difference
has a source-backed disposition. Existing algorithm assets have no unexplained
removal or same-ID mutation. Stable finding IDs, normalized observations, risk,
recommendations, inspection state and published output hashes were checked;
finding counts alone are not the regression oracle.

| Check | Evidence in task088 |
| --- | --- |
| Actual35 final invocations and paired comparison | `evidence/builds/final183-oss-*.log`, `final189-paired-compare.log`; full immutable invocation receipts outside checkout |
| All-field/source-backed differences | `evidence/builds/final199-quality-dispositions.json` |
|35 knowledge receipts and385 published artifact hashes | `evidence/builds/final201-sidecar-integrity.json` |
| Workspace1187, TLS485, SSH483, KEX492 and combined-network checks | `evidence/builds/final180.results.json`, `final182-*.results.json`, `final194-network.results.json` |
| Fixed-binary37 data-update cases and formal-data/negative controls | CLI `knowledge_data_updates` tests, knowledge crate tests, `final180-test.log` |
| Existing57 nominal-reference labels and12 annotated token intervals, two stable repeats | `evidence/builds/final184-accuracy-compare.json` |
| Actual offline packages/install, v1 input to v2 output | `evidence/builds/final187-offline-package.json`, `final195-network-install.log` |
| EN/JA browser observations and final-output reuse proof | `evidence/browser/final170-observations.json`, `final188-renderer-reuse.json` |
| Original criteria and both review decisions | `RESULTS.md`, `IMPLEMENTATION-REVIEW.md`, `TEST-REVIEW.md` |

Detailed OSS invocations, input trees and large reports are retained locally under
`/Users/waka/development/pqc/pqc-scan-evidence/task088-kb-quality`; they are not all
Git artifacts. The committed summaries bind their hashes and source versions.
The35 repositories are exposed/tuning inputs. The57/12 labeled scopes and
source-backed regressions do not establish general precision/recall, runtime
safety, a new independent holdout or performance improvements.
