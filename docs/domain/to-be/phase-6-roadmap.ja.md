# Phase 6 · 暗号利用を軸にした実装ロードマップ

[English](phase-6-roadmap.md) · 承認済みの実装順です。<br/>
2026-12-13 · `codex/domain-model-baseline` · `8ba0789`

01から始めます。通常送信と再送が共通関数を使う例で、何を数えるかを先に検証します。現行の Target は保存入力内の選択単位です。入力のダイジェストや行番号だけでは業務処理の同一性を示せません。

## 進め方と判断が必要な時点

[製品ビジョン](../product-vision.ja.md)と[モデル](domain-model.ja.md)に沿い、[差分調査](../gap-analysis.ja.md)の対応2件は02で保護し、一部11件・未確認2件を段階的に扱います。調査基準の `d5006fbf` から今回の基準まで crates に変更はありません。対応状況は試験結果を意味しません。

**01 → 02 → 03 → 04 →〔05 → 06 と 07 → 08 → 09〕→ 10 → 11**。02は独立して着手でき、04以降の二系列はどちらを先に進めても構いません。各単位はレビュー可能な差分の提案です。01〜10は内部の検証範囲で、複数単位にまたがるSCは該当部分を検証します。製品での合格は11で判定します。

[承認済みの設計方針](architecture.ja.md)に従い、C1〜C6は責務の区分として使います。下記の core、cli、report は各 pqc_scan_* クレートの src、M は core/migration です。リンクは変更・回帰確認の起点です。新規クレート、共通基盤、自動呼び出し解析、全言語対応を前提にしません。

| 判断時点 | 未決事項と、決まるまでの扱い |
|---|---|
| G1 · 03の実入力・04の履歴設計前 | 誰が処理と根拠を結ぶか、推定段階、反証の解決者、環境横断の集計、実行間の照合・長期識別、保存対象を確認します。明示した同一評価内の例で進め、曖昧な対応は保留します。 |
| G2 · 05、06の実データ適用前 | 自動推定方法、秒と暦月の換算、月末以外の扱い、HNDLの定性区分と閾値を確認します。例の24か月や10年を既定値にせず、不足時は該当計算を保留します。優先順位を固定点数で決めません。 |
| G3 · 08の環境間適用前 | 同等性の必須記録、確認者、構成差分、期限・再確認条件を確認します。試験例では明示された条件だけを使います。 |
| G4 · 保存・外部連携を実装する前 | 04で必要な記録を洗い出し、10の永続化や11の前に保持期間、上限、版管理、追加入出力の要否と互換性をレビューします。承認まではメモリ上の例に限定し、製品受け入れは未完了とします。 |

高リスクの構成変更、仕様が不明な暗号処理、互換性に影響し得るルール、保存形式の変更は着手前に人間のレビューを受けます。未決事項に依存する条件は合格に含めません。

## 実装単位

### 01 · 共有関数と署名の内訳

M1 · C3 · 前提 —<br/>
DR-USE-002 DR-USE-004 · DT04 DT17 · SC04

[`M/mod.rs`](../../../crates/pqc_scan_core/src/migration/mod.rs), [`M/context.rs`](../../../crates/pqc_scan_core/src/migration/context.rs), [`M/native.rs`](../../../crates/pqc_scan_core/src/migration/native.rs)

- **目的と再利用**　SavedEvidence と bind の照合を維持し、明示した業務処理・呼び出し元・修正箇所・根拠を一評価内で多対多に結ぶ。必要なら非公開の attribution に限定する。
- **テスト**　架空入力で単独署名の検出3件、共通関数の2件、両例を組み合わせた3件を試す。順序反転、重複、呼び出し元不明、別入力・欠落・異種IDも試す。
- **完了条件**　単独は1利用、共有は2利用・修正1か所。各利用から全内訳を安定順で引ける。元記録は不変。不明なら件数を保留し根拠を残す。不正参照は秘匿して拒否する。

### 02 · 検査範囲と資産の回帰防止

M1 · C2/C3 · 前提 —<br/>
DR-DISC-001 DR-ASSET-001 · DT01 DT02 · SC01 SC02

