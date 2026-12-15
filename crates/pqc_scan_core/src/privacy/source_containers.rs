//! Export-only source ranges for configuration containers and encoded locators.
//! No decoded offsets become source offsets; ambiguous decoded literals are
//! withheld as their original bounded region. Detection/identity never uses this.
use super::{private_material_name, SourceTokenKind, SourceTokens};
use regex::Regex;
use std::{ops::Range, sync::OnceLock};

fn credential(name: &str) -> bool {
    let local = name.rsplit(':').next().unwrap_or(name);
    let normalized: String = local
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();
    private_material_name(local)
        || matches!(
            normalized.as_str(),
            "username"
                | "credentials"
                | "credential"
                | "authtoken"
                | "auth"
                | "accesstoken"
                | "accesskey"
                | "authorization"
                | "clientsecret"
                | "passphrase"
                | "pwd"
                | "bearer"
                | "githuboauth"
                | "gitlaboauth"
                | "gitlabtoken"
                | "bitbucketoauth"
                | "httpbasic"
                | "npmauthident"
        )
        || normalized.ends_with("password")
        || normalized.ends_with("authtoken")
}
fn urls() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)[a-z][a-z0-9+.-]*://(?P<auth>[^/\s"'<>?#]+)@"#).unwrap())
}
fn attributes() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"(?s)(?P<key>[a-zA-Z_][a-zA-Z0-9_.:-]*)\s*=\s*(?P<value>"[^"]*"|'[^']*'|[^\s<>]+)"#,
        )
        .unwrap()
    })
}
fn tags() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?s)<(?P<close>/?)(?P<name>[a-zA-Z_][a-zA-Z0-9_.:-]*)(?P<attrs>(?:"[^"]*"|'[^']*'|[^<>"']|"[^"]*$|'[^']*$)*)(?:>|$)"#)
            .unwrap()
    })
}
fn decode_entities(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let end = rest.as_bytes().iter().take(17).position(|&b| b == b';');
        let decoded = end.and_then(|n| match &rest[1..n] {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            s if s.starts_with("#x") || s.starts_with("#X") => u32::from_str_radix(&s[2..], 16)
                .ok()
                .and_then(char::from_u32),
            s if s.starts_with('#') => s[1..].parse::<u32>().ok().and_then(char::from_u32),
            _ => None,
        });
        if let (Some(end), Some(c)) = (end, decoded) {
            out.push(c);
            rest = &rest[end + 1..];
        } else {
            out.push('&');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}
fn decode_percent(text: &str) -> String {
    let mut bytes = Vec::with_capacity(text.len());
    let input = text.as_bytes();
    let mut i = 0;
    while i < input.len() {
        if input[i] == b'%' && i + 2 < input.len() {
            if let (Some(a), Some(b)) = (
                (input[i + 1] as char).to_digit(16),
                (input[i + 2] as char).to_digit(16),
            ) {
                bytes.push((a * 16 + b) as u8);
                i += 3;
                continue;
            }
        }
        bytes.push(input[i]);
        i += 1;
    }
    String::from_utf8_lossy(&bytes).into_owned()
}
fn decode_backslashes(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let Some(next) = chars.next() else {
            out.push('\\');
            break;
        };
        let width = escape_width(next);
        if width > 0 {
            let mut digits = String::new();
            if next == 'u' && chars.peek() == Some(&'{') {
                chars.next();
                while chars.peek().is_some_and(|c| c.is_ascii_hexdigit()) && digits.len() < 8 {
                    digits.push(chars.next().unwrap());
                }
                if chars.peek() == Some(&'}') {
                    chars.next();
                }
            } else {
                for _ in 0..width {
                    if chars.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
                        digits.push(chars.next().unwrap());
                    } else {
                        break;
                    }
                }
            }
            if let Some(decoded) = u32::from_str_radix(&digits, 16)
                .ok()
                .and_then(char::from_u32)
            {
                out.push(decoded);
            } else {
                out.push('\\');
                out.push(next);
                out.push_str(&digits);
            }
        } else {
            push_escape(&mut out, next);
        }
    }
    out
}

