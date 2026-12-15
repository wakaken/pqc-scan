//! Conservative, bounded middleware context. Never loads includes or dependencies.
use super::ConfigurationFacts;
use pqc_scan_core::ScannableFile;
use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub(super) fn parse(file: &ScannableFile) -> Option<Option<ConfigurationFacts>> {
    let text = file.text.as_deref()?;
    match file.file_name()? {
        "httpd.conf" | "apache2.conf" => Some(apache(text)),
        "haproxy.cfg" => Some(haproxy(text)),
        "envoy.yaml" | "envoy.yml" => Some(envoy(text)),
        _ => None,
    }
}

fn simple_lines(text: &str) -> Option<Vec<(usize, usize, &str)>> {
    let mut result = Vec::new();
    let mut offset = 0;
    for raw in text.split_inclusive('\n').take(50_001) {
        let line = raw.split('#').next()?.trim();
        if line.len() > 4096 || line.contains(['$', '\\', '"', '\'', '\0']) {
            return None;
        }
        if !line.is_empty() {
            result.push((
                offset + raw.len() - raw.trim_start().len(),
                offset + raw.split('#').next()?.trim_end().len(),
                line,
            ));
        }
        offset += raw.len();
    }
    (offset == text.len()).then_some(result)
}

fn apache(text: &str) -> Option<ConfigurationFacts> {
    let mut result = ConfigurationFacts {
        format: "apache",
        directives: Vec::new(),
    };
    let mut block = None;
    let mut enabled = false;
    let mut pending = Vec::new();
    let mut seen = BTreeSet::new();
    for (start, end, line) in simple_lines(text)? {
        let words: Vec<_> = line.split_whitespace().take(65).collect();
        if words.len() > 64 {
            return None;
        }
        let directive = *words.first()?;
        if directive.eq_ignore_ascii_case("Include")
            || directive.eq_ignore_ascii_case("IncludeOptional")
            || directive.eq_ignore_ascii_case("Define")
            || line.contains(['{', '}'])
        {
            return None;
        }
        if line.starts_with('<') {
            if line.starts_with("<VirtualHost ") && line.ends_with('>') && block.is_none() {
                block = Some("VirtualHost");
                enabled = false;
                seen.clear();
                pending.clear();
            } else if line.starts_with("<Directory ") && line.ends_with('>') && block.is_none() {
                block = Some("Directory");
            } else if line == "</VirtualHost>" && block == Some("VirtualHost") {
                if enabled {
                    result.directives.append(&mut pending);
                }
                block = None;
            } else if line == "</Directory>" && block == Some("Directory") {
                block = None;
            } else {
                return None;
            }
            continue;
        }
        // Global TLS settings/inheritance are intentionally unresolved. Only a
        // locally enabled, explicit virtual host is eligible for concrete advice.
        if directive.to_ascii_lowercase().starts_with("ssl") {
            if block != Some("VirtualHost") || !seen.insert(directive.to_ascii_lowercase()) {
                return None;
            }
            if directive.eq_ignore_ascii_case("SSLEngine") {
                enabled = words.as_slice() == ["SSLEngine", "on"];
            }
            ssl_directive(&mut pending, start, end, directive);
        }
        if result.directives.len() + pending.len() > 1024 {
            return None;
        }
    }
    if block.is_some() {
        return None;
    }
    result.directives.sort_by_key(|r| r.0);
    Some(result)
}

