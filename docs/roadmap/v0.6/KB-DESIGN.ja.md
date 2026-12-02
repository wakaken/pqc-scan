# Cryptographic Knowledge Base 設計

[English](KB-DESIGN.md) · [ロードマップ](ROADMAP.ja.md)

2026年12月2日に、KBアーキテクチャと評価出力v2への変更を採用した。調査基準は`04719d48d811e305d7ff37d8ae861515271bd2ad`、当初の範囲と受入条件は[ROADMAP](ROADMAP.ja.md)とタスク088に記録している。実装、検証、実装・テストの独立レビューは完了した。[実施記録](../../../tasks/088/RESULTS.md)には、最終判断と過去の作業経緯を残している。

ユーザーは、オフラインでのKB差替えと出典に基づく知識修正を含む全体設計を承認した。初期計画で捉えきれていなかった評価v1の版固定については、旧v1入力の読み込みを維持し、KB評価をv2出力へ移す案を選択した。

設計初期の概念項目と、実装で確定したデータ表現を区別して記載する。途中段階のdraft・未移行・移行待ちという記録は、その時点の状態である。現在の既定動作は「既定ラッパーの実装境界」、最終的な完了状態はタスク088の実施記録を参照する。

## パッケージと不変な読み込み

一つのパッケージは、`manifest.json`、固定したCycloneDXのJSON・schema原本、CuratedのYAMLレコード、ローカル検証schemaで構成する。検出定義の更新には、対応する互換YAMLルールも用意する。KBデータからネットワーク、ファイル探索、モジュール読込、スクリプト実行、追加のパーサー機能を要求することはできない。

manifestは次の項目を持つ。

| 項目 | 型・制約 |
| --- | --- |
| `schema_version` | 整数。`1`に固定 |
| `data_version` | 3要素のリリース版。初期値は`0.6.0` |
| `assessment_catalog_version` | 正規形の3要素の評価データ版。必須、初期値は`2.0.0` |
| `reference_date` | UTCの暦日。問い合わせ側に既存の評価時点がない場合だけ使う |
| `required_capabilities` | 重複のない、整列済みのアダプター・条件・抽出能力ID |
| `files` | `path`・`sha256`・`role`を持つ整列済みの配列 |
| `upstream` | 発行者、リポジトリ、正確なコミット、元URL、原本とschemaへの参照 |
| `generated_rules` | 対応する生成済みデフォルトルールのダイジェスト |

`role`でUpstreamデータ・schema、Curated、表示文、ローカルschemaを区別する。パスはパッケージ内の相対パスに正規化し、通常ファイルだけを受け付ける。`..`、絶対パス、リンクは認めない。既存の安全な読込方式に従い、上限付きのファイル記述子から読む。パスの重複、ハッシュ不整合、不明なrole、未対応能力、必須ファイルの不足を拒否する。全バイトと参照を検証してから、問い合わせ可能なスナップショットを公開する。スキャンや評価の途中で編集元ファイルを開き直さない。

ローダーの上限は、データ・schema各ファイル4 MiB、実行時パッケージ32 MiB、100,000レコード、YAML/JSONのネスト256段、スカラー64 KiB、コンパイル済み正規表現1 MiBとする。出典PDFと取得証跡は実行時パッケージへ含めない。条件や複合構成の走査にも別の上限を設け、循環を拒否する。既存スキャナーの、より厳しい上限は維持する。リリース前に境界の悪意ある入力を検証し、制限値の変更を明示する。

YAMLのalias、tag、重複キーは展開せず拒否する。ローカルJSON Schema検証で外部参照を取得しない。Rustの型へのデシリアライズでは未知フィールドを拒否する。構造の検証に加え、意味、出典、矛盾、参照の検証も行う。

パッケージIDは、版を付けた長さ区切りの列に対するSHA-256とする。manifestの実バイト、整列した相対パス、各ファイル内容の実ハッシュを含める。manifest自身に自己ダイジェストは置かない。資料原本のハッシュは別に保持する。パースして再出力した内容を原本バイトの保存とみなさない。

## IDと共通項目

`alg:`、`family:`、`curve:`、`construction:`、`det:`、`claim:`、`cap:`、`migration:`、`src:`、`action:`など、名前空間付きの不変IDを使う。表示名や任意のソース表記をIDにはしない。名前空間とレコード種別を対応させ、参照先の型も検証する。廃止したIDを別の意味で再利用せず、JSON配列の位置を永続IDにしない。

| 項目 | 意味 |
| --- | --- |
| `id` | 型を区別できる不変ID |
| `verification` | `draft`、`verified`、`rejected` |
| `reviewed_by`・`reviewed_at` | 検証済みレコードでは必須。レビューしたデータ版と独立確認を結び付ける |
| `evidence` | 出典、正確な節・表・項目、適用範囲の注記 |
| `valid_from`・`valid_until` | 任意の適用期間。取得日や確認日とは区別する |
| `supersedes` | 任意の置換参照。履歴はGitに保持する |

`verification`は知識の登録状態である。廃止済み方式やdraft標準についての事実を検証しても、その方式・標準を正式承認済みへ格上げしない。廃止や非対応の事実も、不都合だからという理由で消さない。

正式な問い合わせには`verified`だけを使う。`draft`と`rejected`は編集・検証出力で確認できるが、正式事実の代わりには使わない。レビュアーIDと資料ハッシュは追跡のために保持する。ハッシュだけで発行者の真正性を証明したり、編集可能なファイルだけでレビュアーを認証したりする設計ではない。

## アルゴリズム、識別子、複合構成

概念上のアルゴリズムレコードには、`kind`（`family`、`algorithm`、`curve`、`construction`）、`name`、任意の`family_ref`・`upstream_ref`、公開パラメーター、既存出力への変換項目を持たせる。複合構成には役割付きの構成要素を加える。構成要素の深さは8までとし、循環を拒否する。実際の保存表現では共通の`algorithm` body tagとID接頭辞を使う。後述の「データ表現と実装途中の統合記録」に対応を記す。