[`core/pipeline.rs`](../../../crates/pqc_scan_core/src/pipeline.rs), [`core/diagnostic.rs`](../../../crates/pqc_scan_core/src/diagnostic.rs), [`core/inventory.rs`](../../../crates/pqc_scan_core/src/inventory.rs)

- **目的と再利用**　CoverageSummary、証明書DERと鍵SPKIの識別、subject_key を使い、既存テストを補う。
- **テスト**　読取失敗から再検査して両回ゼロ件。除外・非対応・一部検査も比較。鍵共有と方式名だけの一致を対比し、K1だけ更新する。
- **完了条件**　失敗理由と完了範囲が残り、安全を断定しない。共有時だけ証明書2件から同じ鍵1件を参照でき、逆引きできる。K2に更新を波及させない。

### 03 · 独立した利用と本番確認

M1 · C3 · 前提 01 + 02<br/>
DR-USE-001 DR-USE-003 · DT03 DT05 · SC03 SC05

[`M/context.rs`](../../../crates/pqc_scan_core/src/migration/context.rs), [`M/decision.rs`](../../../crates/pqc_scan_core/src/migration/decision.rs), [`M/mod.rs`](../../../crates/pqc_scan_core/src/migration/mod.rs)

- **目的と再利用**　申告の範囲と鮮度を引き継ぎ、処理・役割・環境・構成別に推定根拠と確認状況を分ける。場所不明の申告も保持する。
- **テスト**　通常送信だけ変更。静的検出3件に運用確認、廃止確認、設定不明を付け、廃止確認を外す。計画中、期限切れ、矛盾も試す。
- **完了条件**　2利用を維持し再送は不変。3検出を保持し利用確認済みは1件。確認を外すと廃止は未確認に戻る。推定だけで確定しない。相手の評価は07で確認する。

### 04 · 評価条件と移行の必要性

M2 · C1/C4/C6 · 前提 03<br/>
DR-NEED-001 DR-NEED-002 DR-DIFF-001 · DT06 DT07 DT08 DT18 DT20 DT27 · SC06 SC07 SC11 SC14

[`M/technical.rs`](../../../crates/pqc_scan_core/src/migration/technical.rs), [`M/knowledge.rs`](../../../crates/pqc_scan_core/src/migration/knowledge.rs), [`M/context.rs`](../../../crates/pqc_scan_core/src/migration/context.rs), [`M/decision.rs`](../../../crates/pqc_scan_core/src/migration/decision.rs)

- **目的と再利用**　方式・パラメーター・用途の評価と申告を再利用。評価日、範囲、根拠、申告の有効性、標準・社内規程の版と発効時点、知識・検出ルール・評価器の版を追う。
- **テスト**　DT07対象の2030年末・翌日・2035年末・翌日、共通鍵、過去署名検証、社内期限2028年末、適用不明、変更要求なし、希望月のみ変更、旧規程欠落を試す。
- **完了条件**　対象行で非推奨化前→非推奨→非推奨→使用不可。前倒しの出所と不足情報を示す。用途外に転用せず、希望月で期限や能力を変えない。旧版欠落を識別し、再現は10で検証する。

### 05 · 所要期間と期限の余裕

M2 · C4 · 前提 04<br/>
DR-TIME-001 · DT09 DT19 DT21 · SC07 SC11 SC12

[`M/context.rs`](../../../crates/pqc_scan_core/src/migration/context.rs), [`M/decision.rs`](../../../crates/pqc_scan_core/src/migration/decision.rs)

- **目的と再利用**　既存の秒単位の判定を維持。月末基準で企業値を優先し、未入力時に製品推定を使う。出所を残し、残月数と期限のそれぞれから所要月数を引く。
- **テスト**　残り6か月で所要9・6・4か月と不明、期限不明、例外なしで継続した期限翌日、SC12の見積もり有無と推定不能を比較する。
- **完了条件**　余裕は−3・0・+2か月または保留。SC12は−12／+12か月、最遅着手は2026／2028年12月末。入力不足なら両方保留し、既知の超過は別記する。

