# Task Queue

Task definitions are stored in `<ID>/task.yaml`, where `<ID>` is the three-digit
task number. The YAML `id` must remain a string matching its directory name.

Existing record status vocabulary (not a required execution sequence):

pending → planned → in-progress → review → done

Optional status:

- blocked
- cancelled

Example:

tasks/001/task.yaml

Plans, results and reviews belong beside `task.yaml`. Keep measured data, logs,
images and archives under the task's `evidence/` directory, retaining original run
subdirectories and historical contents. An unstarted task needs only its definition.
Version roadmaps remain in `docs/roadmap/`; records without a single owning task
remain in `docs/records/` outside task directories.

The compatibility link `docs/records/task043-maintainability-20261112` resolves to
`tasks/043/evidence/task043-maintainability-20261112` so the unchanged integration
evidence can retain its original relative link. It is not a second copy of the evidence.

Read task definitions only from `tasks/<ID>/task.yaml`; do not recursively treat
YAML files inside `evidence/` as current definitions. Discovering or validating
pending definitions does not authorize executing them or changing their status.

Paths in task YAML fields and commands are relative to the repository root;
run those commands from that root unless explicitly stated otherwise. Markdown
links are relative to the containing document. Historical paths and commands
inside evidence describe their original run and must not be rewritten.

The confined source snapshot includes direct task definitions and this guide,
while task plans, results, reviews and `evidence/` remain outside build inputs.
This snapshot boundary does not exclude those files from repository self-scans;
self-scan expectations require individual review and exact source/result bindings.

Historical-only directories `089` and `090` retain evidence without a current
`task.yaml`. Task-discovery validation permits that known layout only when the
directory contains exactly one real `evidence/` directory. A present definition
is always validated; other missing definitions, additional entries and symlink
substitutes remain errors. Nested evidence is never parsed as a task definition.

## Task Definition Fields

- id
- title
- type
- priority
- status
- owner
- description

Existing `implementation_steps` describe ordered work within a task; steps
have no separate stored lifecycle status. Add acceptance criteria and evidence required
by the selected task without changing historical definitions merely to add fields.

## Retired workflow and record compatibility

[AGENTS.md](../AGENTS.md) defines current project constraints. The custom lifecycle,
restart loop and fixed review process are retired permanently; the status
vocabulary and file layout above remain compatible with existing records.
New work does not automatically require a numbered YAML task or the historical
pending-to-done execution sequence.

When explicitly working on an existing task, retain its original acceptance
criteria, dependencies and evidence. A `done` record still requires final-source
validation; blocked and cancelled remain distinct from completion. Do not rewrite
past status transitions, owner labels, reviews or measurements. Retiring a process
does not select queue items, reopen cancelled tasks or change task status.
The retired [lifecycle guide](../docs/TASK-LIFECYCLE.md) is historical reference
only; links to it do not reactivate its process.

Record evidence in the owning task when one exists. Otherwise use the current
chat or PR; do not create a task solely for review metadata.