Upstream参照にはスナップショットの正確なSHA-256、ファミリー名、元のvariant patternを持つ。曲線参照には正確なファミリーと名前を持つ。元の命名パターンはすべて保持するが、Registryの記法を検出用正規表現として実行しない。placeholderから無制限に具体方式を生成せず、有限の具体方式を一次資料のパラメーター根拠とともに登録する。Registry未収録のローカル識別対象には、理由と出典を付ける。架空のCycloneDX IDは作らない。

名前、OID、JOSE名、プロトコル番号は、異なる名前空間の検出対応として管理する。役割によって対応が異なる場合や、一意に決まらない場合を表現する。RSA/ECのような曖昧なファミリーから署名用途を決め付けない。pure/prehash、draft/final、hybridの構成要素は別の識別対象にする。

既存形式への変換では、正規化済み名前空間・名前・パラメーターと、互換性に必要な表示表記を保持する。これは同じ識別レコードの一部であり、別の評価知識を編集する場所にはしない。既存資産IDの入力文字列を、KB内部IDへ一括置換しない。

## Detectionとパーサー能力

概念上は`channel`、`adapter`、任意の`language`、`rule_ref`、`match`、任意の`selector`、`target_ref`、`parameter_bindings`、`evidence`と共通の確認・適用項目を持つ。実装上の`key`・`values`・`rule`との対応は後述する。

channelは、字句、ソースAPI・型、設定、依存関係、解析済み公開オブジェクトの識別子、保存済みプロトコル識別子を区別する。各adapterの能力はRustで固定する。不明なadapterを黙って汎用検出へ切り替えず、検証時に拒否する。

対応データは、既存のイベント形状を選ぶ。対象は正確な関数・型・モジュール名、定数の引数・プロパティ、receiverの役割、対応済みのconstructor・operation、設定値、解析済み公開属性、登録識別子である。役割の遷移IDは、既存adapterに実装済みの遷移だけを参照する。任意の状態機械や式をデータから実行しない。

既存の`Rule`とカスタムYAMLインターフェースを維持する。デフォルトルールの編集元はKBとし、互換YAMLをバイト単位で安定して生成する。専門解析を使う前に、選択されたルールのID・kind・scope・patternと、選択KBの記述子を結び付ける。同じIDだけで高度な観測能力を付与しない。変更されたカスタム定義には、現在の汎用動作と観測の確からしさを保つ。

現行Java解析は、完全修飾されたライブラリシンボルを解決できた証明にはならない。初期ロードマップの`javax.crypto.KEM.getInstance`は、公開APIの識別情報と現行の構文マッチ能力を組み合わせて表す。新たな名前解決を実装済みと扱わず、追加する場合はadapter変更として仕様を定める。

動的なIDやデータ追加は、検出、観測の正規化、型付き安全性検証、レポート表示の全経路を通過する必要がある。途中にアルゴリズム別のRust許可リストを残さない。秘密保護は独立して保守的に動かし、レコードから引数の生値、秘密鍵本文、不明なソース文字列の出力を許可しない。

## 評価事実と条件

評価レコードは`subject_ref`、`property`、型付き`value`、任意の`when`、`evidence`を持つ。用途、構成、量子耐性、古典的懸念、標準状態、パラメーター、既存の公開符号化制約、理想化した攻撃モデルは別の主張にする。一つの`safe`判定で置き換えない。

条件は、宣言済み公開項目へのenum・文字列の完全一致、端点を含む整数範囲、エコシステムに応じた版の範囲、UTCの日付範囲で構成する。一つのレコード内の条件はANDとし、選択肢は別レコードにする。評価条件に正規表現やコードを埋め込まない。版の文字列順比較や、未解決の依存範囲から実際の版を推測する処理も禁止する。

問い合わせでは、条件成立、不成立、前提不足・矛盾を区別する。不成立は適用対象外、情報不足は`unknown`である。同じ適用範囲に矛盾する検証済み主張があれば、公開検証を失敗させる。後勝ちや自動的な発行者の優先付けで解決しない。実行時に記述子が曖昧なら、固定した理由とともに不明を返す。ある属性が不明でも、別の属性で分かっている懸念は残す。

評価から、実利用、解決済みの実行環境・ライブラリ導入、実装検証、信頼性、標準への準拠、運用上の安全性ビット値を推論しない。Rustに残す既存ポリシーが、事実と範囲を限定した申告を受け取り、従来の優先順で判断する。

## 対応機能、移行、表示

対応機能レコードは、ライブラリ・プロトコル、公開操作、アルゴリズム・構成への参照、版・provider・OS・build条件、3値の文書上の対応状況、出典を持つ。文書にある機能と、実際の配備環境の観測を区別する。primitive実装の存在からTLS、JOSE、PKI、接続相手の対応を推測しない。

移行レコードは、移行元の方式・ファミリー、意図した用途、候補、明示的なパラメーター選択、互換性・前提条件ID、制約、action参照を持つ。署名候補をKEM用途に使わない。用途や前提条件が不明な場合の既存動作を維持する。PQCのJOSE IDを作り上げたり、AES全体を公開鍵方式に置き換えたりしない。

v1の対応申告は元のファミリー範囲を維持する。設定済みの移行経路は、選択されたファミリー、または検証済みのファミリー関係を持つ正確なパラメーター識別対象にだけ適用する。KBに候補を追加しても、その候補へ他の申告を流用しない。設定がなければ、既知のv1対応boolが対象とするのは既存のv1ファミリー語彙だけである。範囲のない候補は不明な提案として扱う。明示的なv1設定は閉じた入力契約のままにする。平坦なv1評価contextで表せない候補固有の対応条件は、不明のまま残す。

出典レコードには、発行者、文書、版、公開状態、正確なURI、実際の精度で記録した取得日、原本ハッシュ、再配布条件を持つ。レコード側のevidenceで正確な箇所を加える。ローカルな助言判断にはlocal policyと根拠を明記し、標準の引用として扱わない。errataと置換関係も確認し、履歴はGitに保持する。

英日の表示文は、rule/action IDと共通の事実を参照する。版、閾値、条件は共通データから整形し、翻訳文が独自の互換性判断を持たないようにする。

