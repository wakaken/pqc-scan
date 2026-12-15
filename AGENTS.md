# pqc-scan project constraints

Respond in clear, concise and polite Japanese.

`pqc-scan` is a Rust CLI static analyzer of post-quantum cryptography migration
risks. This file is the active project instruction entry point.

## Scope and preservation

- Follow the user's authorized scope and original acceptance criteria. Preserve
  unrelated user edits; do not select old queue work or create tasks automatically.
- Reuse applicable plans and evidence. Small changes need no separate task,
  plan, handoff or process report merely to record work.
- Preserve existing task requirements, plans, reviews and historical evidence.
  Old process references do not reactivate retired instructions.
- No project-wide development harness or review model is prescribed. Do not
  activate pstack or another general workflow without the user's instruction.

## Security and compatibility

- Validate inputs. Never expose secrets, private keys or sensitive cryptographic
  data in logs, diagnostics, snippets or reports; never weaken cryptographic checks.
- Keep scanning static: do not execute scanned files or resolve their dependencies.
  Preserve bounded reads, resource limits, path/symlink boundaries and redaction.
- Preserve CLI/API behavior, external schemas/formats, finding identity, ordering
  and reference integrity. An absent detection is not proof of safety; keep
  unknown, unsupported, failed, partial and complete inspection distinct.
- Obtain human review before high-risk architecture changes, cryptographic logic
  changes without a clear specification, potentially incompatible rule changes
  or storage-format changes.

## Verification and independent review

- Use `rust-toolchain.toml` and the applicable verification requirements below,
  including affected optional features and positive, negative and compatibility cases.
- Executable changes require independent assessment of implementation correctness
  and test adequacy. The author cannot approve their own change. No fixed review
  stages, reviewer-count budget, model assignment or legacy template is imposed.
- Validate final integrated source. Record source/dirty changes, commands,
  configuration, exit results and necessary evidence in the existing chat, PR or
  owning task. Missing, failed or unavailable required checks keep work unfinished.
- Preserve tests, quality thresholds, formal-verification assets, benchmarks and
  source-bound measurements. Do not overwrite historical runs.

## Storage essentials

- Follow [storage policy](docs/agent/STORAGE.md) before generating outputs.
- Reuse applicable evidence and compatible sequential build caches; isolate
  concurrent writers and incompatible feature/configuration combinations.
- Default to 100 MiB of retained reports/logs per task; explain larger necessary
  budgets before generation. Do not commit/push large generated outputs or evidence.
- Remove only positively identified new run-owned disposable intermediates after
  processes exit and required evidence is secured. Historical/catalog-bound files,
  pre-existing caches and other tasks' outputs need explicit cleanup authority.

## Required references by activity

Read affected sections before the activity; reuse unchanged reading within a
session. Restore scope, decisions and evidence from existing records after handoff.

| Activity | Required references |
| --- | --- |
| Any change or completion decision | [Verification and completion](docs/agent/VERIFICATION.md) |
| Product, tests, rules, Cargo, CI, scripts or packaging | [Best practices](docs/BEST-PRACTICES.md), affected [patterns](docs/PATTERNS.md) and [known mistakes](docs/MISTAKES.md) |
| Product behavior, interfaces or design | [Architecture](docs/architecture.md), affected specifications, `README.md`, `README.ja.md` and `docs/user/`; [decisions](docs/DECISIONS.md) for design choices |
| Cryptographic use counts, migration decisions or reassessment | [Domain guide](docs/domain/to-be/development-guide.md) for affected rules and examples. Distinguish agreed goals from current behavior and proposed designs. |
| Rules | Affected `rules/default/*.yml` and [rule validation](docs/rules-reference.md#validation-and-quality-review) |
| Reports or browser acceptance | [Report requirements](docs/agent/REPORTS.md); DOM tests do not replace required rendered observations |
| Documentation or agent guidance | [Documentation practices](docs/BEST-PRACTICES.md#documentation) and [synchronization](docs/PATTERNS.md#documentation-synchronization-pattern) |
| Existing task records | [Record layout](tasks/README.md); original task criteria and evidence remain binding |

@RTK.md
