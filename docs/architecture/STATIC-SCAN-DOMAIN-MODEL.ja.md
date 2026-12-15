# 静的スキャンのドメインモデル

`pqc-scan scan` の変更をプランモードで検討するときに、この文書を参照してください。対象はリビジョン `d5006fbf290ec140f73575a21c256e82e9987cc9` の静的スキャンです。ファイルの選択から、コアでの検査、CLI の終了コードまでを扱います。判定行と受入例の番号は英語版に対応します。 [英語版](STATIC-SCAN-DOMAIN-MODEL.md) · [スキャンガイド](../user/SCANNING.ja.md#diagnostics) · [診断情報の設計](../architecture.md#inspection-diagnostics-task-018)

## 概念と関係

| 概念 | 意味と実装上の対応 |
|---|---|
| 検査範囲 | 指定したルートと、`ignore`、除外条件、ファイルサイズ上限を含む選択方針。入力は `ScanConfig` と `ScanSelection`、診断情報上の表現は `InspectionScope`。 |
| 選択ファイル | ファイル列挙処理で検査対象に選ばれたファイル。検査用の読み込み前に数えるため、その後に読み込みに失敗したファイルも含まれる。従来の `scanned_files` もこの件数を指す。 |
| 検出器の結果 | 読み込んだファイルに対して検出器が返す状態と、得られた検出・観測。`Complete` でも検出はゼロになり得る。検出器がエラーを返した場合は、`DetectorStatus` の値とは別にファイル単位の判定に用いる。 |
| ファイルの検査結果 | 読み込みと各検出器の結果から、選択ファイルごとに一つ決める最終区分。取得できた根拠と診断情報も保持する。 |
| 検査状態 | 設定を適用した範囲をどこまで検査できたかを示す、スキャン全体の状態。`CoverageSummary` の集計から `InspectionStatus` を求める。`ScanDocument` は集計、診断情報、従来の `ScanResult` を保持する。 |
| 検出結果 | ルールに一致した検出を正規化した `Finding`。`--fail-on` の判定に使う重大度を持つ。検出件数と検査の完了は独立している。 |
| コマンドの結果 | 実行エラーと CLI の終了判定を反映したプロセスの終了コード。検査が未完了でも、取得済みの検出結果やレポートが残る場合がある。 |

```mermaid
flowchart TD
    S["指定ルートと選択方針"] --> W["ファイルの選択"]
    W --> P["列挙できた方針上の除外"]
    W --> N["列挙できない項目があり得る旨の注記"]
    W --> E["処理を継続できる列挙エラー"]
    W --> F["選択ファイル"]
    F --> R["検査用の読み込み"]
    R -->|"読み込み成功"| D["検出器の結果"]
    R -->|"読み込み失敗"| O["選択ファイルごとの最終区分"]
    D --> O
    D --> H["保持する検出結果"]
    P --> C["検査範囲の集計と診断情報"]
    N --> C
    E --> C
    O --> C
    C --> T["検査状態"]
    C --> B["指定されたレポート"]
    H --> B
    T --> G["CLI の終了判定"]
    H --> G
    B -->|"出力成功"| G
    G --> X["終了コード 0・2・3"]
    A["レポート書き込み失敗などの実行エラー"] --> Y["終了コード 1"]
```

対象選択と検査は `walker.rs` と `pipeline.rs`、検査範囲と状態の型は `diagnostic.rs`、終了コードの判定は CLI の `main.rs` にあります。 [対象選択](../../crates/pqc_scan_core/src/walker.rs) · [検査処理](../../crates/pqc_scan_core/src/pipeline.rs) · [診断情報](../../crates/pqc_scan_core/src/diagnostic.rs) · [CLI](../../crates/pqc_scan_cli/src/main.rs)

## 対象選択の判定表

列挙したパスが複数の除外条件に当てはまっても、除外件数には一度だけ加えます。既定のパス除外は、選択したルートからの相対パスで判定します。 [独自の除外パス](../user/SCANNING.ja.md#custom-exclusions)

| 判定行 | 条件 | スキャンへの影響 |
|---|---|---|
| S1 | ルートにアクセスできない。探索のイテレータがエラーを返す。または、ルートに `.pqcignore` があり、アクセス・読み込み・解析のいずれかに失敗する。 | 実行エラーを返す。終了コードは E1 を適用する。 |
| S2 | `ignore` の条件により、列挙処理に現れない項目があり得る。 | 未列挙の項目があり得ることを注記する。件数は不明として扱い、この注記だけで検査状態は変わらない。 |
| S3 | 列挙されたディレクトリエントリに継続可能な ignore 設定エラーが付いている。または、ファイル候補が通常ファイルの確認やメタデータの取得に失敗する。 | `enumeration_failed_entries` を加算して診断情報を記録し、扱えるエントリの処理を続ける。通常ファイル以外の候補は、そのパス経由で内容を読まない。 |
| S4 | 列挙したパスが除外方針に該当する、サイズ上限を超える、または既定のバイナリ判定で除外される。 | `excluded_enumerated_files` を加算し、理由を記録する。方針による除外は検査範囲の外として扱う。 |
| S5 | ファイルが選択条件を満たす。 | `selected_files` を加算し、検査用の読み込みを試みる。バイナリ判定用の事前読み込みに失敗しただけなら、ファイルは選択対象に残る。 |

`--include-non-scannable` は既定のバイナリ除外を解除します。既知の秘密鍵や鍵ストアのパスは、このオプションや `.pqcignore` の否定パターンを指定しても、内容を読む前に除外します。公開証明書などの候補には、内容によるバイナリ判定を適用しません。`--exclude-tests` は選択時にテスト用のパスを除外します。本体コードとテストが混在する Rust ファイルでは、テスト専用と確認できた範囲の検出だけが除外され、選択件数は変わりません。 [バイナリ形式の扱い](../user/SCANNING.ja.md#通常は除外するバイナリ形式を含める) · [テストコードの除外](../user/SCANNING.ja.md#exclude-test-code) · [秘密鍵ファイルの除外](../user/SCANNING.ja.md#secret-files)

## 検査状態の判定表

### ファイル単位の最終区分

表を上から評価し、最初に当てはまった行を使います。F2 の「集計に使える結果」は、区分を決める時点で少なくとも一つの検出器が `Complete` を返したか、検出が一件以上得られたことを指します。`DetectorOutcome::new` は、検出を伴う `NotApplicable` を `Partial` に補正し、その検出を保持します。

| 判定行 | 選択ファイルの条件 | 加算する項目 |
|---|---|---|
| F1 | 検査用の読み込みに失敗した。 | `read_failed_files` |
| F2 | 検出器が `Partial` または `Truncated` を返した。あるいは、検出器の失敗か `Unsupported` があり、集計に使える結果も得られた。 | `partial_files` |
| F3 | 検出器がエラーを返した。 | `analysis_failed_files` |
| F4 | 検出器が `Unsupported` を返した。 | `unsupported_files` |
| F5 | 検出器が一つもないか、検出器が `NotReported` を返した。 | `unknown_files` |
| F6 | 検出器が `Complete` を返した。 | `analyzed_files` |
| F7 | 各検出器の結果が `NotApplicable` だった。 | `not_applicable_files` |

選択件数は、読み込み成功と失敗に分かれます。読み込みに成功した各ファイルは、さらに六つの区分のいずれかに入ります。

```text
selected_files = read_ok_files + read_failed_files
read_ok_files = analyzed_files + partial_files + analysis_failed_files
              + unsupported_files + not_applicable_files + unknown_files
```

列挙エラーは、この式の外でエントリ単位に数えます。方針で除外したファイルも別途集計します。従来の `skipped_files` には方針による除外と選択時の失敗の両方が含まれ得るため、内訳は診断情報の集計を使って確認します。 [ファイル結果の集計](../../crates/pqc_scan_core/src/pipeline.rs#L205) · [列挙結果の集計](../../crates/pqc_scan_core/src/walker.rs#L127)

### スキャン全体の状態

表を上から評価し、最初に当てはまった行を使います。`failures` は `read_failed_files`、`analysis_failed_files`、`enumeration_failed_entries` の合計です。`incomplete` は `partial_files` と `unsupported_files` の合計です。

| 判定行 | 条件 | `coverage.status` |
|---|---|---|
| C1 | `failures > 0` かつ `read_ok_files == analysis_failed_files`。選択件数がゼロで列挙エラーがある場合も含む。 | `failed` |
| C2 | `failures > 0` または `incomplete > 0`。未対応だけで検出ゼロの場合も含む。 | `partial` |
| C3 | `unknown_files > 0`。 | `unknown` |
| C4 | 上記以外。有効な検査範囲に対象ファイルがない場合や、検出器の結果が `NotApplicable` だけの場合も含む。 | `complete_within_scope` |

`complete_within_scope` が示す完了は、選択条件を適用した範囲と、その範囲に適用できる検査に限ります。範囲外の暗号利用や実行時の利用は、この状態から判断できません。 [検査状態の集計処理](../../crates/pqc_scan_core/src/diagnostic.rs#L399)

## CLI 終了コードの判定表

`scan` の引数解析が成功した場合に、表を上から評価して最初に当てはまった行を使います。引数解析のエラーは Clap の規約に従います。終了判定まで進んで検査が未完了なら、`--require-complete` の指定に関係なく標準エラーに警告を出します。`--diagnostics` は検査状態による終了判定とは独立して `diagnostics.json` の出力を指定します。

| 判定行 | 条件 | 終了コード | レポートの扱い |
|---|---|---:|---|
| E1 | ルートにアクセスできない、探索を継続できない、書き込みに失敗したなどの実行エラーがプロセスのエントリーポイントに返る。 | `1` | 書き込みに失敗する前に出力されたファイルが残る場合がある。 |
| E2 | `--require-complete` を指定し、検査状態が `complete_within_scope` 以外。 | `3` | 指定されたレポートを出力してから判定する。E3 より優先する。 |
| E3 | `--fail-on high` または `--fail-on critical` を指定し、保持した検出結果の重大度が指定したしきい値以上。 | `2` | 指定されたレポートを出力してから判定する。 |
| E4 | 上記のどの条件にも該当しない。 | `0` | 指定されたレポートを出力済み。未完了の警告が出ても、E2 と E3 の条件を満たさなければ `0`。 |

実行エラーは `main` で終了コードに変換し、検査状態と検出の重大度はレポート出力後に判定します。 [実行エラーの変換](../../crates/pqc_scan_cli/src/main.rs#L228) · [出力と終了判定の順序](../../crates/pqc_scan_cli/src/main.rs#L469) · [利用ガイド](../user/SCANNING.ja.md#diagnostics)

## 既存テストに対応する受入例

期待結果は既存テストの記述に基づきます。CLI の単体テストがコマンド内部の状態やエラーを確認している場合は、プロセスの終了コードへの変換と区別して記載します。

| 受入例・判定行 | 入力と操作 | 期待結果 | 既存テスト |
|---|---|---|---|
| A1 · S4–S5 | `main.py` と `integration/` 配下のファイルをスキャンする。ルートの `.pqcignore` で `integration/` を除外し、再スキャンする。 | 選択件数は 2 から 1 になる。`.pqcignore` 自体を含む除外件数は 2。残った `main.py` の検出 ID は同じ。 | [`custom_exclusions_are_recorded_and_change_only_selected_paths`](../../crates/pqc_scan_cli/tests/test_selection.rs#L36) |
| A2 · S4 | 既知の秘密ファイルと `public.txt` を含む入力で、`.pqcignore` の否定パターンを適用する。バイナリを含める指定の有無を変えてスキャンする。 | 検査用の読み込み処理が受け取るのは `public.txt` のみ。既知の秘密ファイル自体をルートに指定すると、選択件数はゼロで読み込み処理は呼ばれない。 | [`secret_files_never_reach_reader_or_detectors_even_with_scope_override`](../../crates/pqc_scan_core/src/pipeline.rs#L1439) |
| A3 · F5–F6, C3–C4 | 一致するルールがないファイルを、`Complete` を返す検出器と、空リストを返す従来の検出器でそれぞれ検査する。 | どちらも検出ゼロ。前者は解析済み 1 件で `complete_within_scope`。後者は不明 1 件で `unknown` となり、`DetectorNotReported` の診断が残る。 | [`detailed_scan_distinguishes_empty_success_from_legacy_unknown`](../../crates/pqc_scan_core/src/pipeline.rs#L1782) |
| A4 · F1, C2 | 3 ファイルを選択し、1 ファイルの読み込みが失敗する。解析できた 2 ファイルのうち 1 ファイルから検出を得る。 | `selected_files = 3`、`read_failed_files = 1`、`analyzed_files = 2`、検出 1 件、状態は `partial`。診断情報には失敗したファイルが残り、生のエラー本文は含まれない。 | [`read_failure_retains_other_files_and_legacy_selected_count`](../../crates/pqc_scan_core/src/pipeline.rs#L1811) |
| A5 · F2–F7, C2–C4 | 1 ファイルに対して、検出器が返す状態を変えて検査する。検出を伴う `NotApplicable` も含める。 | `Unsupported`・`Partial`・`Truncated` は `partial`、`NotReported` は `unknown`。`Complete` と検出ゼロの `NotApplicable` は `complete_within_scope`。検出を伴う `NotApplicable` はその検出 1 件を保持し、`partial` になる。 | [`detailed_statuses_partition_files_without_claiming_false_completeness`](../../crates/pqc_scan_core/src/pipeline.rs#L1948) |
| A6 · F3, C1 | 選択された唯一のファイルは読み込めるが、検出器がエラーを返す。 | 検出ゼロ、解析失敗 1 件、状態は `failed`。 | [`all_detector_errors_are_failed_not_empty_success`](../../crates/pqc_scan_core/src/pipeline.rs#L1877) |
| A7 · S3, C1, E2 | 選択件数がゼロとなる入力に、不正な Git ignore パターンを含める。`--diagnostics --require-complete` を指定する。 | `selected_files = 0`、`enumeration_failed_entries = 1`、状態は `failed`、終了コードは `3`。不正なパターンの原文は標準エラーにも診断情報にも含まれない。 | [`require_complete_rejects_broken_ignore_policy_even_with_no_selected_files`](../../crates/pqc_scan_cli/src/main.rs#L852) |
| A8 · E2 が E3 に優先 | `RS256` の検出があり、動的な依存関係の検査が完了しない入力をスキャンする。`--require-complete --diagnostics --fail-on high` を指定する。 | 終了コードは `3`。`require-complete` のメッセージが表示され、`report.json` と `diagnostics.json` が残る。 | [`require_complete_returns_three_before_finding_threshold_and_keeps_reports`](../../crates/pqc_scan_cli/src/main.rs#L790) |
| A9 · E3 | 重大度 `critical` の検出がある入力を `--fail-on critical` でスキャンする。 | コマンドは `FailThreshold` を返し、プロセスの終了コードは `2` に対応する。`report.json` が残り、標準エラーにしきい値を表示する。 | [`scan_command_returns_fail_on_threshold_exit_code`](../../crates/pqc_scan_cli/src/main.rs#L1109) |
| A10 · C4, E1, E4 | `--require-complete --fail-on high` を指定して空ディレクトリをスキャンする。同じ指定で、存在しないルートと書き込めない出力先のケースも試す。 | 空ディレクトリは終了コード `0` で、未列挙の項目があり得る旨の注記は表示される。存在しないルートと出力先の問題は実行エラーを返し、`main` で `1` に変換される。 | [`require_complete_accepts_empty_scope_and_operational_errors_stay_errors`](../../crates/pqc_scan_cli/src/main.rs#L817) |
| A11 · F2, E4 | `RS256` への参照と構文エラーを含む JavaScript ファイルを、`--require-complete` と `--fail-on` を指定せずにスキャンする。構文エラーを直して再スキャンする。 | どちらも終了コード `0`。部分成功のファイル数は修正前が 1、修正後が 0。`JWT_RS256` の検出 ID と行番号は同じ。 | [`malformed_source_retains_findings_without_claiming_completed_analysis`](../../crates/pqc_scan_cli/tests/semantic_repairs.rs#L160) |

## プランに含める項目

1. 要求された変更を、影響する概念と判定行に対応づけてください。変更する行は、現行の条件・結果と提案後の条件・結果を示してください。
2. 各変更について、確認できる範囲で入力、選択件数、保持する検出結果、診断情報、検査状態、出力ファイル、CLI 終了コードを示してください。有効な空の検査範囲と列挙エラーで選択件数がゼロになった場合のように、隣接する判定行を通る例も含めてください。
3. 影響する契約ごとに、対応する受入例と実装の入口を挙げてください。意図した結果の一部しか既存テストで確認していない場合は、足りないアサーションを示してください。対象選択は列挙処理、ファイル単位と全体の検査判定はコア、終了コードは CLI に対応づけます。互換性と検証の要件はリポジトリの指示に従ってください。 [`AGENTS.md`](../../AGENTS.md)