制限付きのmessage-capability参照は、一つの対応機能のライブラリ版範囲を整形する。助言のversion-baseline条件は、宣言された版と最小版を比較する。いずれも能力の明示と、検証・登録済み参照を要求する。baseline比較はrecommendation条件だけで使い、安全性や対応機能の再帰的な導出を防ぐ。provider、build、導入済み版、プロトコルの対応は証明しない。未解決の版と、指定日に利用できない事実は不明にする。この依存も来歴と意味上のKB差分に記録する。正確なfield・reference・comparisonの補集合は排他的と判定できるが、無関係な参照同士を同じものとは扱わない。

## 共通APIと実行単位の統合

`pqc_scan_knowledge`はcore、detector、reportクレートに依存しない。公開APIは、不変スナップショットと、識別、検出定義、適用可能な主張、対応機能、移行候補、来歴のDTOを返す。既知・不明・適用対象外と、長さを制限した固定理由を維持する。アルゴリズムやAPIごとにRustのenum variantを増やさない。

既存関数は同梱スナップショットを使うラッパーとして残し、明示版は`&KnowledgeSnapshot`または共有`Arc<KnowledgeSnapshot>`を受け取る。pipeline worker、detector context、正規化、評価、writerへ同じ参照を渡す。thread-localやグローバルな可変選択、外部KB実行中の意図しない同梱KB参照、既存のstatic lifetimeに合わせるためのレコードごとのメモリリークは認めない。

CLIの`--kb-dir`は完全なローカルKBを選択する。`--rules-dir`は既存のmatcher入力として維持し、検出データ更新時には対応する生成ルールとダイジェストを用意する。カスタムルールの実ハッシュは、生成デフォルトのハッシュと別に記録する。専門解析の結び付けが一致しなければ信頼しない。既定呼び出しはカレントディレクトリに依存せず固定同梱データを使う。Serveはジョブごとに選択スナップショットを固定し、後のジョブでは別のKBを選べる。読込の中断・失敗で不完全なスナップショットを公開しない。

来歴ファイルには、KB・schema・Upstream・実際のルールのハッシュ、catalog・policyの版、基準時刻、使用ID・出典、出力ファイルのハッシュを記録する。既存公開structへ必須fieldを追加しない。実際の出力バイトをハッシュしてから書き出し、来歴ファイル自身と、以前の実行で残ったファイルを認定対象に含めない。既存の安全な出力境界を使い、収集時のKBと明示的な再評価時のKBを区別する。

<a id="assessment-version-contract-decision"></a>
## 評価の版に関する判断

元の契約では、次の制限があった。

- `schemas/assessment-v1.schema.json:7`は`catalog_version`を`local-assessment-1`、profileを`migration-review-v1/1.0.0`に固定する。
- `schemas/migration-assessment-v1.schema.json`は`migration-facts-v1/1.0.0`とpolicy/modelの版文字列を固定する。
- `crates/pqc_scan_core/src/migration/mod.rs:216`の`SavedEvidence::from_bytes_with_catalog`は、別のcatalog・版の組を拒否する。

承認済みロードマップは、根拠付きの事実修正、正確な版管理、出力契約の維持を要求する。来歴ファイルを追加しても、変更した版ラベルを旧schemaに通すことはできない。古いラベルのまま有限カタログの意味を変えると変更を隠してしまうため、公開評価・シリアライズ契約を変更する前に判断が必要だった。

### 採用した変更と既定ラッパー

v1入力リーダーと過去結果のschemaを維持し、KB評価には新しい版付きの形式・ファイルを導入する。新たなKB評価はv2を出力する。既存scan/inventory/SARIF/CBOMの契約は維持する。旧データを読めても、assessment-v1専用の連携が更新なしにv2を読めるとは保証しない。

既存Rustシグネチャは残す。v1結果を約束する関数には、その約束を守るか新しい明示APIを設ける。通常CLIと版を指定しないRust入口は、採用済みv0.6の動作として同梱スナップショットを使い、旧v1観測を読んで正しいv2評価を出力する。廃止されたv1評価catalog・profileの明示要求には移行診断を返し、別名でv2へ切り替えない。評価出力を読む呼び出し側はv2へ更新する。

既定の保存入力ラッパーは、元の形式で上限を設けた入力バイトだけをprivate bufferへ保持する。Debug出力はバイト数だけを示す。評価は、同じハッシュ付き入力を、固定スナップショットと指定日で再投影する。ファイルを再読込したり新しいKBを選んだりしない。KB・日時を明示したreaderは、その日時を維持する。session previewは、提供されたsnapshotと保存済み収集時点で直接投影でき、metadataの事前確認だけのために同梱KBへ戻らない。

Cのルール群は、検証済みtargetと既存ルール群を持つ`source.c.rule:<canonical-name>`で振り分ける。証明書署名の記述子は、過去・カスタムの複合matcher入力に`legacy_scope: oid`を選べる。これらは実装根拠を持つローカルな互換規約であり、安全性や実行環境の対応の主張ではない。

### 比較した代案と人手判断

代案は、v1評価の意味と出力を固定し、確認した知識を互換データセットへ移したうえで、新しい事実・修正を別の明示KB評価経路と版付き出力へ渡す構成だった。既存評価コマンドの変更は避けられるが、移行と修正を分けないという当初の選好を改める必要があり、未検証の旧主張を新たに検証済みとする理由にもならない。

リポジトリの`AGENTS.md`は、storage format changesとrule changes that could break compatibilityについて、影響する作業を止め人手の確認を求める。承認済み計画もschema・読込境界・互換性の事前確認を要求していた。契約を変更しない準備と一次資料の取得は継続できるが、実装・テストレビューでこの判断を代替しない。

2026年12月2日、ユーザーは「v0.6のKB評価はv2出力へ移し、旧v1データの読み込みを維持し、出力を読む連携には更新が必要」という案を選択した。これにより、上記の具体的なKB schema・読込境界を含む版付き出力を採用した。この採用判断自体は、実装完了や独立した出典確認の証明にはならない。

