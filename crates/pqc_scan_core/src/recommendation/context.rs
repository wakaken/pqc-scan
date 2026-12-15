//! Ephemeral occurrence facts, separate from legacy evidence and assurance.
use crate::{Detection, Finding};
use pqc_scan_knowledge::{Body, Premises};
use pqc_scan_rules::RuleSet;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKind {
    ApiCall,
    Configuration,
    Comment,
    DisplayText,
    NameLiteral,
    Dependency,
    Symbol,
    Unknown,
}
impl SourceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ApiCall => "api_call_reference",
            Self::Configuration => "configuration_directive",
            Self::Comment => "comment",
            Self::DisplayText => "display_text",
            Self::NameLiteral => "name_literal",
            Self::Dependency => "dependency_reference",
            Self::Symbol => "symbol_reference",
            Self::Unknown => "unknown",
        }
    }
}

/// Constructed by a parser, never deserialized from report evidence. A call is
/// still a static reference, not proof of execution or installed capabilities.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceOccurrence {
    rule: String,
    file: String,
    line: usize,
    column: usize,
    matched_hash: [u8; 32],
    span: (usize, usize),
    facts: Premises,
    records: BTreeSet<String>,
}
impl SourceOccurrence {
    /// Only non-operational syntax classifications can enter without a binding.
    pub fn syntax(d: &Detection, span: (usize, usize), language: &str, kind: SourceKind) -> Self {
        let kind = if matches!(kind, SourceKind::ApiCall | SourceKind::Configuration) {
            SourceKind::Unknown
        } else {
            kind
        };
        let mut facts = Premises::from([("occurrence.kind".into(), kind.as_str().into())]);
        if [
            "java",
            "go",
            "javascript",
            "typescript",
            "python",
            "rust",
            "ruby",
            "php",
            "csharp",
            "c",
            "cpp",
        ]
        .contains(&language)
        {
            facts.insert("occurrence.language".into(), language.into());
        }
        Self {
            rule: d.rule_id.clone(),
            file: d.location.file.clone(),
            line: d.location.line,
            column: d.location.column,
            matched_hash: Sha256::digest(d.evidence.r#match.as_bytes()).into(),
            span,
            facts,
            records: BTreeSet::new(),
        }
    }

    /// The caller has already proved the exact syntax and local binding. Only a
    /// current descriptor in this selected snapshot can supply semantic names.
    pub fn from_source_binding(
        d: &Detection,
        span: (usize, usize),
        language: &str,
        kind: SourceKind,
        source_key: &str,
        algorithms: &[String],
        rules: &RuleSet,
    ) -> Option<Self> {
        if span.0 >= span.1 || source_key.len() > 512 || algorithms.len() > 16 {
            return None;
        }
        let kb = rules.shared_knowledge()?;
        let rule = rules.get(&d.rule_id)?;
        let matcher = if source_key.starts_with("rule:") || kind == SourceKind::Configuration {
            rules.detection_binding(rule)?
        } else {
            let (handler, matcher) = rules.source_binding(rule)?;
            use pqc_scan_knowledge::SourceHandler as H;
            let (prefix, languages): (&str, &[&str]) = match handler {
                H::NodePqc | H::NodeRsa | H::NodeRsaSign => {
                    ("source.node.", &["javascript", "typescript"])
                }
                H::NodeJose => ("source.jose.", &["javascript", "typescript"]),
                H::PythonPqc => ("source.python.", &["python"]),
                H::RustPqc | H::RustTls => ("source.rust.", &["rust"]),
                H::RubyCipher | H::RubyPqc => ("source.ruby.", &["ruby"]),
                H::PhpClassical | H::PhpPqc | H::PhpReference => ("source.php.", &["php"]),
                H::CSharpClassical | H::CSharpPqc | H::CSharpReference => {
                    ("source.csharp.", &["csharp"])
                }
                H::CFamilyClassical
                | H::CFamilyPqc
                | H::CFamilyTls
                | H::ImplementationReference
                | H::ConstructionReference => ("source.c.", &["c", "cpp"]),
                H::JavaPqc => ("source.java.", &["java"]),
            };
            if !source_key.starts_with(prefix) || !languages.contains(&language) {
                return None;
            }
            matcher
        };
        let descriptor = kb.detection("lookup.v1", &format!("source.remediation.{source_key}"))?;
        let Body::Detection {
            values,
            language: expected,
            ..
        } = &descriptor.body
        else {
            return None;
        };
        if expected.as_deref().is_some_and(|s| s != language)
            || values.get("kind")?.as_str() != kind.as_str()
        {
            return None;
        }
        let binding = kb.verified_at(values.get("binding_ref")?, &kb.manifest().reference_date)?;
        let Body::Detection {
            key: binding_key, ..
        } = &binding.body
        else {
            return None;
        };
        if source_key != binding_key
            && source_key != format!("{binding_key}:{}", kind.as_str())
            && values.get("api").is_none_or(|api| {
                source_key != format!("rule:{binding_key}:{api}")
                    && !(language == "csharp"
                        && binding_key == "source.csharp.class:System.Security.Cryptography.RSA"
                        && api == "System.Security.Cryptography.RSA.SignData"
                        && source_key == format!("{binding_key}:{}:{api}", kind.as_str()))
            })
            && !(kind == SourceKind::Configuration
                && values
                    .get("role")
                    .is_some_and(|role| source_key == format!("{binding_key}:{role}")))
        {
            return None;
        }
        if (kind == SourceKind::Configuration || source_key.starts_with("rule:"))
            && binding.id != matcher.id
        {
            return None;
        }
        if values.get("binding_ref")? != &binding.id {
            return None;
        }
        let mut result = Self::syntax(d, span, language, SourceKind::Unknown);
        result
            .facts
            .insert("occurrence.kind".into(), kind.as_str().into());
        result
            .facts
            .insert("occurrence.binding".into(), "known".into());
        collect_values(values, &mut result);
        result.records.extend([
            matcher.id.clone(),
            descriptor.id.clone(),
            binding.id.clone(),
        ]);
        trace_source_records(matcher, descriptor, binding, &mut result);
        result.algorithms(algorithms, kb, language)?;
        configuration_reference(kind, kb, binding, &mut result);
        Some(result)
    }
    pub fn from_parser_algorithms(
        d: &Detection,
        span: (usize, usize),
        language: &str,
        kind: SourceKind,
        algorithms: &[String],
        rules: &RuleSet,
    ) -> Option<Self> {
        if algorithms.len() > 16 {
            return None;
        }
        let kb = rules.shared_knowledge()?;
        let (_, matcher) = rules
            .get(&d.rule_id)
            .and_then(|r| rules.source_binding(r))?;
        let mut result = Self::syntax(d, span, language, kind);
        result.records.insert(matcher.id.clone());
        result.algorithms(algorithms, kb, language)?;
        Some(result)
    }
    fn algorithms(
        &mut self,
        algorithms: &[String],
        kb: &pqc_scan_knowledge::KnowledgeSnapshot,
        language: &str,
    ) -> Option<()> {
        let mut targets = BTreeSet::new();
        let mut unresolved = false;
        for name in algorithms {
            let Some(algorithm) =
                crate::observation::AlgorithmSpec::source_api_with_knowledge_for_language(
                    name,
                    &BTreeMap::new(),
                    kb,
                    Some(language),
                )
            else {
                unresolved = true;
                continue;
            };
            let pqc_scan_knowledge::Resolution::Known(record) = kb.identify_at(
                &algorithm.namespace,
                &algorithm.identifier,
                &kb.manifest().reference_date,
            ) else {
                unresolved = true;
                continue;
            };
            let Body::Algorithm { family_ref, .. } = &record.body else {
                unresolved = true;
                continue;
            };
            targets.insert((record.id.clone(), family_ref.clone()));
            self.records.insert(record.id.clone());
            self.records
                .extend(record.evidence.iter().map(|e| e.source_ref.clone()));
            if let Some(alias) = kb.detection("lookup.v1", &format!("source.source_api:{name}")) {
                self.records.insert(alias.id.clone());
            }
            if let Some(family) = family_ref {
                self.records.insert(family.clone());
            }
        }
        self.collect_algorithms(targets, unresolved);
        Some(())
    }

    fn collect_algorithms(
        &mut self,
        targets: BTreeSet<(String, Option<String>)>,
        unresolved: bool,
    ) {
        if let Some((algorithm, family)) = targets
            .first()
            .filter(|_| targets.len() == 1 && !unresolved)
        {
            self.facts
                .insert("occurrence.algorithm_ref".into(), algorithm.clone());
            if let Some(family) = family {
                self.facts
                    .insert("occurrence.algorithm_family_ref".into(), family.clone());
            }
        } else if unresolved {
            self.facts
                .insert("occurrence.algorithm_state".into(), "unknown".into());
        } else if targets.len() > 1 {
            self.facts
                .insert("occurrence.algorithm_state".into(), "conflict".into());
        }
    }
    pub fn premises(&self) -> &Premises {
        &self.facts
    }
    /// The parser proved a finite implementation selector. Semantics still
    /// come from the selected KB and must match this exact API/language.
    pub fn with_implementation_binding(mut self, key: &str, rules: &RuleSet) -> Option<Self> {
        if !key.starts_with("source.implementation.")
            || key.len() > 256
            || self.facts.get("occurrence.binding").map(String::as_str) != Some("known")
        {
            return None;
        }
        let record = rules.knowledge().detection("lookup.v1", key)?;
        let Body::Detection {
            language: Some(language),
            values,
            ..
        } = &record.body
        else {
            return None;
        };
        if self.facts.get("occurrence.language") != Some(language)
            || self.facts.get("occurrence.api") != values.get("api")
            || values.keys().any(|k| {
                ![
                    "api",
                    "implementation",
                    "provider",
                    "provider_mode",
                    "package",
                ]
                .contains(&k.as_str())
            })
            || values.values().any(|v| {
                v.is_empty()
                    || v.len() > 256
                    || !v
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"._:+-/".contains(&b))
            })
        {
            return None;
        }
        for (key, value) in values {
            self.facts
                .insert(format!("occurrence.{key}"), value.clone());
        }
        self.records.insert(record.id.clone());
        self.records
            .extend(record.evidence.iter().map(|e| e.source_ref.clone()));
        Some(self)
    }
    pub(crate) fn mark_display(&mut self, ranges: &[std::ops::Range<usize>]) {
        if ranges
            .iter()
            .any(|r| r.start <= self.span.0 && self.span.1 <= r.end)
        {
            self.facts.retain(|key, _| key == "occurrence.language");
            self.facts.insert(
                "occurrence.kind".into(),
                SourceKind::DisplayText.as_str().into(),
            );
            self.records.clear();
        }
    }
    fn valid_for_file(
        &self,
        file: &crate::ScannableFile,
        position: Option<(usize, usize)>,
    ) -> bool {
        if self.file != file.path.to_string_lossy() {
            return false;
        }
        if self.facts.get("occurrence.kind").map(String::as_str) == Some("dependency_reference") {
            return crate::classifier::is_dependency_manifest(&file.path)
                || crate::classifier::is_sbom_file(&file.path);
        }
        self.span.0 < self.span.1
            && file.text.as_ref().is_some_and(|text| {
                self.span.1 <= text.len()
                    && text.is_char_boundary(self.span.0)
                    && text.is_char_boundary(self.span.1)
                    && position == Some((self.line, self.column))
            })
    }
    fn key(&self, root: &Path) -> Key {
        (
            self.rule.clone(),
            crate::walker::relative_path(root, Path::new(&self.file)),
            self.line,
            self.column,
            self.matched_hash,
        )
    }
}

