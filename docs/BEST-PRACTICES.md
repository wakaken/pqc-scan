# Best Practices

This document contains normative development guidance for this repository.
Use it for rules contributors should normally follow.
For recurring repository structures and extension styles, see `docs/PATTERNS.md`.

---

## Code Quality

- prefer small, readable functions with minimal nesting
- keep public entrypoints thin and delegate real work to testable helpers
- preserve CLI behavior, output stability, and backward compatibility
- prefer explicit return values for control flow over deep process termination

---

## Testing

- add unit tests for new logic
- add integration tests where behavior crosses module boundaries
- keep tests deterministic
- for CLI code, separate argument parsing, command execution, and process exit so exit codes and output can be tested without spawning a subprocess
- prefer repository-local temporary fixtures and checked-in rule sets so scanner tests remain stable
- for security-sensitive detector paths, use synthetic fixtures and assert both positive detection and masking behavior

---

## Security And Compatibility

pqc-scan collects only information needed for cryptographic asset investigation and PQC migration.
It provides no feature that intentionally acquires, analyzes, stores or outputs secret values such as private keys, symmetric keys or credentials.
Known secret-key paths and keystores must be excluded before opening, with no scan-scope override. Preserve masking for unidentified or embedded secrets.

- validate inputs and avoid exposing secrets
- do not weaken cryptographic checks or compatibility guarantees
- never emit raw private key material or sensitive cryptographic data
- keep report and CLI contracts stable unless the change is explicitly planned and documented

---

## Documentation

- keep agent-facing document references aligned with the actual repository layout
- when renaming or relocating docs, update `AGENTS.md` and related knowledge docs in the same change
- keep this document focused on prescriptive guidance; move reusable repository structures to `docs/PATTERNS.md`
- keep English/Japanese end-user documentation (`README.md`, `README.ja.md`,
  `docs/user/`) factually synchronized when affected behavior changes
- write newly authored or revised developer documentation in English, including
  task prose and docs outside `docs/user/`; preserve commands, identifiers, quoted
  material and historical records in their original form and language
- keep `AGENTS.md` concise: always-on constraints and conditional references;
  verification/completion belongs in `docs/agent/VERIFICATION.md`, storage in
  `docs/agent/STORAGE.md`, report acceptance in `docs/agent/REPORTS.md`
- update affected summaries, owning guides and links together; do not duplicate
  general workflow prompts or create unnecessary process reports

## User-Facing Reports

Follow the [report content and browser rules](agent/REPORTS.md), as required by
[AGENTS.md](../AGENTS.md). Review the rendered first screen for useful findings,
locations and next checks; keep
technical accounting and repeated disclaimers out of the opening.