## データ表現と実装途中の統合記録

この節と次節は、実装途中の記録を残している。draftデータ、移行用ラッパー、未完了作業についての記述は、その時点の状態を示す。完成したパッケージの状態は、前述の既定ラッパーの説明と[タスク088の結果](../../../tasks/088/RESULTS.md)を参照する。

KB v1レコードのスキーマは`knowledge/schemas/records-v1.schema.json`、対応するRustの型は`pqc_scan_knowledge::Body`である。Algorithmレコードは共通の`algorithm` body tagを使い、family、curve、constructionは型付きIDの接頭辞で区別する。既存の外部識別子は`legacy`に保持する。

Detectionレコードの具体的な項目は、`channel`、`adapter`、`language`、名前空間付きの`key`、`target_ref`、アダプター別に制限した`values`、任意のmatcher結合`rule`、任意の`message_ref`である。前述の概念上のmatch・selectorを、この形式で表現する。未対応のsource handler能力は拒否し、データから任意コードや式を実行しない。

初期の139 matcherは、finding名、ローカルなrisk・severity・confidence、互換性のための推奨を持つ139件の英語messageを参照する。matcher側に、同じ項目を独立して編集できるコピーを持たせない。これらはアルゴリズムの安全性を主張するデータではない。この中間段階では、事実に関わる版・前提条件のcapabilities・migrationへの抽出と、日本語messageとの対応付けが残っていた。旧推奨の転記だけでは検証済みにならない。

同じlookup keyを持つbindingを複数置けるのは、レコードの適用日区間が重ならない場合に限る。選択には明示的な問い合わせ日を使い、後勝ちにはしない。生成するデフォルトルールには基準日を使う。特殊なsource解析の適用には、matcherの意味とデータの解析能力の両方が一致する必要がある。パーサーの状態、shadowing、作業量の上限はRustに残す。この時点では20 handler内部のAPI・型・操作の表は移行しきれておらず、handler名の結合をデータ化しただけでは完了条件を満たさなかった。

`generated_rules`は、デシリアライズしたRuleをソートし、RustのJSON serializerで符号化した内容のハッシュである。YAMLの書式には依存せず、カスタムmatcher集合の実行時digestとも異なる。期待するdigestと一致しなければexportを拒否する。`kb info`は期待値とコンパイル結果のdigestを表示する。編集用の明示操作`refresh-manifest --binary`は派生digestを更新できるが、レコードの検証状態を変更しない。

`scan.knowledge.v1.json`には、参照したIDと出典を記録する。参照したすべての主張が評価に適用されたという意味ではない。この時点のtraceは明示KB経路の観測・評価と、該当findingのルールを対象とし、残る利用箇所の移行が必要だった。レポートのハッシュは、安全な出力処理へ渡した実際のバイトから取得し、変更され得る出力パスを開き直さない。sidecar自身と、今回出力しなかった古いファイルは対象外である。公開後に別プロセスがファイルを書き換えないことまでは保証しない。

この中間段階では、製品候補の全レコードがdraftで、正式な問い合わせから除外され、公開用の検証も失敗する状態だった。明示的に有効にする合成データの統合テストは、データの伝達とデータ更新による変化を示すものであり、一次資料による採用確認や初期KBの網羅性を証明するものではない。既定経路、保存済みプロトコル、旧表の完全削除、配布、英日文書、OSS精度評価、独立レビューは当時の残作業だった。

## 公開オブジェクトと保存入力の境界

`public-der.v1`は、`der.public_key:<oid>`、`der.signature:<oid>`、`der.curve:<oid>`を採用済みの識別対象へ結び付ける。扱う形状は、RSAの正整数、DSAの正整数・パラメーター、EC pointの形状、固定長のraw octetsに限定する。パラメーター規則にも明示的な上限を設け、レコードから別のASN.1 decoderを導入できない。固定長と曲線のfield sizeは条件付きの評価事実である。知識がなければ不完全として扱い、鍵・署名の妥当性や証明書の信頼を示す結果にはしない。

所有権を持つ曲線名は投影時に取得し、従来の公開フィールド`Option<&'static str>`へ流し込むためにメモリーをリークさせない。旧ラッパーをv1のまま保つという記述は、seedと利用箇所の移行を確認するまでの中間方針だった。

`SavedEvidence::from_bytes_with_knowledge`と`read_with_knowledge`は、明示的なsnapshotと評価日時でv1保存形式を読む。通常のv1 constructor・evaluatorが旧catalogを維持するという記述も中間段階のものであり、完成時の既定経路は前述の説明に従う。KBへの投影は評価日時と結び付き、`evaluate_with_knowledge`から`migration.assessment.v2.json`を生成する。catalogは`cryptographic-knowledge/2.0.0`、modelは`migration-decision-v2/2.0.0`である。採用したdecision tableの評価順はRustに残す。

Target IDは、正確な入力と出現箇所の同一性を維持する。v2のcandidate・decision IDには、選んだKBのdigestも結び付ける。検証は、そのsnapshot・日付・対象文脈で再計算する。参照先がもっともらしい別レポートを受け入れる方式ではない。

保存済みプロトコルには`saved-protocol.v1`のbindingを使い、名前空間は`tls.version`、`tls.cipher_suite`、`tls.group`、`ssh.kex`、`ssh.host_signature`、`ssh.marker`とする。不明なレコードから、保存済みのassuranceや耐性を引き上げない。Registry名とIDは一致が必要であり、別の数値IDに既知の名前を借用できない。版に応じたwire上の整合性確認は既存の保存形式パーサーに残す。再評価時にネットワーク通信やhandshakeは行わない。製品用プロトコル候補と一次資料の全件確認が未完了という記述は、この中間時点の状態である。

明示的な`assess --kb-dir`は、v2とknowledge receiptを出力する。receiptには、今回のevaluator、参照レコード、実際に公開したレポートのバイトを記録する。v1入力には元のrule digestがないため、rulesはnullとする。収集時のKBが不明な場合に現在のKBで補ったり、収集者の真正性を示したりはしない。v1出力を保証する既存writerはv2 reportを拒否し、新しいwriterには明示的な名前を付ける。

