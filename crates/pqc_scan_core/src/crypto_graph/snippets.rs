//! Optional display data, indexed by actual source locations, never part of a graph decision.
use super::{Site, MAX_ITEMS};
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub(super) const MAX_BYTES: usize = 2 * 1024 * 1024;
const RADIUS: usize = 2;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Snippet {
    path: String,
    line: usize,
    first: usize,
    lines: Vec<String>,
}

/// Public names allowed independently of module syntax.
pub fn public_literal(value: &str) -> bool {
    let Some(value) = value
        .strip_prefix('\'')
        .and_then(|s| s.strip_suffix('\''))
        .or_else(|| value.strip_prefix('"').and_then(|s| s.strip_suffix('"')))
    else {
        return false;
    };
    matches!(
        value,
        "jsonwebtoken"
            | "RS256"
            | "RS384"
            | "RS512"
            | "PS256"
            | "PS384"
            | "PS512"
            | "ES256"
            | "ES384"
            | "ES512"
            | "HS256"
            | "HS384"
            | "HS512"
            | "EdDSA"
    )
}

/// Only for a parser-confirmed module source. Reject URLs, credentials, query
/// parameters, absolute paths, escaped text and concatenated expressions.
pub fn public_module_literal(raw: &str) -> bool {
    let Some(path) = raw
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .or_else(|| raw.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
    else {
        return false;
    };
    if path.len() > 240
        || path.starts_with('/')
        || path.contains("//")
        || crate::file_selection::is_secret_key_path(std::path::Path::new(path))
        || path
            .strip_prefix("node:")
            .is_some_and(|name| name.starts_with(['/', '.']))
    {
        return false;
    }
    let name = path
        .strip_prefix("node:")
        .or_else(|| path.strip_prefix('@').filter(|v| v.contains('/')))
        .unwrap_or(path);
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || "._-/".contains(c))
        && crate::privacy::redact_text(name) == name
}

// Saved windows can start midway through an import list. Only permit path
// characters inside the quoted source, never in ordinary arguments or comments.
fn module_position(prefix: &str, suffix: &str) -> bool {
    let before = prefix.trim_end();
    if let Some(call) = before.strip_suffix('(') {
        let call = call.trim_end();
        return ["require", "import"].iter().any(|word| {
            call.strip_suffix(word).is_some_and(|left| {
                !left.ends_with(|c: char| c.is_alphanumeric() || "_$".contains(c))
                    && !left.trim_end().ends_with('.')
            })
        }) && suffix.trim_start().starts_with(')');
    }
    let statement = before.rsplit(';').next().unwrap_or_default().trim();
    matches!(statement, "import" | "from")
        || statement.strip_suffix("from").is_some_and(|head| {
            head.trim_end().ends_with(['}', '*'])
                || (head.ends_with(char::is_whitespace)
                    && head
                        .split_whitespace()
                        .next()
                        .is_some_and(|word| matches!(word, "import" | "export")))
        })
}

fn protected_code(code: &str) -> bool {
    !code.contains('/')
        && !code
            .split(|c: char| !c.is_alphanumeric() && c != '_' && c != '$')
            .any(|token| token.starts_with(|c: char| c.is_ascii_digit()))
}

// Do not trust pre-rendered markup, caller-supplied highlighting, or a
// claim that a line was already protected.
#[cfg(test)]
fn protected(line: &str) -> bool {
    protected_for("example.ts", line)
}