fn escape_width(next: char) -> i32 {
    match next {
        'x' => 2,
        'u' => 4,
        'U' => 8,
        _ => 0,
    }
}

fn push_escape(out: &mut String, next: char) {
    match next {
        'n' => out.push('\n'),
        'r' => out.push('\r'),
        't' => out.push('\t'),
        '\\' | '/' | '"' | '\'' => out.push(next),
        _ => {
            out.push('\\');
            out.push(next);
        }
    }
}
fn decoded_literal(raw: &str) -> String {
    let body = serde_json::from_str::<String>(raw)
        .unwrap_or_else(|_| decode_backslashes(raw.trim_matches(['\'', '"'])));
    decode_percent(&decode_entities(&body))
}

pub(super) fn sensitive_ranges(text: &str) -> Vec<Range<usize>> {
    let mut fuel = text.len().saturating_mul(4);
    scan(text, 0, &mut fuel)
}
fn scan(text: &str, depth: usize, fuel: &mut usize) -> Vec<Range<usize>> {
    if *fuel < text.len() {
        return std::iter::once(0..text.len()).collect();
    }
    *fuel -= text.len();
    let mut ranges = Vec::new();
    ranges.extend(
        urls()
            .captures_iter(text)
            .filter_map(|c| c.name("auth").map(|m| m.range())),
    );
    xml(text, &mut ranges);
    yaml_blocks(text, &mut ranges);
    let lexed = SourceTokens::new(text, true);
    let tokens = &lexed.tokens;
    for (i, token) in tokens.iter().enumerate() {
        if !matches!(token.kind, SourceTokenKind::Word | SourceTokenKind::Quoted) {
            continue;
        }
        let raw = &text[token.span.clone()];
        let name = match token.kind {
            SourceTokenKind::Word => raw.to_owned(),
            SourceTokenKind::Quoted => decoded_literal(raw),
            _ => continue,
        };
        if credential(&name) {
            let mut value = i + 1;
            if lexed.symbol(value, b':') || lexed.symbol(value, b'=') {
                value += 1;
                if lexed.symbol(value, b'>') {
                    value += 1;
                }
            } else if !tokens
                .get(value)
                .is_some_and(|t| t.kind == SourceTokenKind::Quoted)
            {
                continue;
            }
            if let Some(end) = lexed.value_end(text, value) {
                ranges.push(tokens[value].span.start..end);
            } else if let Some(token) = tokens.get(value) {
                scan_word_token(text, &mut ranges, &lexed, value, token);
            }
        }
        scan_quoted_markup(text, depth, fuel, &mut ranges, token, raw);
        if token.kind == SourceTokenKind::Quoted && raw.contains(['\\', '&', '%']) {
            let decoded = decoded_literal(raw);
            scan_decoded_value(depth, fuel, &mut ranges, token, raw, decoded);
        }
    }
    for comment in &lexed.comments {
        let raw = &text[comment.clone()];
        let prefix = opening_width(raw);
        let end = if raw.ends_with("*/") {
            comment.end - 2
        } else {
            comment.end
        };
        let start = comment.start + prefix;
        scan_nested_value(text, depth, fuel, &mut ranges, end, start);
    }
    // Encoded unquoted locators (requirements/lockfile forms) have no token-to-
    // decoded offset map either. Keep the exact original token as the boundary.
    let mut offset = 0;
    for part in
        text.split_inclusive(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>'))
    {
        scan_encoded_part(&mut ranges, offset, part);
        offset += part.len();
    }
    yaml_aliases(text, &lexed, &mut ranges, fuel);
    ranges.sort_unstable_by_key(|r| (r.start, r.end));
    ranges
}

fn opening_width(raw: &str) -> usize {
    if raw.starts_with("//") || raw.starts_with("/*") {
        2
    } else {
        1
    }
}

fn scan_quoted_markup(
    text: &str,
    depth: usize,
    fuel: &mut usize,
    ranges: &mut Vec<Range<usize>>,
    token: &super::SourceToken,
    raw: &str,
) {
    if token.kind == SourceTokenKind::Quoted && raw.contains('<') && !raw.contains(['\\', '&']) {
        let body = token.quoted_body.as_ref().unwrap();
        if text[body.clone()].trim_start().starts_with('<') {
            if depth >= 2 {
                ranges.push(token.span.clone());
            } else {
                ranges.extend(
                    scan(&text[body.clone()], depth + 1, fuel)
                        .into_iter()
                        .map(|r| body.start + r.start..body.start + r.end),
                );
            }
        }
    }
}

fn scan_decoded_value(
    depth: usize,
    fuel: &mut usize,
    ranges: &mut Vec<Range<usize>>,
    token: &super::SourceToken,
    raw: &str,
    decoded: String,
) {
    if decoded != raw.trim_matches(['\'', '"']) {
        if depth >= 2 || *fuel < decoded.len() {
            // Preserve ordinary escaped literals; withhold only syntax-bearing
            // regions that cannot be inspected within the shared budget.
            if decoded.contains([':', '=', '@', '<']) {
                ranges.push(token.span.clone());
            }
        } else if decoded.contains('\u{fffd}') && decoded.contains("://")
            || !scan(&decoded, depth + 1, fuel).is_empty()
            || super::redact_text(&decoded) != decoded
        {
            ranges.push(token.span.clone());
        }
    }
}

fn scan_encoded_part(ranges: &mut Vec<Range<usize>>, offset: usize, part: &str) {
    if part.contains('%') || part.contains("&#") {
        let decoded = decode_percent(&decode_entities(part));
        if decoded != part
            && (urls().is_match(&decoded)
                || super::redact_text(&decoded) != decoded
                || decoded.contains('\u{fffd}') && decoded.contains("://"))
        {
            ranges.push(offset..offset + part.len());
        }
    }
}

fn scan_nested_value(
    text: &str,
    depth: usize,
    fuel: &mut usize,
    ranges: &mut Vec<Range<usize>>,
    end: usize,
    start: usize,
) {
    if start < end {
        if depth >= 2 {
            let fragment = &text[start..end];
            if fragment
                .split(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '_' | '-'))
                .any(credential)
                || fragment.contains(['\\', '%', '&']) && fragment.contains([':', '=', '@', '<'])
            {
                ranges.push(start..end);
            }
        } else {
            ranges.extend(
                scan(&text[start..end], depth + 1, fuel)
                    .into_iter()
                    .map(|r| start + r.start..start + r.end),
            );
        }
    }
}