## 識別の一元化と範囲を限定した正規化

採用済みAlgorithmレコードは、正規の`(namespace, identifier)`を直接索引に持つ。別名・OID・外部名前空間は、別の`identity.v1`レコードで記述する。aliasは有効なcanonical identityと矛盾できない。適用可能なcanonical projectionが複数あればunknownとする。アルゴリズムの追加ごとに、canonical nameを重複登録する必要はない。

source normalizerは`target_ref`で識別対象を参照する。`values`に追加できるのは、上限付きの公開パラメーターbindingと、対応済みのselector・parameter admission flagだけであり、namespace・name・purposeを再定義できない。言語制限があれば、観測の正規化時も含め、入力の言語が一致しなければならない。言語情報のない問い合わせでは、言語固有の対応表を使わない。handlerはmatcherのscopeで言語を選択し、canonical identityのaliasは言語に依存させない。

曲線の共通問い合わせは、役割付きの採用済み記述子と、条件付きの`field_bits`主張を使う。DER形状の抽出、ソースのパラメーター確認、評価は同じ記述子を参照し、OID・長さの表を個別に保持しない。曲線bindingは、固定したUpstreamのOID・formとも一致する必要がある。アルゴリズムのパラメーター規則は`interpret_named_curve`を要求し、ローカルな`curve.<oid>`の幅対応表は認めない。レコードの検証状態・適用日と、不明な前提条件の扱いはここにも適用する。

constructionの各componentには、上限付きの任意の`parameters`を持たせる。既定値は空である。既存primitiveの役割別パラメーターを記述し、共通assessorを使う。別の安全性catalogにはしない。識別対象の既定パラメーターと、入力から得た矛盾する値を、暗黙に上書きして解決しない。

migrationは移行元とuse caseの組で索引化し、監査用に適用条件を保持する。candidate・requirementの件数などは利用前に制限する。重複するcandidateは、requirement・step・sourceを統合する。重なり得る条件がunknownなら、必要条件を黙って捨てず、移行準備完了という判断を止める。

Nodeの有限アダプターは、`source.node.module:*`、`api:*`、`type:*`、`key_property:*`、`factory_selector`を参照する。APIデータは、実装済みの`keypair`、`signer_factory`、`reference`から役割を選ぶ。初期のkeypair・factory selectorは引数0だけに対応し、他の位置は拒否する。誤ったcall shapeで解釈しない。型のtargetは共通のAlgorithm投影を使う。JavaScript・TypeScriptは言語共通のNode bindingを利用し、handlerの適用はmatcher scopeで制限する。既存の平坦な代入解析で参照を確定できない入れ子のobject optionsには、保守的な表示保護を適用する。

Rustは`source.rust.crate`、`type`、`generation`、`receiver`、`tls_type`、`tls_method`を使う。crate記述子は既存のtuple-keypair解析の適用を宣言し、receiverは位置0・1だけを選べる。wildcard importも、範囲を制限したローカルbindingとして扱う。crateの読込、依存解決、コード実行、TLS交渉は行わない。

C#は`source.csharp.class`と、長さに上限を設けた最長一致の`prefix`を使い、既存の意味上の役割、Algorithm target、3つの既存ルール群を選ぶ。classの完全一致をnamespace prefixより優先する。`parameter`、`parameter_family`、`generation_parameters`、`component`はcanonical targetを指定し、`operation`、`factory`、`init`、`constructor_selector`、`crypto_operation`は既存の構文・状態経路を選ぶ。データ定義のstate machineは実行しない。

factory keyはrole・family・methodから成る。PQC factoryにはfamilyの明示が必要である。familyのwildcardは古典方式・constructionの互換行だけ、methodのwildcardはconstructionの参照だけに許す。selectorなしと、既存の引数0 selectorを区別し、selectorの必須・任意も指定する。符号化された鍵バイトをselector経由でアルゴリズムのパラメーターにしない。familyの互換性は、名前の前方一致による推測ではなく、採用済みfamily参照で判断する。

登録したsourceの引数spanは、明示snapshotを使うC/C++、PHP、C#、Python、JavaScript/TypeScript、Rustの既存表示解析へ渡す。新規APIでも値を保護し、型の付いた公開参照を維持する。不正な引数形状と、解決できない入れ子の値は保守的に保護する。

PHPは`source.php.class`、`static`、`compat`、`function`、`key_type`、`agreement_type`、`member`、`xml_method`、`guard_type`、`opaque_static`を使う。classは実装済みの役割・既存ルール群を選び、generationは既存tupleの2つの位置の役割を宣言する。functionは固定参照・鍵生成・署名参照・鍵共有参照を区別し、引数位置と名前付きlabelに上限を設ける。既知の出力引数は古いローカル値を無効化し、不完全な出力記述子は拒否する。不明なcallは保守的に扱う。key-type定数はcanonical targetを選ぶが、ローカルな由来のない署名鍵をRSAと決め付けない。PHP extensionの読込、実行時の版・実装検証・実行成功の確認は行わない。

JOSEは`source.jose.module`、`method`、`algorithm`、`options`を使う。有限の署名アダプターには、既存の3引数options形状、propertyの一意性、対応するheader override、namespaceの安定性の確認を残す。module・method名と3つのoption/header keyはデータにする。algorithm識別子は共通Algorithmとsource normalizationを参照する。既存の純粋な相対wrapperも同じroot snapshotを使い、参照IDは実行単位のtraceで共有する。lexical bindingは解析したファイルごとに独立させる。アルゴリズムやparameter setを特定できるかに関わらず、秘密情報になり得る引数を保護する。JWAとしての妥当性、ライブラリが受け付けるselector、配備環境の対応は別々の主張として扱う。

