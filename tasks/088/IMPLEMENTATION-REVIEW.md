# Independent implementation review record

Reviewer: `/root/implementation_review_088`, `gpt-6.1-sol / medium`.
Source: `04719d48d811e305d7ff37d8ae861515271bd2ad` to
`9343a0fca8971f37ece3d139b76417461befc99e`.
Decision: changes requested; not accepted. This is the first reviewer identity.
The original response below is retained in its original language and wording.
File/line links refer to that historical checkpoint.

---

実装レビューは**受入不可**です。担当は `gpt-6.1-sol / medium`、レビューIDは `/root/implementation_review_088` です。対象は指定worktreeの `04719d48…` → `9343a0fc…` の統合変更です。

### 指摘

1. **[P1] 正式初期データなしで既定消費側を切り替えています**  
   [lib.rs:334](/Users/waka/development/pqc/pqc-scan-v06-kb/crates/pqc_scan_rules/src/lib.rs:334)、[pipeline.rs:236](/Users/waka/development/pqc/pqc-scan-v06-kb/crates/pqc_scan_core/src/pipeline.rs:236)  
   既定ルール読み込みも同梱KBを保持し、助言はKB経路へ進みます。しかし3,135件すべてdraftなので正式索引は空です。助言経路は既存actionsを消去し、専門ハンドラーも登録されず、評価はUnknownになります。未知を保持する処理自体は適切ですが、従来機能を支える初期データの受入れと既定切替えが揃っていません。元の「全既存知識をカバーする利用可能な初期データ」という条件を満たすまでリリースを阻止する問題です。

2. **[P1] 条件不明の懸念を消去し、Passへ進めます**  
   [knowledge.rs:182](/Users/waka/development/pqc/pqc-scan-v06-kb/crates/pqc_scan_core/src/knowledge.rs:182)、[policy.rs:199](/Users/waka/development/pqc/pqc-scan-v06-kb/crates/pqc_scan_core/src/policy.rs:199)  
   `classical_concerns`／`standards_restrictions` の問合せが条件不足で`Resolution::Unknown`になっても、結果は空リストのままです。量子耐性・パラメーター・用途が既知で必要supportがtrueなら、`assess_primitive_policy`はPassへ到達できます。条件付き懸念の存在が分かっている場合を、懸念レコードが存在しない場合と区別し、評価へUnknownを伝播してください。

3. **[P2] 移行候補の手順がメッセージ展開を迂回します**  
   [policy.rs:402](/Users/waka/development/pqc/pqc-scan-v06-kb/crates/pqc_scan_core/src/policy.rs:402)  
   `action_ref`の`steps`を直接cloneしており、`render_message`を通しません。許可された`{{kb:cap:…#version_min}}`を移行手順に設定すると、候補の`validation_steps`に未展開文字列が残り、依存capもtraceへ入りません。共有レンダリングとconsulted IDsを使用してください。現在のseedに該当テンプレートはありませんが、受理される外部KB更新で発生する欠陥です。

4. **[P2] DSAの標準上の制限が古典的弱点として評価されます**  
   [knowledge.rs:187](/Users/waka/development/pqc/pqc-scan-v06-kb/crates/pqc_scan_core/src/knowledge.rs:187)、[standards-restrictions.yml:27](/Users/waka/development/pqc/pqc-scan-v06-kb/knowledge/curated/assessments/standards-restrictions.yml:27)  
   FIPS 186-5の制限を無条件に`classical_concerns`へ追加すると、ローカルpolicyは`known_classical_concern_in_profile_scope`を返します。これは過去署名の検証やFIPS適用不明の場合にも発生します。原文が述べる承認範囲と、科学的弱点・実際の違反を分離してください。DSAの独立した量子脆弱性は保持する必要があります。

5. **[P2] 登録済みハンドラーでも新しいルールIDを扱えません**  
   [bindings.rs:61](/Users/waka/development/pqc/pqc-scan-v06-kb/crates/pqc_scan_detectors/src/source_facts/bindings.rs:61)、[source_facts.rs:342](/Users/waka/development/pqc/pqc-scan-v06-kb/crates/pqc_scan_detectors/src/source_facts.rs:342)  
   ローダーと`source_binding`で完全一致を確認した後も、Rust固定の`handler.id()`とルールIDの一致を要求しています。Java経路も`PQC_JAVA_API`だけを取り出します。既存の有限ハンドラーを使う新しい検出レコードが検証を通っても専門解析へ到達しません。既存IDを変更したcustom ruleを拒否することと、正式に追加登録したIDを拒否することを区別してください。

### 初期データの独立確認範囲

正式登録可能と判断した範囲は、次の**3件に限定**します。

- `src:reference-f186-5`
- `action:status-dsa-fips186-5-en`
- `action:status-dsa-fips186-5-ja`

保持PDFを直接`pdftotext`で確認し、Section 4の内容と日英文言を照合しました。PDFのSHA-256は`fbb9c7c2…b619140c5`で登録値・取得receiptと一致します。保持errataの原xlsxも読み、Section 4のこの記述に対する訂正がないことを確認しました。承認範囲は**出典メタデータと制限の説明文**であり、DSA全般の安全性やpolicy適用の承認ではありません。

