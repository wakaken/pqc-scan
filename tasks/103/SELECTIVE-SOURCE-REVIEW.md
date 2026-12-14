# Selective source presentation — independent review

Status: accepted; final08 technical acceptance and final metadata synchronization
are independently confirmed. Earlier provisional assessments below are historical
and superseded by the final disposition.

This review covers the user-authorized 2026-12-09 follow-up. Earlier Task103
acceptance and v6 follow-up evidence remain historical. The reviewer owns this
file only and has not edited product source or run builds/report generation.

## Preliminary correctness and privacy assessment

The minimal safe path is to retain the redacted, immutable inspected snapshot for
every admitted text format, including dependency manifests and SBOM text, and to
select source windows from that snapshot. `SourcePrivacy::is_empty` already
includes `source_lines`; normal public snapshots therefore survive collection.
Do not replace the manifest exclusion with a fresh disk read: a detector or
another actor may have changed the file, and excluded files must remain unread.

Existing assignment/userinfo matching does not establish selective privacy for
all supported manifests. XML secret elements/attributes and entity escapes,
JSON slash/Unicode escapes, multiline strings, and credential-bearing locator
forms require coverage before the blanket suppression is removed. The dependency
parser recognizes more locator families than the current HTTP(S) userinfo regex.
Redaction must cover credentials outside parsed dependency records as well.

Add presentation-only ranges to the export privacy domain. Calling
`add_sensitive_ranges` on the main privacy object also affects source-match
suppression; that would change native detection behavior. Decode only within
finite byte/depth budgets, retain original byte/line mappings, and withhold a
bounded enclosing literal/value when a sensitive decoded value cannot be mapped
reliably. A malformed or exhausted region requires conservative local fallback,
not an unproved declaration that the text is public. Public neighboring settings,
dependency names and versions should remain visible. Perform redaction before
240-character clipping, with original source line numbers preserved.

The existing CLI dependency privacy test deliberately rejects private locator
paths and hosts in all exports. Preserve omission in dependency metadata; adding
selective public source context needs explicit, narrower assertions rather than
silently discarding that historical contract. Distinguish normal public setting
text from sensitive locator identity when adapting the fixture.

HTML occurrence `.occ-match` and the Overview evidence paragraph are the duplicate
labels in scope. The similarly named Evidence column near the Markdown renderer
is outside scope and must remain. Remove the complete visible project-plan
presentation, including its entry links and printable/no-JavaScript paths, while
preserving machine and Markdown outputs. Existing local/shared legacy anchors
should redirect to their exact occurrence's Technical panel. A report-wide
binding with several occurrences has no uniquely exact owner; use a documented
deterministic target or retain an explicit choice rather than silently implying
a unique association.

## Required meaningful verification

- Positive public-context and negative secret-canary assertions on the same and
  adjacent lines, spanning every supported source/config syntax family and the
  recognized manifest/SBOM containers. Include XML entities/CDATA/attributes,
  escaped JSON locators, named query credentials and non-HTTP locator forms.
- Malformed/unterminated regions, finite decoding/depth/byte limits, Unicode,
  CRLF, multiline secrets and clipping boundaries; prove conservative fallback
  remains local where boundaries can be established.
- A detector-mutates-file fixture with an originally benign manifest proves
  captured context comes from the original inspected snapshot. Preserve excluded
  path/symlink/bounded-read negatives and original source positions.
- Native finding identity/order/risk and algorithm-suppression compatibility,
  distinct from intentionally changed sanitized source presentation; no scanning
  execution, KB/schema or Markdown behavior change.
- Real CLI all-output/stderr checks and actual rendered EN/JA, theme/narrow-width,
  no-JavaScript/print, search/pagination and legacy-anchor observations. Assert
  absent occurrence duplicate labels and absent global-plan content, while local
  references/full-text copying and Technical details still work.
- Final source-bound default/affected-feature workspace tests, formatting,
  Clippy, normal build and independent final assessment under project policy.

Final approval is withheld until implementation, required passing evidence and
documentation/result correspondence are available.

## Interim implementation assessment

The first candidate correctly captures admitted text from `file.text`, leaves the
fallback manifest loader conservative, and installs container ranges only into
the temporary presentation privacy object. These choices preserve the intended
snapshot and native-suppression boundaries structurally. CLI assertions now
separate intentionally omitted dependency locator metadata from newly public
source settings. The 47-filename mutation test establishes snapshot reuse across
selection families; its common pseudo-setting contents do not establish 47 real
parser/syntax cases.

The following concrete cases were sent to the implementation owner before final
verification; they remain open until corrected and covered:

