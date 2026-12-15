# ドメインルールと根拠

[English](domain-rules.md)

[利用者の目的](use-cases.ja.md)・[ドメインモデル](domain-model.ja.md)・[具体例](object-models.ja.md)・[実装との対応表](implementation-mapping.ja.md)

R で始まる ID は `d5006fbf` 時点の振る舞いを参照するための文書内の識別子です。検出ルールの ID とは異なります。各行に仕様、実装箇所、検証シナリオに対応する既存テストを示します。**直接確認**は、参照先のテストにそのシナリオの検証式があることを示します。**一部確認**では、参照したテストで確認できない点も示します。テストの実行結果や、すべての条件を網羅していることを示すものではありません。行番号が変わった場合は[対応表](implementation-mapping.ja.md)の型名や関数名から探してください。

## D1 · 検査で何が分かるか

| ID・仕様 | 現行の制約と実装 | 検証シナリオと既存テスト |
|---|---|---|
| R01 · [機密情報の保護](../user/SCANNING.ja.md) | バイナリを検査対象に含めても、既知の秘密鍵や鍵ストアのパスは内容を読み込む前に除外します。保持する根拠に埋め込まれた機密情報も保護します。[対象選択](../../crates/pqc_scan_core/src/file_selection.rs) | 直接確認 · [除外設定を変更しても読み込み処理に渡らないこと](../../crates/pqc_scan_core/src/pipeline.rs#L1439)、[公開情報の対照例が各出力に残ること](../../crates/pqc_scan_cli/tests/private_key_retirement.rs#L6)。 |
| R02 · [検査](../user/SCANNING.ja.md) | 方針による除外は選択件数に含めません。選択ファイルには最終区分が1つあり、選択件数は読み込み成功件数と失敗件数の合計です。従来の `scanned_files` は選択件数です。[集計処理](../../crates/pqc_scan_core/src/pipeline.rs#L205) | 直接確認 · [1件の読み込みに失敗しても他の検出結果が残る例](../../crates/pqc_scan_core/src/pipeline.rs#L1811)、[サイズとパスによる除外](../../crates/pqc_scan_core/src/pipeline.rs#L1897)。 |
| R03 · [ルール検証](../architecture/RULE-VALIDATION.md) | 空白または重複する ID、有限値でない信頼度、範囲外の信頼度はルールセットの使用前に拒否します。信頼度の範囲は 0 以上 1 以下です。[読み込み処理](../../crates/pqc_scan_rules/src/lib.rs) | 直接確認 · [空の ID、NaN、1 をわずかに超える値を出力前に拒否](../../crates/pqc_scan_cli/tests/rule_validation.rs#L3)。読み込み処理の `rejects_duplicate_rule_ids` も参照してください。 |
| R04 · [検出結果の識別](../architecture/FINDING-IDENTITY.md) | ルール ID、相対パス、行、列、一致した根拠から検出結果 ID を生成し、その ID で重複を除きます。検出結果 ID は資産 ID の代わりには使えません。[正規化](../../crates/pqc_scan_core/src/pipeline.rs#L904) | 直接確認 · [異なる2つのチェックアウト先と同一の入力の組み合わせ](../../crates/pqc_scan_core/src/pipeline.rs#L1620)。 |
| R05 · [重大度](../architecture.md#risk-and-severity-engine) | [表示用テキストの参照](../../crates/pqc_scan_core/src/pipeline.rs#L932)は info とします。それ以外では、量子計算に対して脆弱と分類された TLS、PKI、JWT、auth、authentication のルールで信頼度が 0.45 以上の場合に限り、critical を上限に[1段階引き上げます](../../crates/pqc_scan_core/src/risk.rs#L5)。 | 直接確認 · [しきい値と重大度の組み合わせ](../../crates/pqc_scan_core/src/risk.rs#L89)、[コメントと API の違い](../../crates/pqc_scan_cli/tests/knowledge_data_updates/display_text.rs#L4)。 |
| R06 · [診断情報](../user/SCANNING.ja.md) | [ファイル検査区分](../../crates/pqc_scan_core/src/pipeline.rs#L789)と[全体の検査状態](../../crates/pqc_scan_core/src/diagnostic.rs#L399)は検査で得られた情報から決まります。検出件数だけでは決まりません。優先順位は以下のとおりです。 | 直接確認 · O1 の[状態の組み合わせ](../../crates/pqc_scan_core/src/pipeline.rs#L1948)、[全検出器の失敗](../../crates/pqc_scan_core/src/pipeline.rs#L1877)、[検出器がない場合](../../crates/pqc_scan_core/src/pipeline.rs#L1988)。 |
| R07 · [CLI](../user/SCANNING.ja.md) | 引数解析後の実行エラーは 1 です。指定した出力が成功した後、`--require-complete` 指定時に検査が未完了なら 3、次に `--fail-on` のしきい値に達していれば 2、それ以外は 0 を返します。[終了判定](../../crates/pqc_scan_cli/src/main.rs#L532) | 直接確認 · O2 の[オプションの4通りの組み合わせ](../../crates/pqc_scan_cli/tests/native_json.rs#L328)、[レポートの保持](../../crates/pqc_scan_cli/src/main.rs#L790)、[空のルートと書き込み失敗](../../crates/pqc_scan_cli/src/main.rs#L817)、[不正な除外設定](../../crates/pqc_scan_cli/src/main.rs#L852)。 |

**R06 の優先順位**をファイル単位で見ると、読み込みに失敗した時点でそのファイルの検査は終了します。読み込めても[検出器がない場合](../../crates/pqc_scan_core/src/pipeline.rs#L611)は不明です。検出器の結果に部分成功または打ち切りがあれば、部分成功を優先します。検出器のエラーまたは未対応があり、別の検出器が完了したか、検出を保持できた場合も部分成功です。それ以外は検出器の失敗、未対応、不明、解析完了、対象外の順に、最初に該当した区分を使います。`NotApplicable` にもかかわらず[検出がある場合](../../crates/pqc_scan_core/src/diagnostic.rs#L37)は、その検出を保持して部分成功とします。

全体の集計では、列挙エラー、読み込み失敗、解析失敗を「失敗」に含めます。上から順に最初に該当する行を適用します。

| 条件 | 検査状態 |
|---|---|
| 失敗があり、読み込み成功件数と解析失敗件数が等しい | `failed` |
| 失敗、部分成功のファイル、未対応のファイルのいずれかがある | `partial` |
| 不明のファイルがある | `unknown` |
| 上記以外。有効な検査範囲が空の場合も含む | `complete_within_scope` |

## D2 · どの記録を関連付けられるか

| ID・仕様 | 現行の制約と実装 | 検証シナリオと既存テスト |
|---|---|---|
| R08 · [棚卸し](../user/REPORTS.ja.md) | `--inventory-json` の明示指定で棚卸しファイルを追加します。内部で記録を収集するだけではファイルは出力されません。[対応付け](../../crates/pqc_scan_core/src/compat.rs#L46)は検出結果の配列位置を保持し、0件以上の観測に関連付けます。 | 直接確認 · [既定動作と明示指定の違い](../../crates/pqc_scan_cli/tests/native_json.rs#L27)、[異なる観測方法と ID の衝突](../../crates/pqc_scan_core/src/inventory.rs#L678)。 |
| R09 · [資産の識別](../architecture/INVENTORY-REPORT-V1.md) | 証明書は公開 DER のダイジェスト、公開鍵は SPKI のダイジェストで識別します。署名と公開鍵のアルゴリズムは区別します。資産 ID や観測 ID の重複、参照先のない資産参照を拒否します。[生成処理](../../crates/pqc_scan_core/src/inventory.rs#L287)・[検証処理](../../crates/pqc_scan_core/src/inventory.rs#L76) | 一部確認 · O3 の[公開鍵を共有する例](../../crates/pqc_scan_core/src/inventory.rs#L725)は件数と参照先の存在を、[読み込みテスト](../../crates/pqc_scan_core/src/inventory.rs#L892)は参照先がない場合の拒否を確認します。前者では関連の役割ごとに意図した参照先かどうかまでは確認していません。 |
| R10 · [助言評価の出力](../user/REPORTS.ja.md) | [スキャン時の評価](../../crates/pqc_scan_cli/src/main.rs#L375)には棚卸しが必要です。新規出力には `migration-review-v2` を使います。`scan.assessment.v2.json` は別ファイルです。評価が不合格でも、それだけで重大度の終了条件には該当しません。 | 直接確認 · O9 の[評価が不合格でもプロセスが成功し、棚卸し結果が変わらない例](../../crates/pqc_scan_cli/tests/policy_report.rs#L47)。 |
| R11 · [棚卸し比較](../user/REPORTS.ja.md#diff) | 同じリポジトリ識別範囲を明示した互換性のある棚卸し結果を[比較します](../../crates/pqc_scan_core/src/diff.rs#L142)。従来の検査状況が完了でも、変更後に見つからない記録は未解決のままになる場合があります。移動候補は推定です。 | 直接確認 · O4 の[記録の消失](../../crates/pqc_scan_core/tests/inventory_diff.rs#L63)、[移動候補](../../crates/pqc_scan_core/tests/inventory_diff.rs#L85)、[識別範囲の不一致](../../crates/pqc_scan_core/tests/inventory_diff.rs#L137)。 |

## D3 · 根拠からどこまで判断できるか

| ID・仕様 | 現行の制約と実装 | 検証シナリオと既存テスト |
|---|---|---|
| R12 · [保存済み入力](../user/SAVED-EVIDENCE.ja.md) | [オフライン再評価](../../crates/pqc_scan_cli/src/assess_command.rs#L30)では、inventory-v1、tls-v1、ssh-offers-v1、ssh-kex-v1 のいずれかを明示して1つの入力を読み込みます。再スキャン、入力内容の実行、接続先との通信は行いません。 | 直接確認 · [全4形式](../../crates/pqc_scan_cli/tests/migration_assess.rs#L134)、[外部接続や入力の実行がないこと](../../crates/pqc_scan_cli/tests/migration_assess.rs#L233)。 |
| R13 · [申告の適用範囲](../user/SAVED-EVIDENCE.ja.md) | 形式、内容のダイジェストの完全一致、関連付け可能な評価対象 ID に基づいて[関連付けます](../../crates/pqc_scan_core/src/migration/context.rs)。システムごとの既定値と上書きの範囲を守り、評価時点で申告が有効かを確認します。否定、不明、未回答は区別します。 | 直接確認 · O6 の[無効な関連付け](../../crates/pqc_scan_core/tests/migration068.rs#L111)、[異なるシステム](../../crates/pqc_scan_core/tests/migration068.rs#L51)、[有効期間の境界](../../crates/pqc_scan_core/tests/migration068.rs#L168)、[否定と未回答の違い](../../crates/pqc_scan_core/tests/migration068.rs#L30)。 |
| R14 · [移行評価](../user/SAVED-EVIDENCE.ja.md) | 緊急度、情報の充足状況、移行準備状況を別々に[判断します](../../crates/pqc_scan_core/src/migration/decision.rs#L952)。有効な対応状況の申告に基づいて準備完了と判断できます。実際の導入状況は別途検証が必要です。 | 直接確認 · O5 の[重要な署名用途で対応済み、未対応、未回答を比較する例](../../crates/pqc_scan_core/tests/migration069.rs#L67)。 |
| R15 · [移行判断の参照関係](../architecture/OFFLINE-MIGRATION-DECISIONS.md) | 1回の評価で対象ごとに判断が1件あることを[検証します](../../crates/pqc_scan_core/src/migration/decision.rs#L355)。適用した申告と出典には参照先が必要です。移行候補は同じ評価対象に属し、判断から参照されている必要があります。 | 直接確認 · [参照の欠落、余分な参照、重複、差し替え](../../crates/pqc_scan_core/src/migration/decision.rs#L1694)。 |
| R16 · [暗号知識](../user/KNOWLEDGE.ja.md) | 同梱または明示的に選択したオフラインの[知識パッケージ](../../crates/pqc_scan_knowledge/src/loader.rs)を使います。草案の記録を検証済みの事実として扱えません。[公開用の検証](../../crates/pqc_scan_cli/src/knowledge_command.rs#L32)にはパッケージの検証より厳しい条件があります。 | 直接確認 · O7 の[承認済みデータと草案の比較](../../crates/pqc_scan_cli/tests/knowledge.rs#L40)、[同梱版と同じ版を明示した場合の識別情報の一致](../../crates/pqc_scan_cli/tests/knowledge.rs#L8)。 |
| R17 · [エンドポイント観測](../user/PROBING.ja.md) | [観測](../../crates/pqc_scan_cli/src/probe_command.rs#L124)はビルド時に機能を有効にし、明示的に実行します。拒否された試行は失敗として残します。[保存されたプロトコルの証拠](../../crates/pqc_scan_core/src/migration/runtime.rs)では SSH の提示内容と検証済みの鍵交換、ホスト認証と利用者認証を区別します。 | 直接確認 · O8 の[既定ビルドとアドレス拒否](../../crates/pqc_scan_cli/tests/probe_commands.rs)、[提示内容と合意内容の違い](../../crates/pqc_scan_core/tests/migration069.rs#L356)。 |

## 複数の領域に関わる制約

| ID・仕様 | 現行の制約と実装 | 検証シナリオと既存テスト |
|---|---|---|
| R18 · [依存関係の出所](../architecture/DEPENDENCY-PROVENANCE.md) | 記録の[出所](../../crates/pqc_scan_core/src/observation.rs#L240)は[保存済み入力から評価対象を作る際](../../crates/pqc_scan_core/src/migration/native.rs#L13)にも保持します。宣言や解決結果の記録だけでは、実際の導入や特定の暗号プリミティブの使用を裏付けられません。 | 直接確認 · [マニフェスト、ロックファイル、未解決の参照でいずれもアルゴリズムが不明となる例](../../crates/pqc_scan_core/tests/migration067.rs#L109)。 |
| R19 · [移行構成](../user/SAVED-EVIDENCE.ja.md) | 同じ申告範囲の中で、申告した構成に[対応状況を関連付けます](../../crates/pqc_scan_core/src/migration/context.rs#L338)。有効でない構成から、その構成に固有の対応状況は判断できません。 | 直接確認 · [構成が期限切れなら準備状況は不明](../../crates/pqc_scan_core/tests/migration_configuration.rs#L49)、[継承した一般的な回答の流用を拒否](../../crates/pqc_scan_core/tests/migration_configuration.rs#L68)。 |
| R20 · [ローカルでの評価](../user/SCANNING.ja.md) | [ブラウザーでの移行評価](../../crates/pqc_scan_cli/src/serve.rs#L179)は明示的に有効にし、セッション内で利用します。保存済み入力を再スキャンせず、CLI と同じ意味の評価結果を得られる必要があります。 | 直接確認 · [通常セッションでは移行評価用の経路が無効](../../crates/pqc_scan_cli/tests/serve.rs#L300)、[プレビュー、確定結果、CLI の一致](../../crates/pqc_scan_cli/tests/serve.rs#L341)。 |

ここに挙げたのは代表的な契約テストです。特に R06 のテストは、複数の検出器が同時に返す状態の組み合わせをすべて網羅していません。追加の検証案は[実装との対応表](implementation-mapping.ja.md)に記載しています。
