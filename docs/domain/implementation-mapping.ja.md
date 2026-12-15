# 実装との対応表と未決事項

[English](implementation-mapping.md)

**調査の基準**は `develop` の `d5006fbf290ec140f73575a21c256e82e9987cc9` です。ワークスペース、[プロジェクトの制約](../../AGENTS.md)、[アーキテクチャ](../architecture.md)、[英語版](../../README.md)と[日本語版](../../README.ja.md)のガイド、仕様書、テストコードを静的に調査しました。既存テストは何を検証する意図があるかを示す根拠です。特定の実行ファイルの動作を保証するものではありません。

## 現在の責務

[ユースケース](use-cases.ja.md)と[モデル](domain-model.ja.md)の ID を手掛かりに、[ルールとテストの該当箇所](domain-rules.ja.md)をたどれます。1つの概念が複数の型にまたがることもあります。表のリンクは、判断を行う箇所や処理をつなぐ箇所を指します。

| 概念とルール | コード上の起点 | 責務とその範囲 |
|---|---|---|
| U1–U2 · D1 · R01–R02 | [ScanSelection](../../crates/pqc_scan_core/src/file_selection.rs), [walk_repository_detailed_with_scope](../../crates/pqc_scan_core/src/walker.rs), [ScanConfig](../../crates/pqc_scan_core/src/model.rs) | 検査対象のパスを決め、除外を記録します。ファイルシステムの探索方法は実装上の選択です。選択されたファイルでも読み込みに失敗することがあります。 |
| U1, U7 · D1 · R03–R05 | [RuleSet](../../crates/pqc_scan_rules/src/lib.rs), [Detector](../../crates/pqc_scan_core/src/lib.rs#L46), [default_detectors](../../crates/pqc_scan_detectors/src/lib.rs), [Detection と Finding](../../crates/pqc_scan_core/src/model.rs#L42) | ルールは一致条件を定めます。検出器は検出や詳しい検査結果を返します。正規表現や構文解析は根拠を集めるための手段です。 |
| U1 · D1 · R04–R05 | [normalize_findings と make_finding_id](../../crates/pqc_scan_core/src/pipeline.rs#L904), [adjusted_severity](../../crates/pqc_scan_core/src/risk.rs), [annotate_findings](../../crates/pqc_scan_core/src/recommendation.rs#L166) | 検出結果を識別し、重複を除き、重大度を決め、推奨対応を付けます。推奨内容にはリポジトリから得た情報も影響します。 |
| U2 · D1 · R06 | [inspect_file、FileOutcome と FileDisposition](../../crates/pqc_scan_core/src/pipeline.rs#L492), [CoverageSummary::finish と ScanDocument](../../crates/pqc_scan_core/src/diagnostic.rs#L399) | 処理中にファイル単位の区分を決めて集計します。ScanDocument は従来の ScanResult、検査範囲、検査状況、診断情報、任意の棚卸し結果を保持します。ファイル別の全履歴は保存しません。 |
| U3 · D1 · R07 | [scan_cmd_with_knowledge_and_progress と ExitStatus](../../crates/pqc_scan_cli/src/main.rs#L367), [write_document_reports_with_receipts](../../crates/pqc_scan_report/src/lib.rs) | 指定された出力の後で CLI が終了条件を判定します。出力形式は書き込み処理が担います。評価方針による判断とプロセスの終了状態は別の意味を持ちます。 |
| U4 · D2 · R08–R09 | [ObservationDraft と Observation](../../crates/pqc_scan_core/src/observation.rs), [NativeScan::build_internal と validate](../../crates/pqc_scan_core/src/inventory.rs), [associate](../../crates/pqc_scan_core/src/compat.rs#L46), [native_id](../../crates/pqc_scan_core/src/identity.rs) | 型で表した事実と、領域ごとに区別した識別子、対応関係を組み立てます。従来の検出結果 ID から観測 ID は決まりません。 |
| U4 · D2 · R10 | [AlgorithmAssessment](../../crates/pqc_scan_core/src/assessment.rs), [policy::evaluate_with_knowledge](../../crates/pqc_scan_core/src/policy.rs#L633) | スキャン時の評価は AssessmentContext と棚卸し結果を使い、別の AssessmentReport に結果をまとめます。 |
| U5 · D2 · R11 | [parse_inventory、compare と moves](../../crates/pqc_scan_core/src/diff.rs), [diff コマンド](../../crates/pqc_scan_cli/src/diff_command.rs) | 比較できるかを検証し、差分と照合できなかった記録を区別して、移動候補を示します。 |
| U6 · D3 · R12–R13 | [SavedEvidence と InputFormat](../../crates/pqc_scan_core/src/migration/mod.rs), [棚卸し結果からの抽出](../../crates/pqc_scan_core/src/migration/native.rs), [プロトコル記録からの抽出](../../crates/pqc_scan_core/src/migration/runtime.rs) | 上限を設けて入力を読み込み、評価対象を取り出します。1つの入力に複数の技術的な役割が含まれることがあります。 |
| U6 · D3 · R13–R15, R19 | [generate_context](../../crates/pqc_scan_core/src/migration/generation.rs), [MigrationContext::bind](../../crates/pqc_scan_core/src/migration/context.rs), [decide と validate_references](../../crates/pqc_scan_core/src/migration/decision.rs) | 申告した事実と有効期間を選択した入力に結び付け、指定時点で評価し、参照関係を MigrationAssessment に保持します。 |
| U7 · D1/D3 · R16 | [KnowledgeSnapshot::load](../../crates/pqc_scan_knowledge/src/loader.rs), [KnowledgeCommand](../../crates/pqc_scan_cli/src/knowledge_command.rs), [暗号知識の出所](../../crates/pqc_scan_cli/src/knowledge_provenance.rs) | 版の検証と選択、パッケージの比較、承認済みの既定ルールの出力を行います。出力記録には評価の根拠が残ります。KB の比較と U5 の棚卸し比較は対象が異なります。 |
| U8 · D3 · R17 | [ProbeCommand](../../crates/pqc_scan_cli/src/probe_command.rs), [接続先の許可方針](../../crates/pqc_scan_core/src/target_policy.rs), [TLS](../../crates/pqc_scan_probe_tls/src/lib.rs) and [SSH](../../crates/pqc_scan_probe_ssh/src/lib.rs) | プロトコルごとの実装が有効な機能に応じて証拠を収集します。収集機能がないビルドでも保存済みの記録は読み込めます。 |
| U1, U4, U6 · D2/D3 · R18 | [依存関係の検出器](../../crates/pqc_scan_detectors/src/dependency_detector.rs), [DependencyOrigin](../../crates/pqc_scan_core/src/observation.rs#L240), [native::project](../../crates/pqc_scan_core/src/migration/native.rs#L13) | 情報源に記載された内容を保持します。依存関係の根拠だけからアルゴリズムは選べません。 |
| U1, U6 · D1/D3 · R20 | [serve::handle](../../crates/pqc_scan_cli/src/serve.rs#L179), [serve_migration](../../crates/pqc_scan_cli/src/serve_migration.rs), [assess コマンド](../../crates/pqc_scan_cli/src/assess_command.rs) | ループバック接続の UI がセッションとプレビューを管理します。ブラウザーも CLI も保存済み証拠を使います。HTTP と CLI オプションの解析はそれぞれのインターフェースの責務です。 |

## 確認した相違点と改善案

現行の振る舞いと今後の提案を分けて示します。ここに挙げた提案だけを根拠に実装の振る舞いを変更することはできません。

| 確認したこと | 影響 | 推奨案と理由 |
|---|---|---|
| [重大度の説明](../architecture.md#L359)には秘密鍵の証拠を最高重大度にする記述が残っています。[機能廃止の説明](../architecture.md#L296)と R01、R05 では、該当パスを除外し、専用の検出器を廃止しており、一律に重大度を引き上げる処理もありません。 | 古い記述を要求として扱うと、秘密鍵の収集を再導入するおそれがあります。 | R01 と R05 を現状の基準にします。機密情報の保護を維持するため、古い記述は別途修正することを推奨します。 |
| [棚卸しの仕様](../architecture/INVENTORY-REPORT-V1.md#L5)には従来のレポート6件とあります。[現行の出力一覧](../user/REPORTS.ja.md)では、ルールの説明と暗号知識の出所を含めて標準ファイルは8件です。 | 従来の出力だけを全出力とみなすと2ファイルが漏れます。 | どの出力群を指すか明示してファイル名を比較します。棚卸しファイルの出力には明示指定が必要なことも示します。 |
| D1 は選択ファイルを個別に表しますが、[ScanSummary](../../crates/pqc_scan_core/src/model.rs#L120)と検査状況が示すのは集計値です。`scanned_files` は読み込みの成否が決まる前の件数です。 | 利用者は集計値から各ファイルの全履歴を復元できません。 | 要求仕様では選択、読み込み成功、失敗を区別します。互換性のため既存フィールド名は保持します。 |
| D2 は資産 ID と観測 ID を区別しますが、実装はいずれも文字列です。関連の役割も文字列で表し、検証処理では参照先の存在を確認します。 | 実在する別の資産を誤って参照しても、存在確認だけでは見逃す可能性があります。 | 公開鍵を共有するテストで、関連の役割ごとに意図した資産を参照するか検証します。同種の誤りが繰り返される場合は内部の型を分けることも検討します。 |
| D1 の正規化では、リスク判定関数を呼ぶ前に表示用テキストの参照を例外扱いします。[パイプライン](../../crates/pqc_scan_core/src/pipeline.rs#L932)は表示用の文言も組み立てます。 | リスク判定モジュールだけを見ると、出力の重大度に影響する判断を見落とします。 | R05 には両方の実装箇所を残します。いずれかを変更する前に、表示用の文脈と実行コードの文脈を併せて検証します。 |

## 今後の要求分析で決めること

以下は**未決事項**です。推奨案は利用者の意図として確定していません。

1. **複数回の実行をまたぐ識別情報をどのシステムで管理するか。** R11 では識別範囲を指定して記録を照合できます。R13 では申告が保存済み入力の正確なバイト列に結び付いています。移動先が曖昧な場合、範囲が変わった場合、申告が古くなった場合の方針が承認されるまでは、再スキャン後に明示的に関連付け直す運用を推奨します。あるシステムの申告を別のシステムに引き継ぐ誤りを防ぐためです。
2. **すべてのファイルについて検査区分の理由を説明できるようにするか。** 現在は集計値と機密に配慮した診断情報から全体の検査状況を説明できます。具体的な監査用途に基づいてパスの保護、記録量の上限、保存期間が決まるまでは、現行仕様の維持を推奨します。ファイル別の履歴を公開すると、出力仕様や必要な資源が変わります。
3. **助言評価の結果を CI の合否条件にするか。** R07 と R10 では、助言評価が不合格でもプロセスが成功する場合があります。証拠の不足、移行の阻害要因、実行エラーをどう扱うかが決まるまでは、判定を分けておくことを推奨します。評価方針の変更で既存の自動処理が意図せず失敗するのを防ぐためです。

## 相互確認と保守

- **S → U**　[システム関連図](system-context.ja.md)は開発者と CI の目的 U1–U3、移行の検討担当者の U4–U6、保守担当者の U7、許可を受けた実施者の U8 に対応します。レポート利用者は出力を受け取ります。公開や本番導入まで行うユースケースはありません。
- **U → D → O**　[目的ごとの行](use-cases.ja.md)から、担当する[モデル](domain-model.ja.md)と[具体例](object-models.ja.md)を参照できます。O1–O2 は検査状況と終了条件、O3–O4 は資産の共有と実行間の照合を区別します。O5 は独立した3回の評価を比較します。O6–O8 は関連付けの拒否、KB の承認、観測の拒否を確認します。O9 は評価方針による判断とプロセスの成功を区別します。
- **D → R → テスト**　各[ルール](domain-rules.ja.md)には仕様、実装、テストを示しています。R09 の参照先テストは、モデルが表す関連のうち参照先の存在までを確認しています。R06 には、検出ゼロ件で完了した検出器と未対応の検出器が同じファイルに対して混在する例を追加することを推奨します。期待値は部分成功のファイルが1件、検出結果がゼロ件、全体の検査状態が部分成功です。この組み合わせを直接確認する専用の検証式は確認できませんでした。
- **用語**　[用語集](glossary.ja.md)では、検査範囲とリポジトリ識別範囲、2種類の評価、対象を識別する単位の違いを整理しています。

**プラン作成時の使い方**として、まず U で示す目的と影響する R の ID を特定します。具体例を1つと、それに隣接する条件の例を選び、それぞれについて現行の結果と利用者が望む結果を分けて記録します。変えてはいけない点、業務上の未決事項、変更前後の違いを判別できるテストの検証式を明示します。変更が承認されたら、関連する図、用語、ルール、具体例を対象テストと一緒に更新します。意味が変わらない ID は維持し、実際の変更には[検証ガイド](../agent/VERIFICATION.md)を適用します。