`manifest.assessment_catalog_version`は必須であり、3要素の数値から成る正規形式とする。初期値は`2.0.0`である。`data_version`、`schema_version`、コード側のpolicy/model実行版とは分離する。v2のlive assessmentにある`catalog_version`と`knowledge.catalog_version`、保存済みv2 decision、receiptに選択した版を記録する。catalog IDは対応するassessment modelが固定する。データ版の変更でassessment・candidate IDが変わることはあるが、観測入力・target・assetのIDは維持する。v2 schemaは正規形式の版を受け入れ、保存結果の検証は指定したsnapshotで再計算する。互換性のないmodel・能力にはコードとschemaの対応が必要だが、catalogのデータ版更新だけで実行ファイルを更新する必要はない。

外部パッケージのI/Oは、対応するnative platformでcap-std/cap-fs-ext 4.0.3のdirectory capabilityを使う。内部の各path componentでlinkをたどらず、通常ファイルの確認と上限付きの読込を行う。Unixのopenはnonblockingとする。パッケージ内のpathには可搬なファイル名の部分集合を使い、device・stream・曖昧なWindows表記を拒否する。呼出側が選んだrootを明示的な権限境界とし、link・親ディレクトリ参照で別のrootを選べない。

レコードとRegistryのschema programは、コード側が所有するmodel定義である。渡された契約が一致することを確認した後、binaryに埋め込んだ対応schemaを使う。説明用annotationの変更は許すが、property名・enum・ref・制約・combinatorは意味のある差分として扱う。未知のschema programは実行しない。これにより、データ更新で検証を無効化したり、再帰的なvalidatorを持ち込んだりせずに、知識だけを更新できる。Upstreamとschemaの原本バイト・ハッシュは別途保持する。

このほか、次の有限のlookup名前空間を実装する。

- `source.ruby.namespace`、`class`、`constructor`：既存の1引数cipher選択と、保守的なnamespace・mutation解析を使う。methodの綴りはデータとする。
- `source.node.receiver`：methodから既存のsign・verifyの役割を選ぶ。
- `source.python.alias_module`：import moduleの完全一致と、修飾したsubmoduleを許す明示的なdescendants flagを使う。ドットの境界と既存のbinding確認を適用する。
- `source.display_api`：採用済みの公開callee名だけを扱い、生の引数を扱わない。
- `source.configuration`：採用済みのliteral provider・property・group値を扱う。コロン区切りのlistは、完全に取得でき、上限内のものだけを受け入れる。参照の検出は、利用可能性や交渉成立の主張にはならない。
- `source.c.selector`：selector名前空間と、literal・constantの形を区別する。
- `source.c.constructor`：固定の識別対象、selector・index・result role、または既存の鍵・context変換を選ぶ。raw-key selectorには別の集合を用いる。
- `source.c.operation`、`operation_target`、`output`、`transfer`：入力鍵の役割、登録済みalgorithm-role投影、既存のwrite barrier、生成鍵・鍵からのcontextへの既存の状態伝達を選ぶ。任意のstate machineは読み込まない。

検出ルールの明示targetは、取得したID・kind・scope・patternが実際のmatcherと一致するとき、source normalizationにも使う。同じIDのカスタム変更に、この対応を引き継がせない。言語・日付・採用確認を適用し、投影したアルゴリズムのassuranceは参照にとどめる。出典IDはprovenanceへ記録する。

`source.library`は、プロジェクト参照を表示するための不透明なlabel・markerを持つ。版・能力・アルゴリズムについては主張しない。既存の公開enumを使う呼出側との互換性を保ちつつ、選択したsnapshotにはRustのvariantを追加せず新しい参照を登録できる。採用済みの所有labelは、sourceの曖昧性比較とtarget不一致時のクリアにも使う。旧文言に含まれるlifecycleの主張は、seedに採用する前に一次資料で確認する。

## Assessment catalogの解釈方針：候補v1の記録

以下は候補段階の記録である。lifecycleの統合が未完了という記述は、タスク088で完了した出典・適用範囲付きのstandards統合により更新されている。

`classical_standard`は、互換catalogにおいて、公開された古典方式の仕様を表す分類である。現在の承認、適合性、実装検証、推奨を意味しない。特にFIPS 186-5のDSAは、過去に生成した署名の検証に限定されるため、該当するstandards・policyの条件で表す必要がある。過去の分類から新しい署名の生成を認めることはできない。このlifecycle統合は、候補の記録時点では未完了だった。

`draft`は標準化前の提案familyを識別する場合がある。文書自体の公開状態は別に記録し、この分類によってCRYSTALSの提案をIETF draftにしない。過去のTLS draft groupは、IANAでcode pointがobsoleteになった場合も、FIPS ML-KEMのgroupと区別する。

理想的な探索・衝突の指数は、明示的なoracle modelに基づくローカルな数学的解釈である。運用上のsecurity bitsの推定や、古典的な弱点がないという主張ではない。classical concernのレコードがない場合は、今回の問い合わせについてcatalogに列挙した懸念がないという意味であり、古典的安全性の証明にはならない。unknown・既定値のために事実を重複登録する必要はない。

`unverified_combiner_no_resistance_inference`は、この解析器の知識と検証の限界を記録する。componentを識別できても、combiner実装、構成の証明、runtime、プロトコル配備の検証を終えたことにはならない。連結の構文やRegistryへの収録だけで、構成全体の量子耐性を判定しない。

## 条件付き推奨と翻訳の投影

schema 1の実装途中では、findingに対するローカルな推奨と、primitiveの移行候補を分離した。`recommendation`は、`match_field`、`match_value`、型付きの`when`、上限付きの`order`、`terminal`、任意の`action_ref`を持つ。anchorは有限の構造化finding・language項目に限定する。生のprogram、source読取指示、式評価、network操作を受け付けない。

英語のaction messageは、既存の公開action項目を提供する。`output_id`は外部actionのIDを維持し、messageの`action_id`は英日対応に使うvariantを識別する。任意の例は、閉じた3項目`example.language`、`example.before`、`example.after`で表す。これは未公開KB形式の内部表現であり、公開済みv1 inventory/contextやv2 assessmentの出力契約を変更するものではない。

