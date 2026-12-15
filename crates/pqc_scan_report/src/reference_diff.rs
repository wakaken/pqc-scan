//! Bounded HTML-only comparison of protected reference strings, never a source patch.
use std::fmt::Write;

use crate::ReportLanguage;

fn escape(s: &str) -> String {
    crate::japanese::html(s).replace('\r', "&#13;")
}
fn label(lang: ReportLanguage, en: &str, ja: &str) -> String {
    if lang == ReportLanguage::Ja { ja } else { en }.into()
}

/// A small language-neutral lexer. Unknown syntax remains readable plain text.
/// Each input byte is visited once; oversized lines bypass token markup.
pub(crate) fn highlight(text: &str) -> String {
    if text.len() > 4096 {
        return escape(text);
    }
    let mut out = String::new();
    let mut chars = text.char_indices().peekable();
    while let Some((start, c)) = chars.next() {
        let class = if c == '"' || c == '\'' {
            "syntax-string"
        } else if c.is_ascii_digit() {
            "syntax-number"
        } else if c.is_alphabetic() || c == '_' {
            "syntax-word"
        } else {
            out.push_str(&escape(&c.to_string()));
            continue;
        };
        let mut end = start + c.len_utf8();
        let escaped = false;
        advance_spans(&mut chars, class, &mut end, escaped, c);
        let token = &text[start..end];
        let class = if class == "syntax-word" {
            if matches!(
                token,
                "import"
                    | "from"
                    | "const"
                    | "let"
                    | "var"
                    | "fn"
                    | "func"
                    | "return"
                    | "try"
                    | "catch"
                    | "except"
                    | "if"
                    | "else"
                    | "new"
                    | "public"
                    | "class"
                    | "use"
                    | "def"
                    | "package"
                    | "include"
            ) {
                "syntax-keyword"
            } else {
                ""
            }
        } else {
            class
        };
        append_token(&mut out, token, class);
    }
    out
}

fn advance_spans(
    chars: &mut std::iter::Peekable<std::str::CharIndices<'_>>,
    class: &str,
    end: &mut usize,
    mut escaped: bool,
    c: char,
) {
    while let Some(&(i, next)) = chars.peek() {
        if class == "syntax-string" {
            chars.next();
            *end = i + next.len_utf8();
            if next == c && !escaped {
                break;
            }
            escaped = next == '\\' && !escaped;
        } else if next.is_alphanumeric() || next == '_' {
            chars.next();
            *end = i + next.len_utf8();
        } else {
            break;
        }
    }
}

fn append_token(out: &mut String, token: &str, class: &str) {
    if class.is_empty() {
        out.push_str(&escape(token));
    } else {
        write!(out, "<span class=\"{class}\">{}</span>", escape(token)).unwrap();
    }
}

#[derive(Debug, PartialEq)]
struct Row<'a> {
    old: Option<usize>,
    new: Option<usize>,
    sign: char,
    text: &'a str,
}