fn ssl_directive(
    pending: &mut Vec<(usize, usize, String, &'static str)>,
    start: usize,
    end: usize,
    directive: &str,
) {
    if ["SSLProtocol", "SSLCipherSuite", "SSLHonorCipherOrder"]
        .iter()
        .any(|s| directive.eq_ignore_ascii_case(s))
    {
        pending.push((start, end, directive.to_owned(), "tls_server"));
    }
}

fn haproxy(text: &str) -> Option<ConfigurationFacts> {
    let mut result = ConfigurationFacts {
        format: "haproxy",
        directives: Vec::new(),
    };
    let mut section = "";
    let mut names = BTreeSet::new();
    for (start, end, line) in simple_lines(text)? {
        let words: Vec<_> = line.split_whitespace().take(65).collect();
        if words.len() > 64 {
            return None;
        }
        let directive = *words.first()?;
        if ["global", "defaults", "frontend", "backend", "listen"].contains(&directive) {
            if (directive == "global" && words.len() != 1) || words.len() > 2 {
                return None;
            }
            if ["frontend", "backend", "listen"].contains(&directive) && words.len() != 2 {
                return None;
            }
            if words.len() == 2 && !names.insert((directive, words[1])) {
                return None;
            }
            section = directive;
            continue;
        }
        if section.is_empty()
            || [
                "include",
                ".if",
                ".elif",
                ".else",
                ".endif",
                "crt-list",
                "default-server",
            ]
            .contains(&directive)
        {
            return None;
        }
        let role = match (section, directive) {
            ("frontend", "bind") => "frontend",
            ("backend", "server") => "backend",
            _ => continue,
        };
        if words.len() < 3
            || !tls_options(&words[if role == "frontend" { 2 } else { 3 }..])
            || words.iter().any(|w| w.starts_with(['@', '%']))
        {
            continue;
        }
        result
            .directives
            .push((start, end, directive.to_owned(), role));
        if result.directives.len() > 1024 {
            return None;
        }
    }
    Some(result)
}

fn tls_options(words: &[&str]) -> bool {
    let mut index = 0;
    let mut ssl = false;
    let mut seen = BTreeSet::new();
    while index < words.len() {
        if !seen.insert(words[index]) {
            return false;
        }
        let arity = match words[index] {
            "ssl" => {
                if ssl {
                    return false;
                }
                ssl = true;
                0
            }
            "force-tlsv10" | "force-tlsv11" | "force-tlsv12" | "force-tlsv13" | "check"
            | "no-tls-tickets" => 0,
            "crt" | "ca-file" | "verify" | "verifyhost" | "sni" | "curves" | "ssl-min-ver"
            | "ssl-max-ver" | "ciphers" | "ciphersuites" | "alpn" | "name" | "id" => 1,
            _ => return false,
        };
        index += arity + 1;
        if index > words.len() {
            return false;
        }
    }
    ssl
}

// Reject duplicate mapping keys instead of accepting a last-value interpretation
// which may disagree with the deployed YAML/JSON loader.
struct Unique(Value);
impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Unique;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a static configuration value")
            }
            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Unique, M::Error> {
                let mut values = serde_json::Map::new();
                while let Some((key, value)) = map.next_entry::<String, Unique>()? {
                    if values.insert(key, value.0).is_some() {
                        return Err(de::Error::custom("duplicate configuration key"));
                    }
                }
                Ok(Unique(Value::Object(values)))
            }
            fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> Result<Unique, S::Error> {
                let mut values = Vec::new();
                while let Some(value) = seq.next_element::<Unique>()? {
                    values.push(value.0);
                }
                Ok(Unique(Value::Array(values)))
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Unique, E> {
                Ok(Unique(Value::String(v.into())))
            }
            fn visit_bool<E: de::Error>(self, v: bool) -> Result<Unique, E> {
                Ok(Unique(Value::Bool(v)))
            }
            fn visit_u64<E: de::Error>(self, v: u64) -> Result<Unique, E> {
                Ok(Unique(Value::Number(v.into())))
            }
            fn visit_i64<E: de::Error>(self, v: i64) -> Result<Unique, E> {
                Ok(Unique(Value::Number(v.into())))
            }
            fn visit_unit<E: de::Error>(self) -> Result<Unique, E> {
                Ok(Unique(Value::Null))
            }
        }
        deserializer.deserialize_any(V)
    }
}

fn bounded(value: &Value, depth: usize, remaining: &mut usize) -> bool {
    if depth > 24 || *remaining == 0 {
        return false;
    }
    *remaining -= 1;
    bounded_value(value, depth, remaining)
}

fn bounded_value(value: &Value, depth: usize, remaining: &mut usize) -> bool {
    match value {
        Value::Object(map) => {
            map.len() <= 1024
                && map
                    .iter()
                    .all(|(k, v)| k.len() <= 256 && bounded(v, depth + 1, remaining))
        }
        Value::Array(values) => {
            values.len() <= 1024 && values.iter().all(|v| bounded(v, depth + 1, remaining))
        }
        Value::String(s) => s.len() <= 4096,
        _ => true,
    }
}