### 06 · 将来の解読リスク（HNDL）

M2 · C4 · 前提 05<br/>
DR-TIME-002 · DT10 DT22 DT23 DT24 · SC08 SC13

[`M/technical.rs`](../../../crates/pqc_scan_core/src/migration/technical.rs), [`M/context.rs`](../../../crates/pqc_scan_core/src/migration/context.rs), [`M/decision.rs`](../../../crates/pqc_scan_core/src/migration/decision.rs)

- **目的と再利用**　鍵確立の根拠、機密保持期間、05の所要期間を使う。定性評価と、想定期間から保持・移行期間を引く比較を分ける。
- **テスト**　証明書のみ、保持期間不明、所要期間または想定不明、架空基準で保持10年・移行2年・想定10／12／15年を試す。
- **完了条件**　鍵確立は要照会、保持不明なら両評価保留。基準と必要な根拠があれば定性のみも可能。余裕は−2・0・+3年。想定変更で社内期限の余裕や定性評価を変えない。

### 07 · 当事者別の変更能力と案の比較

M3 · C4/C5 · 前提 04<br/>
DR-CAP-001 DR-CAP-002 · DT11 DT12 · SC03 SC09

[`M/context.rs`](../../../crates/pqc_scan_core/src/migration/context.rs), [`M/decision.rs`](../../../crates/pqc_scan_core/src/migration/decision.rs)

- **目的と再利用**　Support と Candidate、make_candidates の前提条件を利用。従来の Readiness を保ち、利用・構成・案ごとに変更手段、安全性、継続性、依存先を評価する。
- **テスト**　相手を未回答から未対応へ変更。機器更新不可、交換納期不明、全条件に裏付けありだが未試験の案を比べる。
- **完了条件**　SC03の通常送信は対応可能、再送は未対応、相手は当初不明の3件。自社評価と緊急度は不変。阻害要因、代替案、照会先、必要な試験を示し、経路を承認しない。

### 08 · 試験範囲と再変更能力

M3 · C4/C5/C6 · 前提 07<br/>
DR-CAP-002 DR-VERIFY-001 · DT13 DT16 DT25 · SC09 SC10

[`M/context.rs`](../../../crates/pqc_scan_core/src/migration/context.rs), [`M/decision.rs`](../../../crates/pqc_scan_core/src/migration/decision.rs)

- **目的と再利用**　構成の照合と候補の推奨試験を使い、試験の実施先・結果と担当者が同等性を確認した適用先・条件を別に保持する。
- **テスト**　版名一致のみ、条件1のみ確認、失敗、未実施、接続成功だが負荷・切り戻し未試験、次候補不明を試す。
- **完了条件**　確認した条件だけ適用し条件2は保留。本番未試験を維持する。失敗と未確認を分け、追加試験と供給元への照会を示す。

### 09 · 変更後の残存リスク

M3 · C6 · 前提 08 + 04<br/>
DR-VERIFY-002 · DT14 DT26 · SC10

[`core/diff.rs`](../../../crates/pqc_scan_core/src/diff.rs), [`M/context.rs`](../../../crates/pqc_scan_core/src/migration/context.rs), [`M/decision.rs`](../../../crates/pqc_scan_core/src/migration/decision.rs)

- **目的と再利用**　compare の棚卸し差分に配備、実利用、相互運用、旧方式停止の根拠と04の用途別方針を照合する。
- **テスト**　旧署名10→0、新署名0→10、旧検証5件のまま。運用記録の有無と保存分の許可条件成立・不成立・不明を切り替える。
- **完了条件**　検出差だけなら利用と停止は未確認。保存分は理由付きで継続可・要対応・未確認を区別。鍵廃止と意図しない切り戻しの懸念を残し、完了判断は企業に委ねる。

### 10 · 再現・再評価と差の説明

C6 · 前提 06 + 09<br/>
DR-DIFF-001 · DT15 DT27 DT28 DT29 · SC07 SC14