上限付きのadvice indexには採用済みの行だけを登録する。前提条件が欠ければunknownであり、actionやterminalによる打切りを起こさない。版の宣言は、正確な数値文字列、constraint・未解決、欠落に分ける。正確な文字列でも、導入済みruntimeやproviderの能力を示すわけではない。advice recipeは適用範囲を明示する。seed採用完了まで既定・旧推奨経路を移行中としていた記述は、中間段階のものである。

表示messageは、適用日が重ならない`(action_id, language)`で索引化する。選択したsnapshotは`ScanDocument`がprivateに保持する。ルールの翻訳には、同じmatcherと編集時の元のcopyが必要であり、カスタムcopyは維持する。HTMLの両言語、Markdown、単独のルール説明に、この取得済みの識別情報を使う。

翻訳が欠落・draftの場合は、未登録と分かる元の文章をfallbackに使い、同じIDの旧翻訳を借用しない。advice variantの翻訳は、既存のgroupingを通じて選択した英語payloadに対応させる。同一payloadに矛盾するlocale identityがあればunknownとする。参照した採用済みdisplay・adviceのレコードは、すべて出力receiptへ記録する。

## 適用範囲付きの制限と参照の分類

`standards_restrictions`のtext-list主張は、過去のstandardization分類と別に、適用範囲を明示したstandards上の注記を持つ。適用する注記は量子リスクを消さずに、既存concern listへ追加する。条件が欠ける場合に制限を適用しない。DSAの候補はFIPS 186-5のSection 4を記述するものであり、組織のcomplianceや、あらゆる状況での操作禁止を判定するものではない。

採用済みの`status.<code>` messageは、対応する英日の説明を提供する。migration assessmentは表示文言をprivateに保持し、選択したsnapshot・評価日と結び付ける。canonicalなv2 JSON項目は維持する。表示のsourceレコードもprovenanceに含める。初期のlive-scanの診断・copyと残る旧用語に最終利用箇所の監査が必要という記述は、中間段階のものである。

公開参照のclassifierは、`advice.flag:*`のdetection記述子を使う。対象は有限のfinding項目・宣言済みdependency名であり、比較はequality・prefix・contains、明示的な大小文字の扱い、任意のecosystem除外に限る。loaderは採用済み記述子を128件、fact名を16個に制限する。これはローカルな推奨分類の事実であり、導入済み能力の主張やsource読取指示ではない。advice条件は型付きの`not_equal`にも対応する。比較対象が欠ければunknownとし、条件範囲の重複確認では等値・不等値の矛盾も調べる。

## 事実の表示とv1編集画面での選択肢

`message-capability.v1`は、表示項目・step内で、capabilityの`library.version`の境界値だけを置換できる。例は`{{kb:cap:node-keygen-ml-dsa-44#version_min}}`と`{{kb:cap:node-keygen-ml-kem-768#version_max_exclusive}}`である。式ではなく直接参照とする。参照するcapabilityには該当rangeがちょうど1つ必要である。

参照整合性と採用確認に加え、置換はtextあたり8箇所、recordあたり128箇所、展開後のtextは4KiBを上限とする。message・factの利用可否にはcatalogの日付を適用する。表示した版の境界だけでは、provider・OS・native backend・build・実際の版・操作入力がcapability条件を満たすと判断しない。確認範囲の上限を、廃止・非推奨の日付へ読み替えない。

共通APIは、展開したrecordデータと参照IDを返す。advice、英日表示、生成ルールのmetadataがこれを使う。digest・diffの正本は編集時の元バイトとする。事実が欠落・期限切れなら該当messageを出さないが、独立した既知のconcernは残す。新しいengine capabilityの宣言が必要であり、detection adapterとは区別する。diffには直接のfact参照を含める。この表示機能によって、出力schemaやv1入力形式を変更しない。

migration formのprivate target responseは、session snapshotから採用済みcatalogの選択肢と、具体的な子parameter名を返す。条件がunknownのmigration主張からは選択肢を出さない。既存のmigration-context v1の語彙とuse caseの対応は互換性のfilterであり、すべての状況に適した候補という主張ではない。SLH-DSAのようにv1で表せないfamilyは、v1書込用に提示しない。v2 assessmentは、データに基づく独自の候補を報告できる。

選択したcatalogが空でも、旧frontendの選択肢へ戻らない。KBなしの旧UI fallbackがseed・既定経路の移行待ちという記述は中間段階の状態である。context-v2の保存形式は導入しない。

## 公開selectorの事実とソースの保護

既存パーサーの役割が選んだ正確なliteral範囲には、解決済みの公開algorithm IDを付け、detector間で伝達できる。これは一時情報であり、範囲や周辺引数を新しいwire fieldとして出力しない。このliteral内のlexical observationは、lexical assuranceと参照用途のまま扱う。

payload・鍵引数中の別の単語は、公開selectorと同じ名前でも不透明として保護する。再代入、headerの矛盾、不明なAPI roleがある場合、その範囲の公開を認めない。source全体・引数のmaskingは独立して継続する。

型付きのcanonical named targetは、明示source projectionがない場合、共通の採用済みidentity indexで解決する。明示された言語別projectionがあれば、その一致が必要である。parameterの解釈には個別の許可が必要であり、identityが既知という理由で未知のparameterを認めない。rawなlexical認識にも、明示的な語彙を引き続き要求する。

これにより、新規登録したAPI targetが、別管理の綴り表に載っていないために正規化で消える問題を防ぐ。実際に参照したcanonical identityをreceiptへ含める。payloadを含まない単純なgeneration・import構文は、従来のfinding ID入力を維持する。不透明な引数には、引き続き保護済み表示データを使う。

## レビューでの修正：不明な条件と標準の適用範囲

既存の公開Rust型AlgorithmAssessmentは、必須fieldを追加せず構築できるようにする。互換用のconcern vectorは内部でengine metadata用の予約prefixを使い、curated concernから偽造できないようにする。公開accessorとv2 serializationでは、classical concern、説明としてのstandard restriction、知識の適用可否の不確実性を分ける。v2 JSONには任意項目`standards_restrictions`、`knowledge_uncertainty`を追加し、過去のv1出力schemaは変更しない。

