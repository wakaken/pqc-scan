# Domain model integration applicability protocol

Review the existing expanded-v2 corpus against the current documented public-input
contract, including the retained v0.6 retirement of private-key scanning and PKCS#12/PFX
inspection. Preserve every original corpus byte, nominal label, adjudication,
split, historical score and previous applicability record. This is source-based,
post-observation applicability review, not new blind truth, a detection improvement,
a new corpus run, a performance measurement or release approval.

Two independent authors each inspect all 203 bounded original input files and all
246 nominal questions from tests/quality/expanded-v2/{corpus.json,truth.json,
PROTOCOL.md,provenance.json,labels-a-width.json,labels-b-width.json}. Read current
contracts in SOURCE-BINDINGS.json and relevant rule/source entries as needed.
Inspect bounded source and public binary structure only. Never execute/import
specimens, install their dependencies, decrypt payloads or export private values.
For an input excluded before reading by the current path contract, retain its
original identity/hash and explain that boundary without displaying its payload.

Determine each question's current applicability from its actual input, nominated
property and documented contract. A missing detection, inaccurate location or
known bad result is not grounds to call a supported input unsupported. Keep
public certificate facts, source API/key references, private-key contents and
keystore containers separate. Keep comment/string/static references separate from
runtime cryptographic operation claims. Retain all original positive, negative,
unsupported and ambiguous labels; produce only an applicability overlay.

Authors must not open any previous applicability review or another author's
current output. Write sanitized per-file and per-question audits and a frozen
review.json only in the assigned private temporary directory. Include actual
reviewer/model identity, timestampUtc, exposure disclosures, corpusSha256,
truthSha256, protocolSha256, exact contractBindings, sourceBased=true,
postObservation=true, historicalMeasurementsSeen (actual access),
otherApplicabilityReviewSeen=false only if true, remainingUnitsReviewed=true
only after every unit was inspected, unresolved, and dispositions with id,
status=unsupported and a concrete source reason. The parent compares both frozen
independent records, preserving both originals and resolving differences from
source. Same-family AI authors do not establish independent gold or population
accuracy. Do not force an exclusion count or copy another author's decisions.

Freeze assessment.json only after both complete matching reviews exist. Bind
exact review bytes and current sources; do not refresh historical review hashes.
Then run offline admission and guarded quality checks. Actual test/CI results,
independent implementation review and exact-main packages/provenance remain
separate publication gates. No full original quality or performance pass follows
from this scope review.