- Escaped YAML block-scalar keys (`"\\u0070assword": |`) bypass raw-key block
  handling while token value parsing cannot consume the scalar indicator.
- A sensitive block-mapping container (`credentials:` with indented opaque
  fields) has no complete container boundary in literal-value parsing.
- Depth-limited nested comments only test URL syntax, allowing new credential
  DSL names in nested comments to escape the conservative fallback.
- Percent decoding discards all decoded ASCII syntax when any decoded byte is
  non-UTF8. A locator such as
  `https://host/?tok%65n=AUTH_CANARY&x=%FF` therefore needs a conservative bounded
  fallback or a correct byte mapping; invalid decoding is not a public verdict.
- XML quoted `>`, CDATA fake closing tags and malformed attributes were already
  identified by the implementation owner and require corresponding negatives.

HTML hidden legacy aliases point to focusable Technical panels; exact local
aliases retain their location and shared aliases use a deterministic first
scoped occurrence. The Markdown Evidence column remains outside this removal.

The next interim revision addresses escaped YAML keys/empty mappings, nested
comment fallback and ASCII-preserving percent decoding. Further concrete checks
sent to the owner are: bound entity terminator search before scanning (otherwise
many ampersands without semicolons cost quadratic work); protect XML named-value
element bodies such as `<entry key="password">…</entry>`; handle YAML tag/anchor
modifiers before sensitive block scalars/mappings; and distinguish newly protected
CLI snapshots from caller-provided legacy snippets still sanitized line by line.
These are interim observations, not a final disposition.

Subsequent source inspection confirms bounded entity lookahead, named XML body
ownership, YAML modifier protection, joined caller-source sanitization, and
ASCII-preserving invalid-UTF8 locator handling. XML parsing is restricted to
markup-root regions/explicit embedded literals to avoid erasing public generic
types such as `List<PrivateKey>`. A remaining reported valid-YAML case is a
sequence-entry mapping (`- password: |`): the anchored key recognizer currently
does not consume the sequence indicator, so its multiline body needs protection
with sibling settings retained. Final source and execution evidence remain
pending; intermediate fixes do not establish final integrated acceptance.

The sequence fix and bounded private-alias graph address those YAML structures.
Additional pre-freeze findings sent to the owner: cache per-line indentation in
anchor discovery to avoid repeated scans of a long whitespace prefix; do not
apply HTML void-element semantics unconditionally to XML named-secret bodies;
and remove stale paired-guide instructions to open the now-removed project-plan
section. Alias traversal uses visited names and shared byte fuel, with documented
conservative anchor-value fallback. Final integrated verification is still due.

The latest inspected candidate caches row indentation, restricts HTML void
semantics to an explicit HTML doctype, and removes stale paired-guide directions.
No additional concrete source blocker was found in this pass. This is provisional
correctness assessment only: definitive source-frozen workspace/feature checks,
canonical CLI outputs, native identity compatibility, real browser source/privacy
and navigation observations, current screenshots and final correspondence remain
mandatory before acceptance. Interrupted/failed earlier runs are not passes.

## Compatibility-helper pre-execution assessment

The separate runner preserves raw differences and verifies frozen input digests.
The proposed assessor's exact public source rows, all-other finding equality,
byte-equal SARIF/CBOM/dependency outputs, exact native payload/order comparison and
bijective run-bound observation/reference mapping are appropriate. Run-bound
observation IDs change between runs; the mapping proves payload/reference
invariance, not literal unchanged IDs or independent hash-frame recomputation.

Two helper gaps were reported before canonical execution: require an exact
expected dependency preview instead of accepting any new preview string; and
require unchanged knowledge artifact/binding keysets before replacing volatile
hash/size values. Source implementation/identity tests supply separate evidence
for unchanged native ID framing. Final canonical evidence remains pending.

The refined dependency tests are approved in scope: explicitly enumerated public
fixture hosts/paths may appear only in source/preview fields; all remaining
legacy and native facts keep their original locator exclusion, and actual
userinfo credentials have no public allowlist. A canary-like public hostname is
not itself a credential. This implements the user's public-setting override
without waiving secret protection. The assessor now checks exact joined-window
previews and unchanged artifact/binding keysets. Final02 old-expectation failures
remain failures; final03 integrated results must be assessed separately.

## Canonical final03 compatibility observation