fn scan_word_token(
    text: &str,
    ranges: &mut Vec<Range<usize>>,
    lexed: &SourceTokens,
    value: usize,
    token: &super::SourceToken,
) {
    if token.kind == SourceTokenKind::Word
        && super::literal(&text[token.span.clone()])
        && !lexed.symbol(value + 1, b'(')
        && !lexed.symbol(value + 1, b'.')
    {
        let end = text[token.span.start..]
            .find(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '}' | ']' | '<' | '>'))
            .map_or(text.len(), |n| token.span.start + n);
        ranges.push(token.span.start..end);
    }
}
fn yaml_aliases(
    text: &str,
    lexed: &SourceTokens,
    ranges: &mut Vec<Range<usize>>,
    fuel: &mut usize,
) {
    use std::collections::{BTreeMap, BTreeSet};
    static ANCHOR: OnceLock<Regex> = OnceLock::new();
    static ALIAS: OnceLock<Regex> = OnceLock::new();
    let anchor = ANCHOR.get_or_init(|| Regex::new(r"&(?P<name>[^\s\[\]{},:&*]+)").unwrap());
    let alias = ALIAS.get_or_init(|| Regex::new(r"\*(?P<name>[^\s\[\]{},:&*]+)").unwrap());
    if !text.contains('&') || !text.contains('*') {
        return;
    }
    let offsets: Vec<_> = std::iter::once(0)
        .chain(text.match_indices('\n').map(|(i, _)| i + 1))
        .collect();
    let indents: Vec<_> = line_indents(text, &offsets);
    let mut anchors: BTreeMap<String, Vec<Range<usize>>> = BTreeMap::new();
    for c in anchor.captures_iter(text) {
        let marker = c.get(0).unwrap();
        let row = offsets
            .partition_point(|&o| o <= marker.start())
            .saturating_sub(1);
        let line_end = offsets.get(row + 1).copied().unwrap_or(text.len());
        let start = marker.end() + text[marker.end()..line_end].len()
            - text[marker.end()..line_end]
                .trim_start_matches([' ', '\t'])
                .len();
        let mut end = line_end;
        token_at_offset(text, lexed, start, &mut end);
        if end == line_end {
            let base = indents[row];
            for j in row + 1..offsets.len() {
                let next_end = offsets.get(j + 1).copied().unwrap_or(text.len());
                let next = &text[offsets[j]..next_end];
                if *fuel < next.len() {
                    end = text.len();
                    break;
                }
                *fuel -= next.len();
                let trimmed = next.trim_start_matches([' ', '\t']);
                if !trimmed.trim().is_empty() && next.len() - trimmed.len() <= base {
                    break;
                }
                end = next_end;
            }
        }
        if start < end {
            anchors
                .entry(c["name"].into())
                .or_default()
                .push(start..end);
        }
    }
    let mut pending = ranges.clone();
    let mut visited = BTreeSet::new();
    while let Some(region) = pending.pop() {
        if *fuel < region.len() {
            // All anchor definitions are the local fallback boundary when a
            // private alias graph cannot be traversed within the shared budget.
            ranges.extend(anchors.values().flatten().cloned());
            return;
        }
        *fuel -= region.len();
        for c in alias.captures_iter(&text[region]) {
            visit_alias(ranges, &anchors, &mut pending, &mut visited, c);
        }
    }
}