採用済みの条件付きconcernでも、適用可否がunknownならPassを止める。既知のparameter、量子リスク、独立して既知のriskは消さない。任意のconcern分類が存在しない場合を、既知の条件付き主張とは扱わない。standardの適用範囲の注記から、科学的な弱点や、プロジェクトの違反・採用を断定しない。別の属性がunknownでも、独立して既知の量子・古典riskはローカルpolicy上のriskとして残す。

### 登録ルールの識別とliteral import

完全一致する採用済みsource記述子は、外部rule IDとは独立して有限のhandlerを選ぶ。内部dispatch aliasによってカスタムルールへ権限を与えない。source-factsの登録は、draftも含めてパッケージあたり128件までとする。追加登録も既存のparsed treeを再利用し、残りのmatch・byte budgetを共有する。構文・状態解析の能力はコンパイル済みコードに残す。

regex記述子では`values.selector: go_import`を選べる。selectorは実際のGo import literalをファイルごとに一度解析し、採用済みの各regexをpath全体へ適用する。暗号package名の対応表を内蔵しない。未知のselectorは拒否する。comment、通常のstring、Go以外のファイルをimportの根拠にしない。未登録のカスタムルールは一般のregexの意味を維持する。

このselectorを使うパッケージは、`regex.v1`に加えて`go-import.v1`を宣言する。selectorは独立したadapterではない。これにより、literal-import選択に非対応の実行ファイルが、一般のregexとして誤って受け入れることを防ぐ。

### v2の候補の境界

用途別の移行候補には、古典方式のuse caseの宣言を必要とする。用途不明のRSA参照から、署名の置換候補を選ばない。署名用途が宣言されたRSAには、配備の前提条件が不明でも、ML-DSA・SLH-DSA候補を示せる。初期catalogは、すでにPQCであるML-DSA署名や、AES暗号化の置換を返さない。

v2のgolden testはこの境界を維持し、v1の汎用候補listへ戻さない。この候補の違いは、seedの採用確認の状態とは独立した設計である。

### 戻り値の形状を追跡しないPHP参照

`php-reference-only-keygen.v1`は、Compatの鍵生成記述子に`operation: keygen`だけを持たせることを許す。採用済みcallとalgorithmの識別は行うが、pairの両方の役割がなければ、既存のvalue extractorはunknownを返す。数値・名前付きのdestructuringやindexingへkey typeを伝達しない。

これは、Compat ML-DSAの`signingKey`・`verificationKey`という名前付きarrayに使う。連想arrayの状態追跡を新たに実装するものではない。extensionの文書化済み数値pairは、完全で検証済みのrole宣言を維持する。片方だけのpairや未知のroleは不正とし、このcapabilityに非対応の実行ファイルはパッケージを拒否する。extension・Compatのmethod名と戻り値形状は、似たclass名から推測せず、それぞれ独立に確認する。

## 上限を設けたpolicyと利用者向け表示

`hybrid-monitor.v1`は、booleanのローカルpolicy fact `negotiated_hybrid_monitor`を宣言する。engineは、既知のparameter、concern・unknownのguard、正確なrole、検証済みsessionのassurance、適用する既知の用途を保ったうえで参照する。欠落、false、draft、期限切れ、条件付きunknownではMonitorを認めない。combiner実装が未検証なら量子リスクはunknownのままである。旧status tokenの語彙は、固定したv1検証にだけ残す。

`report-equivalence.v1`は、採用済み英語rule messageに、上限付きの`equivalence_group`を許す。利用者向け表示への投影には、取得済みcategory・description・hintの完全一致を必要とする。evidence、位置、risk、欠落・redactedの境界を維持する。異なるsnapshotや呼出側のcopyが、別groupのmetadataを借用できない。machine recordとIDは個別のまま変更しない。

migrationの`requirements`は対応の前提条件を記述し、`constraints`とactionの順序付きstepは必須の検証作業を保持する。実装検証は配備前に必要なactionであり、架空のcontext-v1の対応booleanにはしない。新しいrequirementがunknownでもreadinessを止める。candidateの英日messageは、同じ取得済みsnapshot・traceを使い、canonicalなmachine stepを維持する。翻訳がない・曖昧な場合はfallbackを使う。Markdown・HTMLの双方に必要な確認を表示する。

選択的なprivacy処理が再利用できるのは、言語が一致する既存のglobal call shape、または完全一致する採用済みPHP公開鍵static import roleだけである。後者で公開できるのは位置0だけで、追加引数と未対応の名前付き引数は保護する。helperが返す最終booleanも実際の判定に使う。末尾名、別namespace、C関数の大小文字違いではshapeを借用できない。未確認の引数layoutには保守的なliteral maskingを維持し、近くの通常の文は読める状態に保つ。この規則から暗号機能の対応を判断しない。

## 表示語彙とparameter診断

有限の`display-text.v1`は、`lookup.v1`のうち、`display.token:<ASCII-UPPERCASE-TOKEN>`というkeyと1つの`spelling`値、または値を持たない単一の`display.shape:tls_suite`を許す。どちらもローカルな表示policyであり、algorithmの識別や安全性の主張ではない。language・target・rule・messageの参照は禁止する。適用日違いの版も含め、パッケージあたり128件までとし、sourceのscan前に超過を拒否する。

同じsnapshotが、ASTのlexical prefilterとcoreの表示範囲投影へ、正確なtoken集合を提供する。構文、shadowing、scope、正確なspanの検証、上限付きTLS識別子grammar、privacyはRustの責務に残す。分類レコードの参照IDも記録する。データ更新によってtokenを追加でき、parserの変更やlive API要求の降格を伴わない。既存の21個の完全一致tokenとTLS shapeは、固定baselineから独立に採用確認し、元のRustの2つの単語listを削除した。

整数領域のparameter欠落は、選択した公開DER bindingの既存`dsa_sequence`解析strategyと、観測したparameter kindで診断する。互換用の表示名overrideで診断を選ばない。strategyは既存ASN.1 parserを実行し、アルゴリズム専用parserを新設しない。
