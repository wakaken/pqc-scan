# U · Decisions people need to make

[日本語](use-cases.ja.md) · [Phase 2 review draft](README.md) · [Contexts](context-map.md) · [Examples](object-models.md)

Arrows connect roles to goals. One person may hold several roles. UC denotes a proposed goal. [U](../use-cases.md) describes current capabilities.

```mermaid
flowchart LR
  A[Developer or operator] --> U1([UC1 Find inspection gaps])
  B[System owner] --> U2([UC2 Explain actual use])
  C[Security reviewer] --> U3([UC3 Prioritize migration])
  C --> U4([UC4 Assess ability to change])
  D[Integration lead] --> U5([UC5 Choose the next action])
  E[Tester or operator] --> U6([UC6 Verify the outcome])
  E --> U7([UC7 Explain a changed assessment])
  classDef goal fill:#e2f4eb,stroke:#36735a,color:#143b2a
  class U1,U2,U3,U4,U5,U6,U7 goal
```

| Goal and capability | Trigger | Decision support | When evidence falls short | Contexts and examples |
|---|---|---|---|---|
| UC1 · Discover | No findings | Scope, exclusions and failures | Preserve unexamined scope and reasons | C2 · EX1 |
| UC2 · Inventory | Several records name the same scheme | Use-to-asset links, sources and assurance | Surface uncertain attribution and conflicts | C2, C3 · EX2, EX3 |
| UC3 · Assess | A deadline or protection need emerges | Purpose, applicable policy, date and reasons for urgency | Explain unresolved applicability or timing | C1, C3, C4 · EX2, EX4, EX7 |
| UC4 · Assess | Consider an alternative | Mechanisms, dependencies and demonstrated scope per configuration | Separate unsupported from unknown | C3, C4, C5 · EX2, EX5 |
| UC5 · Plan | Urgent work is blocked | Options, contacts, tests and next action per use | Identify the questions needed for a decision | C4, C5 · EX2, EX5 |
| UC6 · Verify | Test or deployment ends | Tested scope and result, residual uses and comparison limits | Mark untested or incomparable scope | C3, C6 · EX3, EX6 |
| UC7 · Verify | Check a past decision or assess policy changes | Reproduce the original, reassess under changed conditions and explain differences with evidence | Identify missing inputs and investigation needed for comparison or reproduction | C1, C4, C6 · EX7 |

UC3 and UC4 are independent. Urgency leaves feasibility open. UC6 and UC7 separate a change in deployment from a change in judgment.
