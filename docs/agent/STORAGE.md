# Storage Policy

## Before generating outputs

- Check free space and existing applicable evidence/caches. State outputs and
  budget briefly in the current chat; no separate storage report is needed.
- Default to 100 MiB of retained reports/logs per task. Explain larger necessary
  outputs, estimated size and retention before generation. Large local jobs need
  estimated additional peak storage plus a 5 GiB reserve; recheck between stages.
  If space is insufficient, reuse valid evidence or already-authorized hosted
  validation; otherwise leave the affected check unfinished.

## Generate and retain less

- Generate only required formats and inputs, using the smallest valid fixture.
  Use `--format all` only for cross-format acceptance or a required harness.
  Do not run every historical corpus/benchmark or override operator holds.
- Reuse compatible build caches sequentially; isolate concurrent writers and
  incompatible toolchains, targets, features, profiles or flags. Run Cargo for
  current source; caches do not prove success. Bind driven binary hashes
  before/after execution and prevent concurrent replacement.
- Keep one canonical copy of each result; reference it in reviews/handoffs.
  Avoid repeated downloads and full caches per retry. Preserve distinct required
  measurements; verify hashes and contents before treating copies as redundant.
- Follow [verification and evidence reuse](VERIFICATION.md). Guidance-only edits
  need static consistency/link/syntax checks, not fresh builds or corpus scans,
  unless executable changes or explicit acceptance criteria require execution.

## Preserve evidence and clean safely

- Keep required source/input/configuration/tool identities, commands/exits,
  assertions, raw measurements, reproduction inputs, diagnostic failure evidence
  and task deliverables. Do not overwrite historical/catalog-bound evidence or
  replace required raw data with summaries/hashes alone.
- After processes exit and evidence is complete, remove only newly created,
  positively identified run-owned disposable intermediates. Record paths and
  cleanup in the existing receipt/chat. If retaining a binary is required, keep
  one copy with its location/hash; required references must remain valid.
- Do not follow symlinks or remove active targets, pre-existing/shared caches,
  other worktrees or historical/other-task artifacts without explicit authority.
- Do not commit/push large generated reports, raw evidence, build outputs,
  archives or browser profiles. Storage savings never waive required coverage,
  measurement protocols or completion gates.
