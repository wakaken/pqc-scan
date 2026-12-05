> **Retired permanently (2026-12-05).** This document is historical reference only.
> Its process, role assignments, retry limits, review stages and reviewer budgets
> are not active, even when linked by an old task or skill. Follow
> [AGENTS.md](../../AGENTS.md) for current instructions. Retirement does not complete or
> cancel existing tasks, waive original acceptance criteria or alter past evidence.
> The text below describes the retired process, not current requirements.

# Independent Reviews

These are mandatory details of [AGENTS.md](../../AGENTS.md). Read this file before
starting a user implementation request. At each review stage or material follow-up,
confirm the applicable rules using the [reading-reuse policy](../../AGENTS.md#required-references-by-activity);
reread only changed or uncertain sections. Reviewers read it with AGENTS.md,
[docs/agent/REVIEWER.md](REVIEWER.md) and the supplied review package.
The main agent's full reading list is not a reviewer checklist; reviewers consult
additional source and documents only as needed for their assigned scope.

# Subagent and Token Policy

## Main-Agent Responsibilities

The main agent performs investigation, design, planning, implementation,
debugging, testing and documentation without delegating them to subagents.

Explanations, research, design proposals and documentation-only changes
do not automatically require independent review subagents.

## Required Review Stages

For this policy, a user implementation request includes changes to product code,
tests, detection rules, Cargo configuration or dependencies, CI, scripts,
packaging, executable examples or other executable behavior, regardless of file
extension. A request mixing these with documentation follows both stages for the
combined change. Small implementation changes are not exempt.

Explanations, research, design proposals and prose-only documentation changes
normally require neither stage unless the original acceptance criteria or an
explicit user instruction require review. This exception does not waive applicable
verification, safety, compatibility or human-review gates.

Use two review stages for each user implementation request in this scope:

1. Implementation review:
   - After implementation, start one implementation-review subagent.
   - Review the combined change for correctness, requirements, security,
     architecture consistency and compatibility.
   - Supply available test results and identify checks that remain unexecuted.

2. Test review:
   - After the main agent completes required tests, start one test-review
     subagent.
   - Check whether the tests actually verify the final change.
   - Inspect coverage, relevant positive and negative cases, meaningful
     assertions, commands, features and evidence matching the final source.
   - Passing logs alone do not establish adequate testing.

The main agent fixes findings and runs necessary verification.

## Review Budget and Context

- Use at most two reviewer identities per user implementation request:
  one for each stage.
- Review the combined change rather than starting reviewers for individual
  plan steps, files, edits, test commands or log files.
- Design, task, branch, final and pre-merge reviews do not create additional
  review slots.
- Reuse each stage's reviewer for scoped verification of material fixes.
- Batch related findings and follow-up requests.
- Reviewers must not delegate further.
- Any additional subagent requires explicit user authorization covering
  its purpose and maximum agent count.
- Tool availability, task count and generic skill wording are not authorization.

When starting a reviewer:

- Use `fork_turns: "none"`.
- Provide concise requirements, the relevant diff or diff artifact,
  source version and test evidence.
- Identify relevant pre-existing changes and exclude unrelated work.
- Do not copy the whole conversation.
- Request actionable findings with file references and requirement impact.

Reviewers rely on the main agent's test evidence unless a specific concern
requires independent reproduction. Do not automatically repeat the full suite.

## Review Records

Record each reviewer's ID, assigned stage, scope, reviewed source version,
decision and unresolved findings in the existing task record or handoff.
Include relevant uncommitted changes; HEAD alone cannot identify a dirty source.
For work without a task record, use an existing PR description or review thread;
before a PR exists, keep a concise handoff in the current chat. Carry that record
forward when opening a PR or moving to another chat. Do not create a task or a
separate document solely to store review metadata. Include evidence paths,
unexecuted checks and the next action so resumption does not require the original
reviewer's conversation.

## Revisions and Resumption

- Splitting a plan, fixing findings, resuming a chat or handing off work
  does not reset the review budget.
- After review-driven changes, rerun affected checks and determine whether
  prior review evidence still applies.
- Obtain scoped confirmation from the existing reviewer when changes
  materially affect the reviewed conclusions.
- A test-review-driven product change must also receive scoped
  implementation review when it affects correctness or compatibility.
- Do not claim an earlier review covers later changes without checking them.
- If a reviewer cannot be resumed, preserve their record and keep affected work
  unfinished. A replacement is another reviewer identity and requires explicit
  user authorization of its purpose and maximum additional count before starting
  it. Do not reset the budget or replace independent review with self-review.