`claim:dsa-nist-fips186-5-restriction`は、上記4の適用・評価問題があるため登録承認しません。その他3,131件の内容は独立確認しておらず、出典一覧・クロスチェック資料・構造検証だけから承認しません。ファイルやverification状態は変更していません。

### 証跡と受入判断

提供された83件の開発テストとClippyの成功証跡を参照しました。広いテストの再実行はしていません。今回の指摘は静的経路確認に基づき、外部KBを作る再現実行は未実施です。

全初期データの独立確認・baseline全件処置、正式既定ルール生成、最終workspace／optional features／OSS27+8／日英ブラウザー／正の配布検証、およびtest reviewが未完です。これらと上記指摘の解消前に、全体の実装受入れやtask完了は承認できません。修正後は同じレビューIDで影響範囲を再確認してください。

---

Main-agent note: the response's count of3,131 remaining records is an arithmetic
slip. The reviewed total3,135 less the three approved records leaves3,132; the
approved scope and original wording above are otherwise retained unchanged.


## Scoped correction confirmation after checkpoint2e09

Same reviewer identity/model, read-only scope: conservative argument privacy,
139rule quality metadata, and then the4-file final115 correction delta.
The latest original response is retained below; overall R1 and final acceptance
were explicitly left open. No new reviewer identity was used.

> 指定4ファイルのdirty差分を限定承認します。新たな指摘はありません。
>
> BCの期待値は承認済み文面に合わせた訂正です。provider・鍵・署名APIの確認を保持し、過去版をインストール推奨としない確認も追加しています。
>
> C#は未知の引数配置を保護する承認済みprivacy境界と整合します。markerの非露出と、wrapper findingの保持を確認しています。
>
> 配布処理は日英KNOWLEDGEガイドを明示的に収録し、fixture・archive内容・READMEリンクの確認を追加しています。既存の壊れたリンクの拒否確認も維持されています。
>
> 実行はしていません。修正後の再検証、実配布物の確認、R1・全体受入・test reviewは引き続き未完です。

Exact approved file hashes are preserved in `evidence/builds/final115.delta.json`.
The main agent subsequently completed the affected checks/package/browser
acceptance described in RESULTS; those execution results are not reviewer runs.


## Final static audit32dd and correction173–178

The same reviewer retained changes_requested at32dd: the core/AST display-token
lists were still active knowledge, and a missing-parameter diagnostic compared
the public-key display name with DSA. Main confirmed these were not frozen
boundaries and corrected all three consumers. The reviewer additionally required
a small registration limit before source prefiltering;128 succeeds and129 fails.

The reviewer independently approved exact24 display records/sources (batch27),
canonical SHA256 `b2f888448c63f9881a2fe6133843b78dd5b387555da8d8131d151b1d404ab037`.
It statically confirmed the selected-snapshot/consulted-ID integration, closed
shape/capability validation,128-record resource guard, retained parser/scope/
privacy conditions and display-independent DER strategy. No new formal assertion
was admitted outside that exact set. Runtime176/178 subsequently passed; the
reviewer did not execute them. Final closure, regression and acceptance remain open.

Earlier scoped confirmations from the same reviewer also cover b07's exactRuby
sibling-class correction (ruby.rs7fb056d...,semantic_repairs8382f6...,count4ae851...),
8ca's public Rust syntax projection (rust.rsaa028f5e...,CLI testb8dc6c27...,fixture
fa80e2bf...), and32dd's test-only certificate display/count assertions
(75224621...,aca6e80f...). No new reviewer identities were introduced.


## Combined static acceptance at48665789

The same reviewer/model accepted the integrated static implementation at
`48665789155da3df8738825dca9ca31c8c97981d`, with no new actionable implementation
findings. It matched all1095 final180 source hashes, all102 manifest members and
manifest SHA256 `98802d06a6da327e013d83175996c97af8baf8f95a61a3996b1f996469804c33`.
The3217 verified records rely on27 exact content admissions, not schema validity.
It confirmed closure179, the preserved closure135, current7-file hash closure,
128-record resource bound, display/DER fixes and176/178 evidence. Existing R2–R5,
privacy, public API/identity/custom-copy boundaries had no additional blockers.

The reviewer explicitly deferred comprehensive R1 usability, release/task
acceptance and quality/test gates until final workspace/features/35OSS differences,
package/browser evidence and independent test review. This static acceptance does
not mark the task complete. The reviewer did not rerun broad suites.


## Final implementation-stage acceptance after checkpoint200

Same reviewer `/root/implementation_review_088`, `gpt-6.1-sol / medium`, accepts
the implementation stage for product source48665789155da3df8738825dca9ca31c8c97981d
plus196 review-annotation-only metadata delta. R1 usable seed/baseline knowledge
closure/default cutover and R2–R5/additional findings are resolved. No major
implementation findings remain. It confirmed final workspace/features/log hashes,
combined network evidence, all35Comparable pairs/27primary+8comparison/no failures
or predecessor current-output reuse, five source-backed finding deltas,35sidecar
KB bindings and both actual archive hashes/repeatability. Limited accuracy and
browser reuse remain limited to their recorded scopes.

The reviewer did not rerun tests. It explicitly distinguishes implementation
stage acceptance from independent test review, task completion, release approval
and a general accuracy/safety certification. Independent test review is next.
