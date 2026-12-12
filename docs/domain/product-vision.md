# pqc-scan product vision

[日本語](product-vision.ja.md) · [Rationale and examples](nist-product-direction.md) · [Current model](domain-model.md) · [Phase 2 examples](to-be/README.md)

**Agreed on 13 December 2026 · Phase 1** — This document defines the purpose and scope for future requirements. See the [user guide](../../README.md) for available features.

## Purpose

pqc-scan helps organizations identify where and why they use cryptography, plan a transition to post-quantum cryptography (PQC) and verify the results of changes. It supports crypto agility by helping organizations prepare for future changes while preserving security and continuity of operations.

The central concept is a **cryptographic use**. For example, signing a payment instruction and verifying it at a partner are distinct uses even when they share a scheme. Planning the transition requires considering both parties together.

## Decisions the product should support

| Capability | Primary users | Question |
|---|---|---|
| Discover | Developers and operators | Where is there evidence of possible use, and what remains unexamined? |
| Inventory | System owners | Which assets serve which purposes, in which environments and with which peers? What is confirmed? |
| Assess | Security reviewers | What needs to change and by when? Can the organization make that change safely? |
| Plan | Migration and integration leads | Which options fit the use? What blocks them, and which parties and tests are needed? |
| Verify | Operators and testers | What changed and what remains? Where was behavior verified, and what needs reassessment? |

**Assess the need for PQC migration separately from the ability to change.** An urgent migration can depend on a partner. A system already using PQC may still need hardware replacement for the next transition. Support reassessment when policy or deployment changes or when evidence ages.

## Responsibilities

| pqc-scan supports | The organization owns |
|---|---|
| Showing evidence, inspection scope, limitations and gaps | Defining scope and confirming production deployments and partner responses |
| Explaining concerns, priorities, options and prerequisites against applicable policy | Determining applicable policy and deadlines, budget, assignments and project order |
| Comparing evidence before and after a change and explaining test scope and residual risk for reassessment | Authorizing changes, managing keys, testing, deploying, approving exceptions, accepting risk and declaring completion |

## Principles for defensible decisions

- Distinguish observations, declarations, inferences and practical validation. Zero findings or a disappearing record cannot establish safety or completion.
- Separate standards status, applicable deadlines and desired dates. Keep the evidence, scope and evaluation time traceable.
- Keep static inspection local. Do not execute inspected code or resolve dependencies. Endpoint observation requires a separate explicit request and authorization. Collect no private keys or credentials.

## Scope of agreement and open questions

Agreement covers the purpose, five capabilities, responsibilities and decision principles. Use the [problem examples](problem-domain.md) and [current comparison](problem-comparison.md) to explore when records describe the same use, what evidence each change scenario needs and where test results apply. Detailed rules, input fields, formats and implementation choices remain open.

The [November 2026 plan](../product/PRODUCT-VISION.md) and [proposed OSS and enterprise boundary](../product/OSS-ENTERPRISE-BOUNDARY.md) remain available as design history.