The reviewer independently invoked the assessor's read-only `assess()` and
obtained exactly the saved `selective-compat-01/assessed-comparison.json`; its raw
comparison SHA also matches. Each locale has ten exact public-source refinements.
Native payload/order/reference invariance covers 93 English, 93 Japanese and31
comments-mode observations, with explicit run-bound ID bijections. Canonical
normal producer is `7215e3bc662ff7a7c8aea5b6e390f8626e9d9195269917ab76581476bca74fb6`.
Build/runner receipts bind the same source snapshot
`9a786a37a51ab314b4e33d2d01d0f2d750276b03a620007954b63e6b6f965d00`.

Saved settled retired-plan navigation focuses a Summary inside the exact scoped
card while Technical is selected/visible. This is acceptable exact-card focus for
a retired section redirect, not evidence of exact-panel focus. The saved cold
full-reference route focuses the actual PRE. Required final matrix, private
browser/no-script/resource checks, final reference-case binding, documentation
and source correspondence remain pending; no final acceptance is implied.

The subsequent HTML contract-test adjustment is approved in scope: removed
digest strings assert absence, while source/path/title/action/reference HTML
escaping assertions remain. Saved private-source EN/JA visits, no-JavaScript
three-section visibility and scoped resource positive/negative controls were
inspected. The reviewer also viewed the new Japanese user-guide screenshot:
the Bouncy Castle dependency name/version and ordinary XML settings are readable,
the duplicate digest is absent, and the three tabs remain visible. Final04 broad
checks and integrated correspondence are still pending.

The reviewer independently reran `selective-browser-index.assess()` read-only and
matched the saved index exactly, including current live/stopped server ports.
All eight distinct EN/JA × light/dark × actual390/1280 CSS combinations were
checked independently. Scoped resource/no-script/loaded-offline wording and
unchanged-copy evidence reuse are appropriately limited. A record correction was
requested: the locator-test refinement already belongs to canonical build03
(`20:53:16` completion before `20:53:49` build start, same `9a786a…` snapshot);
only the HTML digest test changed afterward. Final04 results and final status/
documentation correspondence remain pending.

Final04 also fails the obsolete report-wide plan rendering expectation. Its
failure remains recorded. Replacing that expectation with hidden HTML plans and
preserved canonical/localized payloads is authorized; actual Japanese Markdown
retention needs assertions for both distinct localized step sets, in addition to
English Markdown retention and Japanese data inequality.

Under the verification policy's test-only reuse rule, successful unchanged
non-report artifact results from final04 may be reused if matched to the same
workspace feature graph/configuration. All affected report artifacts and every
not-yet-executed artifact must run, with complete artifact/test inventories and
both workspace doctest sets; fresh formatting/Clippy/normal producer checks are
required. This composition must not relabel either failed whole-workspace
command as passing. Acceptance remains pending those coverage/evidence checks.

The Japanese report fixture refinement is approved: the public GODEBUG setting
now occurs in actual captured source, while all existing escaping, locale/default
machine equality and private-key negatives remain. Japanese Markdown checks now
cover every original localized step for both variants. The completion runner
builds the actual workspace test graph, lists all tests, reuses only successful
Cargo-fresh non-report artifacts with exact prior counts, reruns every report
artifact and executes all remaining artifacts without early termination. This
supports the proposed combined coverage when successful; doctests, final lint/
format/build and immutable source correspondence remain separate required gates.

The marker-specific Japanese test correction is also approved: report JSON must
retain the exact PRIVATE evidence mask and the exact VALUE source-row mask;
rendered HTML must contain the source mask and no BEGIN PRIVATE KEY. This is
field-specific verification after digest removal, not a waiver of private-key
protection. Failed06 coverage stays failed; final07 successful inventory and
remaining gates are required.

The final07 remaining recommendation056 expectation concerns bundled generic PKI
roadmap steps (the exact construction/encoding wording in knowledge2424/2477).
Separating HTML absence from Markdown preservation is approved. Location-specific
prerequisites, dangerous-shortcut negatives, machine locale equality, finding
count and absence of fabricated examples remain asserted. Final08 complete
coverage and final correspondence are pending; earlier failed runs stay failed.

## Final independent technical acceptance

The final implementation is accepted for correctness and test adequacy within the
2026-12-09 user-authorized scope. No unresolved implementation or mandatory
verification blocker remains. Accepted-status metadata synchronization and its
final read-only correspondence check are complete, as recorded below. No
executable rerun was needed for that metadata-only change.