fn collect_values(values: &BTreeMap<String, String>, result: &mut SourceOccurrence) {
    for (key, value) in values {
        if !["binding_ref", "kind"].contains(&key.as_str()) {
            result
                .facts
                .insert(format!("occurrence.{key}"), value.clone());
        }
    }
}

fn configuration_reference(
    kind: SourceKind,
    kb: &std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>,
    binding: &pqc_scan_knowledge::Record,
    result: &mut SourceOccurrence,
) {
    if kind == SourceKind::Configuration {
        if let Body::Detection {
            target_ref: Some(target),
            ..
        } = &binding.body
        {
            if let Some(record) = kb.verified_at(target, &kb.manifest().reference_date) {
                if let Body::Algorithm { family_ref, .. } = &record.body {
                    result
                        .facts
                        .insert("occurrence.algorithm_ref".into(), record.id.clone());
                    result.records.insert(record.id.clone());
                    if let Some(family) = family_ref {
                        result
                            .facts
                            .insert("occurrence.algorithm_family_ref".into(), family.clone());
                        result.records.insert(family.clone());
                    }
                }
            }
        }
    }
}

fn trace_source_records(
    matcher: &pqc_scan_knowledge::Record,
    descriptor: &pqc_scan_knowledge::Record,
    binding: &pqc_scan_knowledge::Record,
    result: &mut SourceOccurrence,
) {
    for record in [matcher, descriptor, binding] {
        result
            .records
            .extend(record.evidence.iter().map(|e| e.source_ref.clone()));
    }
}
type Key = (String, String, usize, usize, [u8; 32]);

