# Ubiquitous language · ドメイン用語集

Use the preferred names below in requirements. Code spellings identify current representations. The last column connects concepts across the [model](domain-model.md) and [rule register](domain-rules.md).

| 日本語名 | English · code | Meaning | Related concepts |
|---|---|---|---|
| 静的検査 | Inspection · `ScanDocument` (result) | One scoped evaluation of local inputs | Selected file, coverage, inventory |
| 検査範囲 | Inspection scope · `InspectionScope` | Root and policies defining eligible inspection | Selection, coverage |
| 選択ファイル | Selected file · `selected_files` | File admitted for inspection before the inspection read | Scope, file disposition |
| 除外 | Exclusion · `excluded_enumerated_files` | Enumerated file omitted by policy. Unenumerated population remains uncounted | Scope, selection |
| 検出器の結果 | Detector outcome · `DetectorOutcome` | Status and available evidence from a detector. Errors can occur outside this result | Detection, observation |
| ファイル検査区分 | File disposition · `FileDisposition` | Single final category for a selected file | Detector outcome, coverage |
| 検査状況 | Coverage · `CoverageSummary` | Counts and aggregate inspection status within scope | File disposition, diagnostics |
| 検査状態 | Inspection status · `InspectionStatus` | Complete within scope, partial, failed or unknown | Coverage, exit policy |
| 診断情報 | Diagnostic · `ScanDiagnostic` | Safe reason and stage explaining an inspection limitation | Coverage |
| 検出ルール | Detection rule · `Rule` | Matching criteria with category, risk, confidence and severity | Detection, knowledge |
| 検出 | Detection · `Detection` | Rule hit at a location before normalization | Rule, evidence |
| 検出根拠 | Evidence · `Evidence` / `SafeEvidence` | Supporting information. Finding evidence and inventory evidence have different allowed fields | Detection, observation |
| 検出結果 | Finding · `Finding` | Normalized record for review and threshold checks | Detection, recommendation |
| リスク分類 | Risk · `Risk` | Rule's classification of the concern | Rule, finding |
| 信頼度 | Confidence · `confidence` | Rule-supplied heuristic used in severity adjustment | Rule, severity |
| 重大度 | Severity · `Severity` | Ordered finding level from info through critical | Finding, threshold |
| 推奨対応 | Recommendation · `RecommendedAction` | Guidance attached to a finding | Finding, knowledge |
| 暗号資産・検出根拠レポート | Inventory · `NativeScan` | Optional run-scoped record of assets, observations and links | Association, comparison |
| 観測 | Observation · `Observation` | Method-specific record with target, assurance and stated usage | Asset, occurrence key |
| 観測の確からしさ | Assurance · `assurance` | What the method supports about this observation | Observation, limitations |
| 暗号資産 | Asset · `CryptoAsset` | Identified inventory record, including algorithms, public keys and certificates | Identity basis, relation |
| アルゴリズム仕様 | Algorithm specification · `AlgorithmSpec` | Identifier, purpose and parameter information | Asset, technical facts |
| 証明書 | Certificate · `certificate` | Public certificate identified using DER bytes | Subject key, signature algorithm |
| 公開鍵 | Public key · `public_key` | Key identified using public SubjectPublicKeyInfo (SPKI) | Certificate, key algorithm |
| 依存関係の根拠 | Dependency facts · `DependencyFacts` | Declaration, lock resolution or supplied version claim with provenance | Asset, observation |
| 検出結果との対応 | Association · `LegacyAssociation` | Indexed link from a finding to observation IDs | Finding, inventory |
| リポジトリ識別範囲 | Repository scope · `repository_scope` | Explicit non-secret project label for correspondence | Occurrence key, comparison |
| 出現箇所の照合キー | Occurrence key · `occurrence_key` | Optional key for comparing eligible observations between runs | Repository scope, change |
| 棚卸し比較 | Comparison · `DiffReport` | Differences in reported assets and occurrences plus drift and limitations | Inventory, change |
| 差分 | Change · `RecordChange` | Correspondence status with before and after IDs and reasons | Comparison |
| 暗号知識 | Knowledge snapshot · `KnowledgeSnapshot` | Selected, versioned offline package of definitions and guidance | Rule, assessment |
| スキャン時の助言評価 | Scan policy assessment · `policy::AssessmentReport` | Separate inventory assessment under a selected review profile | Inventory, policy context |
| エンドポイント観測 | Probe attempt · `ProbeCommand` (request) | Explicit TLS, SSH offer or SSH key exchange attempt | Saved evidence |
| 保存済み証拠 | Saved evidence · `SavedEvidence` | Validated view of one selected input with its identity | Target, input digest |
| 評価対象 | Target · `migration::Target` | Review unit within one saved input | Technical facts, decision |
| 移行評価の前提情報 | Migration context · `MigrationContext` | Scoped operator declarations and bindings | Target, claim |
| 申告 | Claim · `ResolvedClaim` | A scoped answer with provenance and freshness after resolution | Context, decision |
| 移行評価 | Migration assessment · `MigrationAssessment` | Time-specific review of saved evidence with optional claims | Knowledge, decisions |
| 移行判断 | Decision · `migration::Decision` | Target-specific conclusion with reasons, missing inputs and next action | Target, candidate |
| 緊急度 | Urgency · `Urgency` | Time priority for review or migration | Decision |
| 情報の充足状況 | Information · `Information` | Whether inputs suffice, conflict or remain incomplete | Claim, decision |
| 移行準備状況 | Readiness · `Readiness` | Support indicated by applicable prerequisites | Claim, candidate |
| 移行候補 | Candidate · `Candidate` | Purpose-specific option requiring validation | Prerequisite, action |
| 次の行動 | Action · `migration::Action` | Decision-specific next step and relevant blockers | Decision, candidate |

## Terms that need qualification

- **Scanned** in `ScanSummary.scanned_files` means selected. Use read-success counts for readable files. **Complete** must name the detector or the aggregate scope.
- **Native** and **inventory** can refer to the same internal record. Use inventory for the current user-facing file. The flat CBOM and the CycloneDX CBOM are separate projections.
- **Scope** can mean selection policy, repository correspondence or the systems and targets covered by a declaration. Specify which one.
- **Target** may mean a file location (`NativeTarget`), a network endpoint, an assessment unit or a desired migration configuration (`migration_target`).
- **Assessment** needs a qualifier. `scan.assessment.v2.json` and `migration.assessment.v2.json` answer different questions. A scan recommendation is also distinct from a migration action.
- **Unknown** is local to an axis. Unknown inspection status, unresolved correspondence, missing knowledge and unknown readiness do not imply one another. An operator's explicit unknown can carry information that an omitted answer lacks.
