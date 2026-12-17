# Glossary · Units of analysis

[日本語](glossary.ja.md) · [Phase 2 review draft](README.md) · [Current terminology and code names](../glossary.md)

These terms complement the current glossary. They name concepts for requirements analysis. Types and storage remain open.

| 日本語 | English | Meaning and boundary |
|---|---|---|
| 暗号利用 | Cryptographic use | One role a system performs for a protected interest in a given environment. Distinguish signing from verification. Count initial send and retry separately even when they share a signer. |
| 署名側 | Signer | The system that creates a digital signature, here the payment provider’s sending application. |
| 検証側 | Verifier | The system that checks the signature against the received content, here the recipient’s intake service. This role is distinct from a staging environment. |
| 利用候補 | Possible use | An operation whose use is unconfirmed. Even a high likelihood does not count as confirmed use. |
| 利用の推定 | Estimated use | Likelihood inferred from call relationships or configuration. Keep separate from confirmation in the target environment. |
| 暗号資産 | Cryptographic asset | An identified algorithm, public key or certificate, potentially shared across uses. |
| 将来の解読リスク（HNDL） | Harvest Now, Decrypt Later | Risk that encrypted traffic collected today is decrypted while its contents still require confidentiality. |
| 保護要件 | Protection need | What needs protection, against what and for how long. Separate confidentiality and signature verification lifetimes. |
| 根拠 | Evidence | Information supporting or contradicting an assertion, with source, scope, time and limits. |
| 観測・申告・推定・検証結果 | Observation, declaration, inference, validation result | What was seen, stated, inferred or tested under specific conditions. Preserve the distinction. |
| 暗号ポリシー | Cryptographic policy | Scoped, versioned criteria adopted by the organization. Standards guidance and organizational applicability differ. |
| 移行必要性の評価 | Migration need assessment | Explains concern and urgency for a use, protection needs and applicable policy at a given time. |
| 移行候補 | Migration option | A potentially suitable scheme or configuration whose suitability still needs checking. |
| 変更シナリオ | Change scenario | A proposed transition from the current configuration of one use, including what must be preserved. Distinct from an authorized project. |
| 変更能力の評価 | Change capability assessment | Examines mechanisms, constraints and validation scope for preserving security and operations in one change. Assess future changes separately for each option. One success cannot establish enterprise-wide crypto agility. |
| 前提条件・阻害要因 | Prerequisite and blocker | A required condition and a known obstacle to meeting it. Unknown support differs from confirmed non-support. |
| 検証範囲 | Validation scope | Environment, configuration, peer, operation and time covered by a check. |
| 残存リスク | Residual risk | A concern remaining after change. Report unverified scope alongside it. Acceptance belongs to the organization. |

**Configuration equivalence review（構成同等性の確認）** — A responsible person confirms that a specific tested condition transfers to another environment. This does not create a test execution in that environment.

**Common ambiguity.** A finding records a rule match. A current `Target` is a review unit within saved input. Neither has guaranteed one-to-one correspondence with a business use. A current `Readiness` of `ready` does not establish a successful deployment.

<a id="v07"></a>

## v0.7 · Reading paths

| 日本語 | English | Meaning and boundary |
|---|---|---|
| 暗号依存関係グラフ | Cryptographic Dependency Graph | A view for following [evidence-backed relationships](domain-model.md#v07) between uses, implementations, schemes and related points. |
| 設定元 | Setting definition | The specific site defining a value, such as ALG in `config.ts` in the [example](object-models.md#v07). Other sites with the same value remain distinct. |
| 方式名検索 | Scheme name search | List sites specifying a scheme across operations. These sites can use different setting definitions. |
| 逆引き | Reverse traversal | Follow incoming relationships to find what references a selected point. Each relationship retains its forward meaning. |