fn envoy(text: &str) -> Option<ConfigurationFacts> {
    // Disable YAML aliases, anchors, tags, block scalars and escapes before
    // deserialization. This subset has no expansion or executable interpolation.
    if text.contains(['&', '*', '!', '|', '>', '$', '\\', '\0', '{', '}', '[', ']'])
        || text.lines().count() > 50_000
        || text.lines().any(|line| {
            line.len() - line.trim_start().len() > 64
                || line.bytes().filter(|b| *b == b'\'').count() % 2 != 0
                || line.bytes().filter(|b| *b == b'"').count() % 2 != 0
        })
    {
        return None;
    }
    let Unique(value) = serde_yaml::from_str::<Unique>(text).ok()?;
    if !bounded(&value, 0, &mut 50_000) {
        return None;
    }
    let resources = value.get("static_resources")?;
    let mut candidates = Vec::new();
    if let Some(listeners) = resources.get("listeners").and_then(Value::as_array) {
        for listener in listeners {
            for chain in listener.get("filter_chains").and_then(Value::as_array)? {
                if let Some(socket) = chain.get("transport_socket") {
                    context(
                        socket,
                        "DownstreamTlsContext",
                        "downstream",
                        &mut candidates,
                    )?;
                }
            }
        }
    }
    if let Some(clusters) = resources.get("clusters").and_then(Value::as_array) {
        for cluster in clusters {
            if let Some(socket) = cluster.get("transport_socket") {
                context(socket, "UpstreamTlsContext", "upstream", &mut candidates)?;
            }
        }
    }
    let mut result = ConfigurationFacts {
        format: "envoy",
        directives: Vec::new(),
    };
    let lines = block_lines(text)?;
    // Bind literal leaves to their structural source path, not a global value
    // search. Metadata or an inline/aliased context cannot lend a TLS identity.
    let mut counts = BTreeMap::new();
    for candidate in candidates {
        *counts.entry(candidate).or_insert(0usize) += 1;
    }
    let mut matched = BTreeMap::<_, Vec<_>>::new();
    for line in lines {
        let path: Vec<_> = line.path.iter().map(String::as_str).collect();
        let role = match path.as_slice() {
            ["static_resources", "listeners", "filter_chains", "transport_socket", "typed_config", "common_tls_context", "tls_params"] => {
                "downstream"
            }
            ["static_resources", "clusters", "transport_socket", "typed_config", "common_tls_context", "tls_params"] => {
                "upstream"
            }
            _ => continue,
        };
        let identity = (line.key.as_str(), line.value.clone(), role);
        if counts.get(&identity) != Some(&1) {
            continue;
        }
        matched
            .entry((line.key.clone(), line.value, role))
            .or_default()
            .push((line.start, line.end, line.key, role));
    }
    for mut matches in matched.into_values() {
        if matches.len() == 1 {
            result.directives.append(&mut matches);
        }
    }
    result.directives.sort_by_key(|r| r.0);
    Some(result)
}

struct BlockLine {
    start: usize,
    end: usize,
    path: Vec<String>,
    key: String,
    value: String,
}

fn block_lines(text: &str) -> Option<Vec<BlockLine>> {
    let mut parents: Vec<(usize, String)> = Vec::new();
    let mut result = Vec::new();
    let mut offset = 0;
    for raw in text.split_inclusive('\n') {
        let line = raw.split('#').next()?.trim_end();
        if line.contains('\t') {
            return None;
        }
        let indent = line.len() - line.trim_start().len();
        let body = line.trim_start();
        if body.is_empty() {
            offset += raw.len();
            continue;
        }
        let item = body.strip_prefix("- ");
        let key_indent = indent + if item.is_some() { 2 } else { 0 };
        let cutoff = if item.is_some() { indent + 1 } else { indent };
        while parents.last().is_some_and(|(i, _)| *i >= cutoff) {
            parents.pop();
        }
        if parents.len() > 24 {
            return None;
        }
        if let Some((key, value)) = item.unwrap_or(body).split_once(':') {
            let key = key.trim_matches(['\'', '"']);
            let value = value.trim().trim_matches(['\'', '"']);
            if key.is_empty()
                || !key
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_@".contains(&b))
            {
                return None;
            }
            update_parents(
                &mut parents,
                &mut result,
                offset,
                line,
                key_indent,
                key,
                value,
            );
        } else if item.is_none() {
            return None;
        }
        offset += raw.len();
    }
    Some(result)
}

fn update_parents(
    parents: &mut Vec<(usize, String)>,
    result: &mut Vec<BlockLine>,
    offset: usize,
    line: &str,
    key_indent: usize,
    key: &str,
    value: &str,
) {
    if value.is_empty() {
        parents.push((key_indent, key.into()));
    } else {
        result.push(BlockLine {
            start: offset,
            end: offset + line.len(),
            path: parents.iter().map(|(_, k)| k.clone()).collect(),
            key: key.into(),
            value: value.into(),
        });
    }
}

fn context(
    socket: &Value,
    suffix: &str,
    role: &'static str,
    candidates: &mut Vec<(&'static str, String, &'static str)>,
) -> Option<()> {
    if socket.get("name")?.as_str()? != "envoy.transport_sockets.tls" {
        return None;
    }
    let ctx = socket.get("typed_config")?;
    if ctx.get("@type")?.as_str()?
        != format!("type.googleapis.com/envoy.extensions.transport_sockets.tls.v3.{suffix}")
    {
        return None;
    }
    let tls = ctx.get("common_tls_context")?.get("tls_params")?;
    for key in [
        "tls_minimum_protocol_version",
        "tls_maximum_protocol_version",
    ] {
        if let Some(value) = tls.get(key).and_then(Value::as_str) {
            if !["TLS_AUTO", "TLSv1_0", "TLSv1_1", "TLSv1_2", "TLSv1_3"].contains(&value)
                || candidates.len() >= 1024
            {
                return None;
            }
            candidates.push((key, value.into(), role));
        }
    }
    Some(())
}
