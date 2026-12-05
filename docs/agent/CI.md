# CI and required checks

`pqc-scan.yml` always reports the `quality` check for PRs, main/develop pushes
and manual runs. It does not use workflow-level path filters. Only GitHub
Actions (app ID 15368) may satisfy the required check on main and develop.
The applied policy is `.github/branch-protection.json`: branches must be current,
changes must use a PR, administrators are included, and force pushes/deletions
are disabled. No additional human approval count is imposed by that policy.
Repository guidance still requires independent review for executable changes.

## Change selection

- PRs changing only Markdown under `docs/`, `prompts/`, `.agents/`, the root
  README pair, AGENTS/SECURITY or `tasks/README.md` use the documentation path.
- Changes to fenced examples require full validation. Mermaid/text/plaintext
  blocks are treated as prose. Nested or ambiguous fence syntax is conservatively
  treated as executable. Empty, mixed or unrecognized change sets use full
  validation; an invalid classification fails the final gate.
- Documentation checks validate UTF-8, conflict markers, closed fences, changed
  file whitespace and local inline-link destinations outside code blocks.
  External URLs, heading anchors, translated meaning and inline command examples
  still need review. Runtime acceptance remains required when applicable; use a
  full manual run if prose changes affect execution requirements.
- The classifier uses the PR's exact base/head revisions and Git merge base.
  Deleted paths and both sides of renames are included. It never executes examples.
- Full PRs retain preflight, default/all-feature Rust checks and the selected
  Python checks. Pushes run self-scan; manual runs run both full checks and scan.
- `quality` checks classification and every expected result, rejecting failures,
  cancellations, missing jobs and unexpected skips. Performance and isolated
  protocol checks remain held; a passing gate does not claim those were run.

## Self-scan identity

Build the release CLI once, execute `target/release/pqc-scan` directly, then
verify its SHA-256 remains unchanged. Keep the binary digest, source revision,
input inventory, raw SARIF, filtered SARIF and review audit together. A hash
identifies bytes; it does not prove safety or correctness. Never update reviewed
expectations merely to make a changed-source check pass.

## Applying branch policy

After reviewing and testing the policy, apply `.github/branch-protection.json`
to main and develop using GitHub's branch-protection API. Read back both settings
and verify strict checks, app identity, PR requirements and administrator coverage.
The JSON is the desired policy; changing the file alone does not change GitHub.

Documentation-only validation runs also exercise the required final gate.