fn source_literal(ext: &str, prefix: &str, raw: &str, suffix: &str) -> bool {
    let before = prefix.trim();
    let after = suffix.trim();
    let value = &raw[1..raw.len() - 1];
    match ext {
        "java" => super::java_selector(value),
        "go" => before == "import" && after.is_empty() && public_module_literal(raw),
        "rb" => {
            matches!(before, "require" | "require_relative")
                && after.is_empty()
                && public_module_literal(raw)
        }
        "php" | "phtml" if matches!(before, "require" | "require_once") => {
            after == ";" && public_module_literal(raw)
        }
        "c" | "h" | "C" | "cpp" | "hpp" | "cc" | "cxx" | "hh" | "hxx" if before == "#include" => {
            after.is_empty() && public_module_literal(raw)
        }
        "php" | "phtml" | "c" | "h" | "C" | "cpp" | "hpp" | "cc" | "cxx" | "hh" | "hxx" => {
            matches!(
                value,
                "SHA256" | "SHA384" | "SHA512" | "sha256" | "sha384" | "sha512"
            )
        }
        _ => false,
    }
}
fn protected_for(path: &str, line: &str) -> bool {
    let ext = path.rsplit('.').next().unwrap_or("");
    if line.chars().count() > 243
        || line.chars().any(|c| c.is_control() && c != '\t')
        || line.contains(['`', '\\', '\u{2028}', '\u{2029}'])
    {
        return false;
    }
    if matches!(
        ext,
        "c" | "h" | "C" | "cpp" | "hpp" | "cc" | "cxx" | "hh" | "hxx"
    ) && line.trim() == "#include <openssl/evp.h>"
    {
        return true;
    }
    let mut rest = line;
    while let Some(i) = rest.find(['\'', '"']) {
        let s = &rest[i..];
        let Some(end) = s[1..].find(char::from(s.as_bytes()[0])) else {
            return false;
        };
        let (literal, suffix) = s.split_at(end + 2);
        if !protected_code(&rest[..i])
            || !(public_literal(literal)
                || source_literal(ext, &line[..line.len() - s.len()], literal, suffix)
                || (matches!(
                    ext,
                    "ts" | "js" | "mts" | "mjs" | "tsx" | "jsx" | "cjs" | "cts"
                ) && module_position(&line[..line.len() - s.len()], suffix)
                    && public_module_literal(literal)))
        {
            return false;
        }
        rest = suffix;
    }
    protected_code(rest) && crate::privacy::redact_text(line) == line
}

fn anchors<'a>(locations: impl Iterator<Item = &'a Site>) -> BTreeMap<&'a str, BTreeSet<usize>> {
    let mut sites = BTreeMap::<&str, BTreeSet<usize>>::new();
    for site in locations {
        sites.entry(&site.path).or_default().insert(site.line);
    }
    sites
}

pub(super) fn collect<'a, 'b>(
    locations: impl Iterator<Item = &'a Site>,
    sources: impl Iterator<Item = (&'b str, &'b str)>,
    remaining: usize,
) -> Result<Vec<Snippet>> {
    let mut sites = anchors(locations);
    let mut budget = remaining.min(MAX_BYTES);
    let mut snippets = Vec::new();
    for (path, source) in sources {
        let Some(lines) = sites.remove(path) else {
            continue;
        };
        let text: Vec<_> = source.lines().collect();
        for line in lines {
            if line > text.len() {
                continue;
            }
            let first = line.saturating_sub(RADIUS).max(1);
            let lines = text[first - 1..(line + RADIUS).min(text.len())]
                .iter()
                .map(|s| {
                    if protected_for(path, s) {
                        s.to_string()
                    } else {
                        "[masked-sensitive-content]".to_owned()
                    }
                })
                .collect::<Vec<_>>();
            let joined = lines.join("\n");
            if crate::privacy::redact_source_text(&joined) != joined {
                continue;
            }
            let snippet = Snippet {
                path: path.to_owned(),
                line,
                first,
                lines,
            };
            let size = serde_json::to_vec(&snippet)?.len() + 1;
            if snippets.len() >= MAX_ITEMS || size > budget {
                return Ok(snippets);
            }
            budget -= size;
            snippets.push(snippet);
        }
    }
    Ok(snippets)
}

pub(super) fn validate<'a>(
    locations: impl Iterator<Item = &'a Site>,
    snippets: &[Snippet],
) -> Result<()> {
    if snippets.is_empty() {
        return Ok(());
    }
    ensure!(
        snippets.len() <= MAX_ITEMS && serde_json::to_vec(snippets)?.len() <= MAX_BYTES + 1,
        "graph_resource_limit"
    );
    let mut sites = anchors(locations);
    let mut seen = BTreeMap::new();
    for s in snippets {
        ensure!(
            sites
                .get_mut(s.path.as_str())
                .is_some_and(|lines| lines.remove(&s.line))
                && s.first == s.line.saturating_sub(RADIUS).max(1)
                && s.lines.len() > s.line - s.first
                && s.lines.len() <= s.line - s.first + RADIUS + 1
                && s.lines.iter().all(|line| protected_for(&s.path, line)),
            "invalid_graph_snippet"
        );
        for (offset, text) in s.lines.iter().enumerate() {
            let key = (s.path.as_str(), s.first + offset);
            ensure!(
                seen.insert(key, text)
                    .is_none_or(|previous| previous == text),
                "invalid_graph_snippet"
            );
        }
        let joined = s.lines.join("\n");
        ensure!(
            crate::privacy::redact_source_text(&joined) == joined,
            "invalid_graph_snippet"
        );
    }
    Ok(())
}