fn line_indents(text: &str, offsets: &[usize]) -> Vec<usize> {
    offsets
        .iter()
        .enumerate()
        .map(|(row, &start)| {
            let end = offsets.get(row + 1).copied().unwrap_or(text.len());
            let line = &text[start..end];
            let trimmed = line.trim_start_matches([' ', '\t']);
            line.len() - trimmed.len() + if trimmed.starts_with("- ") { 2 } else { 0 }
        })
        .collect()
}

fn token_at_offset(text: &str, lexed: &SourceTokens, start: usize, end: &mut usize) {
    if let Ok(i) = lexed.tokens.binary_search_by_key(&start, |t| t.span.start) {
        let token = &lexed.tokens[i];
        if token.kind == SourceTokenKind::Quoted {
            *end = token.span.end;
        } else if matches!(token.kind, SourceTokenKind::Symbol(b'{' | b'[')) {
            *end = token.close.map_or(text.len(), |j| lexed.tokens[j].span.end);
        }
    }
}

fn visit_alias(
    ranges: &mut Vec<Range<usize>>,
    anchors: &std::collections::BTreeMap<String, Vec<Range<usize>>>,
    pending: &mut Vec<Range<usize>>,
    visited: &mut std::collections::BTreeSet<String>,
    c: regex::Captures<'_>,
) {
    if visited.insert(c["name"].to_owned()) {
        if let Some(values) = anchors.get(&c["name"]) {
            ranges.extend(values.iter().cloned());
            pending.extend(values.iter().cloned());
        }
    }
}