pub(crate) fn validate_file(file: &crate::ScannableFile, occurrences: &mut Vec<SourceOccurrence>) {
    let starts: BTreeSet<_> = occurrences.iter().map(|o| o.span.0).collect();
    let mut wanted = starts.iter().peekable();
    let mut positions = BTreeMap::new();
    let (mut line, mut column) = (1, 1);
    if let Some(text) = &file.text {
        for (offset, ch) in text.char_indices() {
            while wanted.peek().is_some_and(|&&start| start < offset) {
                wanted.next();
            }
            if wanted.peek().is_some_and(|&&start| start == offset) {
                positions.insert(offset, (line, column));
                wanted.next();
            }
            if wanted.peek().is_none() {
                break;
            }
            advance_position(&mut line, &mut column, ch);
        }
    }
    occurrences.retain(|o| o.valid_for_file(file, positions.get(&o.span.0).copied()));
}

fn advance_position(line: &mut usize, column: &mut usize, ch: char) {
    if ch == '\n' {
        *line += 1;
        *column = 1;
    } else {
        *column += 1;
    }
}

pub(crate) fn bind(
    root: &Path,
    occurrences: Vec<SourceOccurrence>,
    findings: &[Finding],
    trace: &mut BTreeSet<String>,
) -> BTreeMap<String, Premises> {
    let mut index: BTreeMap<Key, Vec<SourceOccurrence>> = BTreeMap::new();
    for occurrence in occurrences {
        index
            .entry(occurrence.key(root))
            .or_default()
            .push(occurrence);
    }
    findings
        .iter()
        .map(|f| {
            let key = (
                f.rule_id.clone(),
                f.location.file.clone(),
                f.location.line,
                f.location.column,
                Sha256::digest(f.evidence.r#match.as_bytes()).into(),
            );
            let facts = match index.get(&key) {
                Some(values)
                    if values
                        .iter()
                        .all(|v| v.span == values[0].span && v.facts == values[0].facts) =>
                {
                    for value in values {
                        trace.extend(value.records.iter().cloned());
                    }
                    values[0].facts.clone()
                }
                Some(_) => Premises::from([
                    ("occurrence.binding".into(), "conflict".into()),
                    ("occurrence.kind".into(), "unknown".into()),
                ]),
                None => Premises::from([("occurrence.kind".into(), "unknown".into())]),
            };
            (f.finding_id.clone(), facts)
        })
        .collect()
}

#[cfg(test)]
#[path = "context_tests.rs"]
mod tests;