/// Keep the original graph and assessment in preference to optional display data.
pub(super) fn trim(snippets: &mut Vec<Snippet>, mut budget: usize) -> Result<()> {
    for (i, s) in snippets.iter().enumerate() {
        let size = serde_json::to_vec(s)?.len() + 1;
        if size > budget {
            snippets.truncate(i);
            break;
        }
        budget -= size;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protected_lines_reject_literals_and_private_values() {
        for raw in [
            "return issue([37, 41, 53]);",
            "const re = /hidden/;",
            "const s = `hidden`;",
            "const password = hidden;",
            "call('hidden')",
            "x\nnext",
            "a /*hidden*/",
        ] {
            assert!(!protected(raw));
        }
        assert!(protected("  return signV2(p, k, 'RS256');"));
    }

    #[test]
    fn only_module_sources_can_contain_paths() {
        for line in [
            "import { signToken } from './sign';",
            "import jwt from 'jsonwebtoken';import {ALG} from '../crypto/v2/設定.ts';",
            "export { sign } from \"@org/security/sign\";",
            "import 'node:crypto';",
            "const api = require('@scope/jwt');",
            "const mod = await import('./sign.js');",
            "} from './config';",
            "import {signToken} from [masked-sensitive-value];",
        ] {
            assert!(protected(line), "{line}");
        }
        for line in [
            "import jwt from './sign?token=hidden';",
            "import 'https://user:hidden@example.org/module';",
            "import '/users/hidden';",
            "import 'data:text/javascript,hidden';",
            "import '\\x2e/sign';",
            "import x from './lib'; use('./hidden');",
            "import x from './lib'; // hidden",
            "const password = './hidden';",
            "sign(p, '@scope/hidden');",
            "obj.require('./hidden')",
            "obj. require('./hidden')",
            "export const x = arbitraryfrom './hidden';",
            "import './id_rsa';",
            "import './private.key';",
            "import 'node:/absolute';",
            "require('./sign' + suffix)",
            "require('lib'); let key = [1,2];",
        ] {
            assert!(!protected(line), "{line}");
        }
    }

    #[test]
    fn saved_module_lines_use_the_source_language_and_common_bounds() {
        for (path, line) in [
            ("file.h", "#include <openssl/evp.h>"),
            ("file.hpp", "#include \"config.hpp\""),
            ("file.rb", "require_relative 'sign'"),
            ("file.php", "require_once 'config.php';"),
            ("file.go", "import \"crypto/rsa\""),
        ] {
            assert!(protected_for(path, line));
            assert!(!protected_for(path, &format!("{line}\r")));
            assert!(!protected_for(path, &format!("{}{line}", " ".repeat(244))));
            assert!(!protected_for(path, "use('./hidden')"));
        }
        for (path, line) in [
            ("file.py", "require('./hidden')"),
            ("file.php", "require_once 'id_rsa';"),
            ("file.rb", "require_relative 'sign?token=x'"),
            ("file.c", "#include \"/absolute/path.h\""),
            ("file.go", "import \"https://user@example.invalid/x\""),
        ] {
            assert!(!protected_for(path, line))
        }
    }

    #[test]
    fn overlapping_windows_agree_and_obey_the_combined_budget() {
        let sites = [3, 4].map(|line| Site {
            path: "app.ts".into(),
            line,
            column: 1,
            byte_start: None,
        });
        let source = "a\nb\nc\nd\ne\nf\ng\n";
        let mut snippets =
            collect(sites.iter(), std::iter::once(("app.ts", source)), MAX_BYTES).unwrap();
        assert_eq!(snippets.len(), 2);
        assert_eq!(snippets[0].lines, ["a", "b", "c", "d", "e"]);
        assert_eq!(snippets[1].lines, ["b", "c", "d", "e", "f"]);
        assert!(validate(sites.iter(), &snippets).is_ok());
        snippets[1].lines[1] = "different".into();
        assert!(validate(sites.iter(), &snippets).is_err());
        let first_size = serde_json::to_vec(&snippets[0]).unwrap().len() + 1;
        trim(&mut snippets, first_size).unwrap();
        assert_eq!(snippets.len(), 1);
        trim(&mut snippets, 0).unwrap();
        assert!(snippets.is_empty());
    }
}