The reviewer independently reran final-index assessment and matched every saved
nonvolatile field. All ten receipts are successful, source-stable, log-hash bound
and match current source
`b5737716f4ed3a781d503124c281a56d65fcc47cc53532e6a1cc7a293d0f88c2`.
Both configurations enumerate134 artifacts across all8workspace packages. The
reviewer verified all268 current executable hashes against the inventories and
matched each graph's20fresh executable paths exactly to the raw execution log.
All17report and3rules artifacts are freshly executed per graph;114 successful,
unchanged non-report artifacts are reused under the documented Cargo-fresh and
complete-case-inventory conditions. Combined totals are1360/0/3ignored default
and1426/0/5ignored all-feature. Fresh subsets are142/0/1ignored each. Existing
ignored workers/isolated probe cases remain ignored, not passed. Both complete
workspace doctest commands succeed with0cases. Both all-target Clippy commands
deny warnings; formatting,99Node cases and12verification-helper cases pass.
Failed/interrupted earlier whole commands remain failed/interrupted.

The restored normal workspace build produces the exact canonical7215e3bc…binary.
Only reviewed report-test fixtures/expectations changed after canonical build03;
there is no late runtime/configuration change. Canonical compatibility and actual
browser evidence therefore remain applicable, separately from the final test
coverage. Independent raw compatibility and browser-index reconstructions are
recorded above. Recorded retained evidence149625631bytes is below170MiB, and
recorded free6390247424bytes exceeds5GiB. These are point-in-time storage values,
not immutable properties of the machine.

| Original criterion | Current disposition and scope |
| --- | --- |
| AC01 | Independent tabs and identities retained; duplicate evidence digests are removed under the latest explicit user override. Original finding evidence remains in machine/Markdown records. |
| AC02 | Protected immutable source becomes readable across admitted text families; exact source coordinates, bounded clipping, mutation resistance and excluded-file fallback are verified. |
| AC03–AC06 | Reference comparisons, material local constraints, typed conditions and distinct original details remain; generic project-plan presentation is intentionally removed. Canonical reference bytes/hunks and current report tests establish retained behavior. |
| AC07 | Full references/copy controls retained. Exact unchanged JS/CSS/reference texts, current Node/browser discovery support scoped historical native-copy reuse; no fresh OS clipboard pass is claimed. |
| AC08 | Existing finite reference edge/no-example behavior remains applicable to unchanged comparison/copy implementation, supplemented by current report tests and real no-example/source behavior. |
| AC09 | Explicitly overridden placement: hide the entire HTML generic project plan; keep local checks/examples and exact local or deterministic scoped retired aliases. Machine/Markdown plan records remain. |
| AC10–AC11 | Actual search/filter/pagination/locale/theme, keyboard, cold PRE link, retired alias and loaded-offline observations pass; no-script sections and narrow overflow observations are retained. Retired alias focus is exact-card Summary, not falsely described as exact-panel focus. |
| AC12 | Export-only secret ranges, finite decode/comment/alias processing, escaped output and positive/negative privacy cases pass. No scanned execution, new external dependency or native suppression change is introduced. |
| AC13 | All21reference cases remain discoverable in both locales through42actual journeys; separate static checks bind86occurrences and26comparisons per locale. |
| AC14 | Latest source-visibility override permits exact protected source/preview and corresponding Markdown source-block changes. Fixed-root all-other finding/native facts, references/order, machine schemas and typed locator omission remain compatible; raw deltas are preserved. |
| AC15 | Final integrated artifact coverage, optional graph, doctests/lints/build and this independent correctness/test-adequacy assessment pass with explicit evidence reuse. |
| AC16 | Actual before/after,8exact layout combinations,6private and8public source visits,42reference journeys, scoped resource/no-script and loaded-offline observations are bound to final pages. Historical clipboard/edge reuse is explicitly scoped. |
| AC17 | Paired guides/current screenshots and verification guidance match the implementation. Result/review and four paired roadmap/task notes are synchronized as accepted; final link/hash/diff and unchanged-source checks pass. |

This acceptance does not change Task103/101/102 historical records, authorize
publication or establish general absence of secrets beyond the finite recognized
grammar. The v0.6.1 release remains HOLD; no commit/push/merge/tag/publication is
approved by this review.

## Final metadata correspondence confirmation

The reviewer independently checked `selective-01/documentation-final.json` against
all20listed file hashes, all285local path targets, the immutable attachment
manifest, final-index hash, exact normal CLI hash and current source identity.
Original17acceptance criteria and Task101/102/103done statuses remain intact;
`git diff --check` succeeds. All four latest paired roadmap/task notes and the
selective-source result are accepted, with earlier historical sections and
release HOLD retained. Current source remains the exact final08 `b5737716…`
snapshot and canonical normal producer remains7215e3bc…. The review itself is
intentionally excluded from the receipt's hash inventory to avoid circular
self-binding. No further implementation, verification or synchronization work
remains in this authorized follow-up.