fn xml(text: &str, ranges: &mut Vec<Range<usize>>) {
    // Do not interpret generic arguments such as List<PrivateKey> as XML.
    if !text
        .trim_start_matches(['\u{feff}', ' ', '\t', '\r', '\n'])
        .starts_with('<')
    {
        return;
    }
    let html = text
        .trim_start()
        .get(..14)
        .is_some_and(|s| s.eq_ignore_ascii_case("<!doctype html"));
    let mut ignored = Vec::new();
    for (open, close) in [("<![CDATA[", "]]>"), ("<!--", "-->")] {
        let mut cursor = 0;
        while let Some(start) = text[cursor..].find(open).map(|n| cursor + n) {
            let end = text[start + open.len()..]
                .find(close)
                .map_or(text.len(), |n| start + open.len() + n + close.len());
            ignored.push(start..end);
            cursor = end;
            if cursor == text.len() {
                break;
            }
        }
    }
    ignored.sort_unstable_by_key(|r| r.start);
    let mut ignored = ignored.into_iter().peekable();
    let mut active: Option<(String, usize, usize)> = None;
    for tag in tags().captures_iter(text) {
        let whole = tag.get(0).unwrap();
        while ignored.peek().is_some_and(|r| r.end <= whole.start()) {
            ignored.next();
        }
        if ignored
            .peek()
            .is_some_and(|r| r.start <= whole.start() && whole.start() < r.end)
        {
            continue;
        }

        let name = tag["name"].to_ascii_lowercase();
        let close = &tag["close"] == "/";
        let empty = whole.as_str().trim_end().ends_with("/>")
            || html
                && matches!(
                    name.as_str(),
                    "input" | "meta" | "link" | "img" | "br" | "hr"
                );
        if let Some((owned, start, nesting)) = &mut active {
            if name == *owned {
                if close {
                    *nesting -= 1;
                    if *nesting == 0 {
                        ranges.push(*start..whole.start());
                        active = None;
                    }
                } else if !empty {
                    *nesting += 1;
                }
            }
            continue;
        }
        let attrs = tag.name("attrs").unwrap();
        let parsed: Vec<_> = attributes().captures_iter(attrs.as_str()).collect();
        let named_secret = named_secret(&parsed);
        for attr in parsed {
            if credential(&attr["key"])
                || (named_secret && attr["key"].eq_ignore_ascii_case("value"))
            {
                let v = attr.name("value").unwrap();
                let end = attribute_end(whole, attrs, v);
                ranges.push(attrs.start() + v.start()..end);
            }
        }
        if secret_element(&name, close, empty, named_secret) {
            active = Some((name, whole.end(), 1));
        }
    }
    if let Some((_, start, _)) = active {
        ranges.push(start..text.len());
    }
}

fn attribute_end(whole: regex::Match<'_>, attrs: regex::Match<'_>, v: regex::Match<'_>) -> usize {
    if v.as_str().starts_with('"') && !v.as_str().ends_with('"')
        || v.as_str().starts_with('\'') && !v.as_str().ends_with('\'')
    {
        whole.end()
    } else {
        attrs.start() + v.end()
    }
}

fn named_secret(parsed: &Vec<regex::Captures<'_>>) -> bool {
    parsed.iter().any(|a| {
        matches!(a["key"].to_ascii_lowercase().as_str(), "name" | "key")
            && credential(&decoded_literal(&a["value"]))
    })
}