[`core/diff.rs`](../../../crates/pqc_scan_core/src/diff.rs), [`M/mod.rs`](../../../crates/pqc_scan_core/src/migration/mod.rs), [`M/knowledge.rs`](../../../crates/pqc_scan_core/src/migration/knowledge.rs), [`M/decision.rs`](../../../crates/pqc_scan_core/src/migration/decision.rs)

- **目的と再利用**　保存済み根拠の評価と版照合を使い、04の条件に期間の出所・想定、変更案、試験・同等性の根拠を加え、検出・資産・利用・移行状況を比較する。
- **テスト**　E7で旧版再現、方針のみ変更、旧版欠落、鍵確立情報不足、範囲不一致、複数条件変更、同一コード・範囲でルール追加後の再検査を試す。
- **完了条件**　旧結果は期限未設定のまま。旧版なしでは再現不能でも根拠が足りれば再検査なしで別評価に3か月不足と示す。比較不能、原因不明、必要な再調査範囲を示し、検出増から利用開始を推定しない。

### 11 · 製品経路での受け入れ

[承認済みの入出力仕様](phase-6-11.ja.md) · [利用ガイド](../../user/SAVED-EVIDENCE.ja.md)

C1–C6 · 前提 10 + G4<br/>
01〜10の全15ルール · DT01–DT29 · SC01–SC14

[`cli/context_command.rs`](../../../crates/pqc_scan_cli/src/context_command.rs), [`cli/assess_command.rs`](../../../crates/pqc_scan_cli/src/assess_command.rs), [`cli/serve_migration.rs`](../../../crates/pqc_scan_cli/src/serve_migration.rs), [`report/migration_view.rs`](../../../crates/pqc_scan_report/src/migration_view.rs), [`report/migration_report.rs`](../../../crates/pqc_scan_report/src/migration_report.rs), [`report/migration_html.rs`](../../../crates/pqc_scan_report/src/migration_html.rs), [`report/migration_markdown.rs`](../../../crates/pqc_scan_report/src/migration_markdown.rs), [`report/migration.js`](../../../crates/pqc_scan_report/src/migration.js), [`core/migration/uses`](../../../crates/pqc_scan_core/src/migration/uses/mod.rs), [`report/use_report.rs`](../../../crates/pqc_scan_report/src/use_report.rs), [`cli/serve-uses.js`](../../../crates/pqc_scan_cli/src/serve-uses.js)

- **目的と再利用**　承認された入力と表示だけを既存経路に接続する。core の判断を共有し、表示グループや JavaScript で利用件数や期限を再判定しない。
- **テスト**　同じ根拠・申告・版・評価日でCLIとブラウザを比較。SC04の2行から同じ場所と内訳をたどる。旧入力、異常入力、既存の各出力、再読込も回帰確認する。
- **完了条件**　全判定の該当経路で件数・理由・不明点・参照が一致し、既存契約を維持する。表示・操作の実ブラウザ確認と日英の利用ガイド同期まで行う。

## 各単位に共通する完了条件

- [ルール](domain-rules.ja.md)・[判定表](decision-tables.ja.md)・[シナリオ](scenarios.ja.md)と[開発手順](development-guide.ja.md)を照合します。01は core の migration_source_binding と migration073、03以降は migration068、migration069、migration_configuration など該当する既存テストを維持します。全段階でSC01・SC02と元の検出ID、順序、参照整合性を確認します。
- [保存済み入力](../../user/SAVED-EVIDENCE.ja.md)のv1読取、既存の評価v1・v2の各契約、CLI引数・既定動作・終了コード、公開API、機械可読形式とエラーを基準版と比較します。静的検査で対象の実行や依存解決をせず、再評価で再収集・通信を行いません。読取上限、パス・シンボリックリンク境界、秘匿化を維持し、履歴・診断に秘密を残しません。
- [検証要件](../../agent/VERIFICATION.md)に従い、最終ソースで対象テスト、fmt、workspaceテスト、Clippy、該当するビルドと任意機能、変更した利用経路を確認します。表示変更には[実ブラウザ検証](../../agent/REPORTS.md)を適用します。変更箇所、構成、コマンド、終了結果、残る差を記録し、実装の正しさとテストの十分性について独立評価を受けます。必要な確認が残れば未完了です。