fn rows<'a>(before: &[&'a str], after: &[&'a str]) -> Vec<Row<'a>> {
    let width = after.len() + 1;
    let mut lcs = vec![0u16; (before.len() + 1) * width];
    for i in (0..before.len()).rev() {
        for j in (0..after.len()).rev() {
            lcs[i * width + j] = if before[i] == after[j] {
                1 + lcs[(i + 1) * width + j + 1]
            } else {
                lcs[(i + 1) * width + j].max(lcs[i * width + j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::new();
    while i < before.len() || j < after.len() {
        if i < before.len() && j < after.len() && before[i] == after[j] {
            out.push(Row {
                old: Some(i + 1),
                new: Some(j + 1),
                sign: ' ',
                text: before[i],
            });
            i += 1;
            j += 1;
        } else if i < before.len()
            && (j == after.len() || lcs[(i + 1) * width + j] >= lcs[i * width + j + 1])
        {
            out.push(Row {
                old: Some(i + 1),
                new: None,
                sign: '-',
                text: before[i],
            });
            i += 1;
        } else {
            out.push(Row {
                old: None,
                new: Some(j + 1),
                sign: '+',
                text: after[j],
            });
            j += 1;
        }
    }
    out
}

fn ranges(rows: &[Row<'_>]) -> Vec<(usize, usize)> {
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for (i, row) in rows.iter().enumerate().filter(|(_, r)| r.sign != ' ') {
        let _ = row;
        let start = i.saturating_sub(2);
        let end = (i + 3).min(rows.len());
        if let Some(last) = ranges.last_mut().filter(|r| r.1 >= start) {
            last.1 = end;
        } else {
            ranges.push((start, end));
        }
    }
    ranges
}

fn changed_words(text: &str, other: &str) -> String {
    if text.len() > 4096 || other.len() > 4096 {
        return escape(text);
    }
    let prefix = text
        .chars()
        .zip(other.chars())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum::<usize>();
    let suffix = text[prefix..]
        .chars()
        .rev()
        .zip(other[prefix..].chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum::<usize>();
    let end = text.len() - suffix;
    format!(
        "{}<mark>{}</mark>{}",
        highlight(&text[..prefix]),
        escape(&text[prefix..end]),
        highlight(&text[end..])
    )
}

pub(crate) fn html(before: &str, after: &str, lang: ReportLanguage) -> String {
    let mut out = String::new();
    if before == after {
        return format!(
            "<p class=\"diff-state\">{}</p>",
            label(
                lang,
                "The reference pair is identical; no changed lines.",
                "参考例の変更前後は同一です。変更行はありません。"
            )
        );
    }
    if before.is_empty() || after.is_empty() {
        return format!("<p class=\"diff-state\">{}</p>", label(lang,"One side of the reference pair is unavailable. Inspect the available full reference below.","参考例の片側がありません。下の全文で、提供された側を確認してください。"));
    }
    // Bound allocation, quadratic work, markup count and per-line highlighting.
    if before.len() > 131072
        || after.len() > 131072
        || before.lines().count() > 512
        || after.lines().count() > 512
    {
        return format!("<p class=\"diff-state\">{}</p>",label(lang,"Comparison size limit reached. No partial diff is shown; expand the complete references below.","比較のサイズ上限に達しました。一部だけの差分は表示しません。下の完全な参考例を開いて確認してください。"));
    }
    let a: Vec<_> = before.lines().collect();
    let b: Vec<_> = after.lines().collect();
    let rows = rows(&a, &b);
    if before.contains('\r')
        || after.contains('\r')
        || before.ends_with('\n') != after.ends_with('\n')
    {
        write!(
            out,
            "<p class=\"diff-state\">{}</p>",
            label(
                lang,
                "Line endings are normalized for comparison; inspect the full references for exact line endings and final newline.",
                "差分では改行形式を揃えています。正確な改行形式と末尾の改行は全文で確認してください。"
            )
        )
        .unwrap();
    }
    if rows.iter().all(|r| r.sign == ' ') {
        if out.is_empty() {
            out = format!(
                "<p class=\"diff-state\">{}</p>",
                label(
                    lang,
                    "Line endings differ; inspect the complete references.",
                    "改行形式が異なります。参考例の全文を確認してください。"
                )
            );
        }
        return out;
    }
    write!(out,"<div class=\"reference-diff\" tabindex=\"0\" role=\"region\" aria-label=\"{}\"><div class=\"diff-heading\">{}</div>", label(lang,"Reference changes","参考例の差分"),label(lang,"Old / New · − before / + after","旧 / 新 · − 変更前 / + 変更後")).unwrap();
    let mut previous = 0;
    for (start, end) in ranges(&rows) {
        if start > previous {
            write!(
                out,
                "<div class=\"diff-omission\">… {} ({}) …</div>",
                label(lang, "Unchanged lines omitted", "変更のない行を省略"),
                start - previous
            )
            .unwrap();
        }
        let old_start = rows[..start].iter().filter(|r| r.old.is_some()).count() + 1;
        let new_start = rows[..start].iter().filter(|r| r.new.is_some()).count() + 1;
        let old_count = rows[start..end].iter().filter(|r| r.old.is_some()).count();
        let new_count = rows[start..end].iter().filter(|r| r.new.is_some()).count();
        // Unified diff uses the preceding coordinate for an empty hunk side.
        write!(
            out,
            "<div class=\"diff-hunk\">@@ -{},{} +{},{} @@</div>",
            old_start - usize::from(old_count == 0),
            old_count,
            new_start - usize::from(new_count == 0),
            new_count
        )
        .unwrap();
        for i in start..end {
            let row = &rows[i];
            let paired = if row.sign == '-' {
                rows.get(i + 1).filter(|r| r.sign == '+')
            } else if row.sign == '+' && i > 0 {
                rows.get(i - 1).filter(|r| r.sign == '-')
            } else {
                None
            };
            let text = paired_text(row, paired);
            write!(out,"<div class=\"diff-row {}\"><span class=\"diff-number\">{}</span><span class=\"diff-number\">{}</span><span class=\"diff-sign\">{}</span><code>{text}</code></div>",match row.sign {'-'=>"diff-remove",'+'=>"diff-add",_=>"diff-context"},row.old.map_or(String::new(),|n|n.to_string()),row.new.map_or(String::new(),|n|n.to_string()),row.sign).unwrap();
        }
        previous = end;
    }
    if previous < rows.len() {
        write!(
            out,
            "<div class=\"diff-omission\">… {} ({}) …</div>",
            label(lang, "Unchanged lines omitted", "変更のない行を省略"),
            rows.len() - previous
        )
        .unwrap();
    }
    out.push_str("</div>");
    out
}

fn paired_text(row: &Row<'_>, paired: Option<&Row<'_>>) -> String {
    paired.map_or_else(
        || highlight(row.text),
        |other| changed_words(row.text, other.text),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reconstructs_all_lines_and_coordinates_with_repeats_unicode_and_distant_hunks() {
        let a = [
            "same", "old α", "same", "1", "2", "3", "4", "5", "6", "old ω", "same",
        ];
        let b = [
            "same", "new β", "same", "1", "2", "3", "4", "5", "6", "new λ", "same",
        ];
        let r = rows(&a, &b);
        assert_eq!(
            r.iter()
                .filter(|r| r.old.is_some())
                .map(|r| r.text)
                .collect::<Vec<_>>(),
            a
        );
        assert_eq!(
            r.iter()
                .filter(|r| r.new.is_some())
                .map(|r| r.text)
                .collect::<Vec<_>>(),
            b
        );
        assert_eq!(
            r.iter().filter_map(|r| r.old).collect::<Vec<_>>(),
            (1..=a.len()).collect::<Vec<_>>()
        );
        assert_eq!(
            r.iter().filter_map(|r| r.new).collect::<Vec<_>>(),
            (1..=b.len()).collect::<Vec<_>>()
        );
        let ranges = ranges(&r);
        assert_eq!(ranges.len(), 2);
        for (i, row) in r.iter().enumerate().filter(|(_, r)| r.sign != ' ') {
            assert!(ranges.iter().any(|(s, e)| *s <= i && i < *e), "{row:?}");
        }
        assert_eq!(r, rows(&a, &b));
    }
    #[test]
    fn explicit_states_bounds_and_safe_text() {
        for (a, b, needle) in [
            ("a", "a", "identical"),
            ("", "a", "unavailable"),
            ("a\r\n", "a\n", "Line endings"),
        ] {
            assert!(html(a, b, ReportLanguage::En).contains(needle));
        }
        assert!(html(&"a\n".repeat(513), "b", ReportLanguage::En).contains("size limit"));
        let h = html(
            "<script>α</script>\n",
            "<img onerror='β'>\n",
            ReportLanguage::En,
        );
        assert!(!h.contains("<script>"));
        assert!(!h.contains("<img "));
        assert!(h.contains("diff-remove"));
        assert!(h.contains("diff-add"));
        assert!(changed_words("αXω", "αYω").contains("<mark>X</mark>"));
        assert_eq!(highlight(&"<".repeat(4097)), "&lt;".repeat(4097));
    }
    #[test]
    fn rendered_hunks_have_real_coordinates_and_no_silent_newline_loss() {
        for (a, b) in [("a\r\nb\n", "a\nb\r\n"), ("a", "a\n"), ("a\r\n", "a\n")] {
            assert!(html(a, b, ReportLanguage::En).contains("Line endings"));
        }
        assert!(html("a\nb\n", "x\na\nb\n", ReportLanguage::En).contains("@@ -1,2 +1,3 @@"));
        assert!(html("a\nb\n", "b\n", ReportLanguage::En).contains("@@ -1,2 +1,1 @@"));
        let before = (0..20).map(|i| format!("line {i}\n")).collect::<String>();
        let after = before
            .replace("line 2\n", "changed first\n")
            .replace("line 17\n", "changed last\n");
        let rendered = html(&before, &after, ReportLanguage::En);
        assert_eq!(rendered.matches("class=\"diff-hunk\"").count(), 2);
        assert!(rendered.contains("@@ -1,5 +1,5 @@"));
        assert!(rendered.contains("@@ -16,5 +16,5 @@"));
        assert!(rendered.contains("Unchanged lines omitted (10)"));
        assert!(rendered.contains("changed first"));
        assert!(rendered.contains("changed last"));
        assert_eq!(rendered.matches("diff-row diff-remove").count(), 2);
        assert_eq!(rendered.matches("diff-row diff-add").count(), 2);
    }
}