fn secret_element(name: &str, close: bool, empty: bool, named_secret: bool) -> bool {
    !close && !empty && (credential(name) || named_secret)
}
fn yaml_blocks(text: &str, ranges: &mut Vec<Range<usize>>) {
    static KEY: OnceLock<Regex> = OnceLock::new();
    let key=KEY.get_or_init(||Regex::new(r#"^[ \t]*(?:-[ \t]+)?(?P<key>"(?:\\.|[^"\\])*"|'[^']*'|[a-zA-Z_][a-zA-Z0-9_.:-]*)[ \t]*:[ \t]*(?P<value>[^\r\n]*)"#).unwrap());
    let mut offset = 0;
    let mut active: Option<(usize, usize)> = None;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start_matches([' ', '\t']);
        let indent = line.len() - trimmed.len();
        if let Some((base, start)) = active {
            if !trimmed.trim().is_empty() && indent <= base {
                ranges.push(start..offset);
                active = None;
            }
        }
        if active.is_none() {
            if let Some(c) = key.captures(line) {
                let name = decoded_literal(&c["key"]);
                let value = c["value"].trim();
                if credential(&name) {
                    if value.starts_with(['!', '&', '*', '|', '>']) {
                        let value = c.name("value").unwrap();
                        ranges.push(offset + value.start()..offset + value.end());
                    }
                    active = Some((c.name("key").unwrap().start(), offset + line.len()));
                }
            }
        }
        offset += line.len();
    }
    if let Some((_, start)) = active {
        ranges.push(start..text.len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::privacy::redact_source_text;

    #[test]
    fn public_dependency_settings_survive_across_text_families() {
        for source in [
            r#"<dependency><groupId>org.bouncycastle</groupId><artifactId>bcprov-jdk18on</artifactId><version>1.78.1</version></dependency>"#,
            "gem 'openssl', '=4.0.0'\nsource 'https://rubygems.org'\n",
            "cryptography==48.0.0\n--index-url https://packages.example.invalid/simple\n",
            "[dependencies]\nopenssl = { version = '0.10', path = '../local-crypto' }\n",
            r#"{"dependencies":{"openssl":"1.2.3"},"registry":"https:\u002f\u002fpublic.example.invalid/path"}"#,
            "require github.com/example/crypto v1.2.3\n",
            "implementation('org.bouncycastle:bcprov-jdk18on:1.78.1')\n",
            "find_package(OpenSSL 3.5 REQUIRED)\nssl_protocols TLSv1.3;\n",
            "std::vector<PrivateKey> keys;\nPUBLIC_CPP_SETTING\n",
            "List<PrivateKey> keys;\nPUBLIC_JAVA_SETTING\n",
            "<PackageReference Include=\"BouncyCastle.Cryptography\" Version=\"2.6.1\" />",
        ] {
            assert_eq!(redact_source_text(source), source);
        }
    }

    #[test]
    fn secret_values_and_encoded_locators_keep_public_neighbours() {
        for source in [
            "<version>1.78.1</version><password>AUTH_CANARY</password><public>PUBLIC_KEEP</public>",
            "<password><![CDATA[AUTH_CANARY]]></password><public>PUBLIC_KEEP</public>",
            "<settings password=\"AUTH_CANARY\" mode=\"PUBLIC_KEEP\" />",
            "<add key=\"repoPassword\" value=\"AUTH_CANARY\" /><public>PUBLIC_KEEP</public>",
            "<property name=\"pass&#119;ord\" value=\"AUTH_CANARY\" /><public>PUBLIC_KEEP</public>",
            "password 'AUTH_CANARY'\nversion 'PUBLIC_KEEP'\n",
            "_authToken=AUTH_CANARY\nversion=PUBLIC_KEEP\n",
            "<link name=\"password\">AUTH_CANARY</link><public>PUBLIC_KEEP</public>",

            "servers:\n  - password: |\n      AUTH_CANARY\n    mode: PUBLIC_KEEP\n",
            "servers:\n  - credentials: &a\n      opaque: AUTH_CANARY\n    mode: PUBLIC_KEEP\n",
            "defaults: &pw AUTH_CANARY\npassword: *pw\nmode: PUBLIC_KEEP\n",
            "defaults: &pw { arbitrary: AUTH_CANARY }\ncredentials: *pw\nmode: PUBLIC_KEEP\n",
            "defaults: &pw |\n  AUTH_CANARY\npassword: *pw\nmode: PUBLIC_KEEP\n",

            "<entry key=\"password\">AUTH_CANARY</entry><public>PUBLIC_KEEP</public>",
            "password: !!str |\n  AUTH_CANARY\nmode: PUBLIC_KEEP\n",
            "password: &pw |\n  AUTH_CANARY\nmode: PUBLIC_KEEP\n",
            "password: &pw AUTH_CANARY\nmode: PUBLIC_KEEP\n",
            "/* outer /* nested /* authToken 'AUTH_CANARY' */ more */ end */\nPUBLIC_KEEP",
            r#"url='https:\x2f\x2fAUTH_CANARY@host'; version='PUBLIC_KEEP'"#,
            "xml = '<password>AUTH_CANARY</password><public>PUBLIC_KEEP</public>'",

            r#"url="https://host/?tok%65n=AUTH_CANARY&x=%FF"; version="PUBLIC_KEEP""#,
            r#"password='https:\x2f\x2fAUTH_CANARY@host'; version='PUBLIC_KEEP'"#,
            "<password><![CDATA[AUTH_CANARY </password> SECOND_CANARY]]></password><public>PUBLIC_KEEP</public>",
            "<setting password=\"AUTH_CANARY>SECOND_CANARY\" mode=\"PUBLIC_KEEP\" />",
            "\"\\u0070assword\": |\n  AUTH_CANARY\nmode: PUBLIC_KEEP\n",
            "\"service:password\": >-\n  AUTH_CANARY\nmode: PUBLIC_KEEP\n",
            "credentials:\n  arbitrary: AUTH_CANARY\nmode: PUBLIC_KEEP\n",

            "password: |\n  AUTH_CANARY\nmode: PUBLIC_KEEP\n",
            "url='git+ssh://user:AUTH_CANARY@repo.example.invalid/lib'\nversion='PUBLIC_KEEP'",
            r#"{"url":"https:\u002f\u002fAUTH_CANARY@repo.example.invalid","version":"PUBLIC_KEEP"}"#,
            r#"{"url":"https://repo.example.invalid/?tok%65n=AUTH_CANARY","version":"PUBLIC_KEEP"}"#,
            "pkg @ https%3A%2F%2FAUTH_CANARY%40repo.example.invalid/lib\nversion=PUBLIC_KEEP\n",
            r#"{"\u0070assword":"AUTH_CANARY","version":"PUBLIC_KEEP"}"#,
        ] {
            let output = redact_source_text(source);
            assert!(!output.contains("AUTH_CANARY"), "{output}");
            assert!(output.contains("PUBLIC_KEEP"), "{output}");
            assert_eq!(redact_source_text(&output), output);
        }
    }

    #[test]
    fn malformed_and_budget_limited_regions_remain_protected() {
        let output = redact_source_text("<public>PUBLIC_KEEP</public><password>AUTH_CANARY");
        assert!(output.contains("PUBLIC_KEEP") && !output.contains("AUTH_CANARY"));
        let mut fuel = 0;
        assert_eq!(scan("https://AUTH_CANARY@host", 0, &mut fuel), vec![0..24]);
        let source = "<password>AUTH_CANARY\r\nSECOND_CANARY</password>\r\nPUBLIC_KEEP\r\n";
        let output = redact_source_text(source);
        assert!(!output.contains("CANARY"));
        assert_eq!(output.matches("\r\n").count(), 3);
        assert!(output.contains("PUBLIC_KEEP"));
    }
}

#[cfg(test)]
mod entity_bounds {
    #[test]
    fn many_unterminated_entities_remain_public_with_bounded_entity_lookahead() {
        for count in [16, 1024, 65536] {
            let source = "&".repeat(count);
            assert_eq!(super::decode_entities(&source), source);
            let quoted =
                format!("url=\"https://public.example.invalid/?a={source}\"; version=\"1.2.3\"");
            assert_eq!(crate::privacy::redact_source_text(&quoted), quoted);
        }
    }
}

#[cfg(test)]
mod anchor_bounds {
    #[test]
    fn many_anchors_share_one_line_indentation_scan_and_leave_public_data_readable() {
        let source = format!(
            "{}normal: {}PUBLIC_KEEP\nmode: *a0\n",
            " ".repeat(32768),
            (0..2048).map(|i| format!("&a{i} ")).collect::<String>()
        );
        assert_eq!(crate::privacy::redact_source_text(&source), source);
    }
}
