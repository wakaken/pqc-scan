use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use anyhow::{Context, Result};
use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum RuleKind {
    Regex,
    #[serde(rename = "tree_sitter", alias = "treesitter")]
    TreeSitter,
    Dependency,
    Certificate,
    Key,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Risk {
    QuantumVulnerable,
    QuantumUncertain,
    QuantumSafe,
    NonQuantumRisk,
}

impl Risk {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::QuantumVulnerable => "quantum-vulnerable",
            Self::QuantumUncertain => "quantum-uncertain",
            Self::QuantumSafe => "quantum-safe",
            Self::NonQuantumRisk => "non-quantum-risk",
        }
    }
}

impl fmt::Display for Risk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    #[serde(deserialize_with = "deserialize_rule_id")]
    pub id: String,
    pub kind: RuleKind,
    pub category: String,
    pub severity: Severity,
    pub risk: Risk,
    #[serde(deserialize_with = "deserialize_confidence")]
    pub confidence: f32,
    pub migration_hint: String,
    pub pattern: String,
    pub scope: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(skip)]
    compiled_pattern: Option<Regex>,
}

fn deserialize_rule_id<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<String, D::Error> {
    let id = String::deserialize(deserializer)?;
    if id.trim().is_empty() {
        return Err(serde::de::Error::custom(
            "rule id must not be empty or whitespace",
        ));
    }
    Ok(id)
}

fn deserialize_confidence<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<f32, D::Error> {
    // Validate the source number before narrowing to the public f32 field.
    let confidence = f64::deserialize(deserializer)?;
    if !confidence.is_finite() || !(0.0..=1.0).contains(&confidence) {
        return Err(serde::de::Error::custom(
            "confidence must be finite and within [0, 1]",
        ));
    }
    Ok(confidence as f32)
}

impl Rule {
    /// Convert an admitted detection and its shared presentation metadata into
    /// the existing public matcher contract. This does not assess an algorithm.
    pub fn from_knowledge_record(
        kb: &pqc_scan_knowledge::KnowledgeSnapshot,
        record: &pqc_scan_knowledge::Record,
    ) -> Result<Self> {
        anyhow::ensure!(
            kb.verified_at(&record.id, &kb.manifest().reference_date) == Some(record),
            "knowledge_unverified_or_inapplicable_rule"
        );
        let pqc_scan_knowledge::Body::Detection {
            rule: Some(binding),
            values,
            message_ref,
            ..
        } = &record.body
        else {
            anyhow::bail!("knowledge_invalid_rule_record");
        };
        let rendered_message;
        let metadata = match message_ref {
            Some(id) => {
                let message = kb
                    .verified_at(id, &kb.manifest().reference_date)
                    .ok_or_else(|| anyhow::anyhow!("knowledge_rule_message_unavailable"))?;
                rendered_message = kb
                    .render_message(message, &kb.manifest().reference_date)
                    .ok_or_else(|| anyhow::anyhow!("knowledge_rule_message_unavailable"))?
                    .0;
                let pqc_scan_knowledge::Body::Message { fields, .. } = &rendered_message.body
                else {
                    anyhow::bail!("knowledge_invalid_rule_message");
                };
                fields
            }
            None => values,
        };
        let confidence = metadata
            .get("confidence")
            .and_then(|v| v.parse::<f64>().ok())
            .ok_or_else(|| anyhow::anyhow!("knowledge_invalid_rule_metadata"))?;
        let mut rule:Self=serde_json::from_value(serde_json::json!({
            "id":binding.id,"kind":binding.kind,"scope":binding.scope,"pattern":binding.pattern,
            "category":metadata.get("category"),"severity":metadata.get("severity"),"risk":metadata.get("risk"),"confidence":confidence,
            "migration_hint":metadata.get("migration_hint"),"description":metadata.get("description"),
        })).map_err(|_|anyhow::anyhow!("knowledge_invalid_rule_metadata"))?;
        rule.compile()?;
        Ok(rule)
    }

    pub fn compiled_pattern(&self) -> Option<&Regex> {
        self.compiled_pattern.as_ref()
    }

    fn compile(&mut self) -> Result<()> {
        match self.kind {
            RuleKind::Regex
            | RuleKind::TreeSitter
            | RuleKind::Dependency
            | RuleKind::Key
            | RuleKind::Certificate => {
                let regex = RegexBuilder::new(&self.pattern)
                    .size_limit(1 << 20)
                    .build()
                    .with_context(|| format!("failed to compile regex for rule {}", self.id))?;
                self.compiled_pattern = Some(regex);
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct RuleSet {
    rules: Vec<Rule>,
    index_by_id: BTreeMap<String, usize>,
    knowledge: Option<std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>>,
}

/// Validated matchers awaiting explicit immutable knowledge selection.
/// This type cannot be passed to a detector or pipeline as a ready RuleSet.
#[derive(Debug, Clone)]
pub struct UnboundRules {
    inner: RuleSet,
}

impl UnboundRules {
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn with_knowledge(
        self,
        knowledge: std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>,
    ) -> RuleSet {
        self.inner.with_knowledge(knowledge)
    }
}

impl Default for RuleSet {
    fn default() -> Self {
        Self {
            rules: vec![],
            index_by_id: BTreeMap::new(),
            knowledge: Some(pqc_scan_knowledge::bundled_shared()),
        }
    }
}

fn binding_matches(
    rule: &Rule,
    binding: &pqc_scan_knowledge::RuleBinding,
    kind: &serde_json::Value,
) -> bool {
    binding.id == rule.id
        && binding.pattern == rule.pattern
        && binding.scope == rule.scope
        && kind.as_str() == Some(binding.kind.as_str())
}

impl RuleSet {
    /// Materialize matcher definitions from independently admitted KB records.
    pub fn from_knowledge(
        knowledge: std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>,
    ) -> Result<Self> {
        let mut rules = vec![];
        for record in knowledge.records().filter(|r| {
            knowledge
                .verified_at(&r.id, &knowledge.manifest().reference_date)
                .is_some()
        }) {
            if !matches!(
                &record.body,
                pqc_scan_knowledge::Body::Detection { rule: Some(_), .. }
            ) {
                continue;
            }
            let rule = Rule::from_knowledge_record(&knowledge, record)?;
            rules.push(rule);
        }
        anyhow::ensure!(!rules.is_empty(), "knowledge_default_rules_unavailable");
        rules.sort_by(|a, b| a.id.cmp(&b.id));
        let mut index_by_id = BTreeMap::new();
        for (i, rule) in rules.iter().enumerate() {
            anyhow::ensure!(
                index_by_id.insert(rule.id.clone(), i).is_none(),
                "knowledge_duplicate_rule"
            );
        }
        Ok(Self {
            rules,
            index_by_id,
            knowledge: Some(knowledge),
        })
    }

    /// Hash the exact sorted, deserialized matcher definitions used by this set.
    pub fn definitions_sha256(&self) -> String {
        pqc_scan_knowledge::sha256(
            &serde_json::to_vec(self.all()).expect("serializable rule definitions"),
        )
    }

    /// Generate legacy YAML for existing --rules-dir consumers; no separate authoring.
    pub fn export_knowledge_rules(&self) -> Result<BTreeMap<String, String>> {
        anyhow::ensure!(
            self.definitions_sha256() == self.knowledge().manifest().generated_rules,
            "knowledge_generated_rules_digest_mismatch"
        );
        let mut groups: BTreeMap<String, Vec<&Rule>> = BTreeMap::new();
        for record in self.knowledge().records().filter(|r| {
            self.knowledge()
                .verified_at(&r.id, &self.knowledge().manifest().reference_date)
                .is_some()
        }) {
            let pqc_scan_knowledge::Body::Detection {
                rule: Some(binding),
                values,
                ..
            } = &record.body
            else {
                continue;
            };
            let file = values
                .get("file")
                .ok_or_else(|| anyhow::anyhow!("knowledge_missing_rule_filename"))?;
            anyhow::ensure!(
                !file.contains(['/', '\\']) && file.ends_with(".yml") && !file.starts_with('.'),
                "knowledge_invalid_rule_filename"
            );
            groups.entry(file.clone()).or_default().push(
                self.get(&binding.id)
                    .ok_or_else(|| anyhow::anyhow!("knowledge_missing_rule"))?,
            );
        }
        groups
            .into_iter()
            .map(|(path, rules)| Ok((path, serde_yaml::to_string(&rules)?)))
            .collect()
    }

    pub fn load_from_dir(dir: &Path) -> Result<Self> {
        Self::load_entries(WalkDir::new(dir))
    }

    fn load_entries(
        entries: impl IntoIterator<Item = walkdir::Result<walkdir::DirEntry>>,
    ) -> Result<Self> {
        Ok(Self::load_matcher_entries(entries)?
            .with_knowledge(pqc_scan_knowledge::bundled_shared()))
    }

    /// Load and validate matchers without initializing an unselected KB.
    /// Attaching the selected snapshot is required to obtain a ready RuleSet.
    pub fn load_matchers_from_dir(dir: &Path) -> Result<UnboundRules> {
        Self::load_matcher_entries(WalkDir::new(dir))
    }

    fn load_matcher_entries(
        entries: impl IntoIterator<Item = walkdir::Result<walkdir::DirEntry>>,
    ) -> Result<UnboundRules> {
        let mut rules = Vec::new();
        for entry in entries {
            let entry = entry.context("failed to traverse rules")?;
            if !entry.file_type().is_file() {
                continue;
            }
            let ext = entry
                .path()
                .extension()
                .and_then(|x| x.to_str())
                .unwrap_or_default();
            if ext != "yml" && ext != "yaml" {
                continue;
            }

            read_rule_entry(&mut rules, entry)?;
        }

        rules.sort_by(|a, b| a.id.cmp(&b.id));

        let mut index_by_id = BTreeMap::new();
        for (idx, rule) in rules.iter().enumerate() {
            if index_by_id.insert(rule.id.clone(), idx).is_some() {
                anyhow::bail!("duplicate rule id detected: {}", rule.id);
            }
        }

        Ok(UnboundRules {
            inner: Self {
                rules,
                index_by_id,
                knowledge: None,
            },
        })
    }

    /// Pin validated knowledge for every consumer of this matcher set.
    pub fn with_knowledge(
        mut self,
        knowledge: std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>,
    ) -> Self {
        self.knowledge = Some(knowledge);
        self
    }

    /// Resolve a specialized source adapter only against the captured matcher's
    /// pattern, kind and scope. An equal rule ID alone never grants analysis.
    pub fn source_binding(
        &self,
        rule: &Rule,
    ) -> Option<(
        pqc_scan_knowledge::SourceHandler,
        &pqc_scan_knowledge::Record,
    )> {
        let record = self
            .knowledge
            .as_ref()?
            .detection("source-facts.v1", &rule.id)?;
        let pqc_scan_knowledge::Body::Detection {
            rule: Some(binding),
            values,
            ..
        } = &record.body
        else {
            return None;
        };
        let handler =
            serde_json::from_value(serde_json::Value::String(values.get("handler")?.clone()))
                .ok()?;
        let kind = serde_json::to_value(rule.kind).ok()?;
        (binding_matches(rule, binding, &kind)).then_some((handler, record))
    }

    /// Restrict regex matching to literal import paths parsed from Go source.
    /// Only an admitted, exact matcher definition can select this parser.
    pub fn uses_go_import_selector(&self, rule: &Rule) -> bool {
        self.detection_binding(rule).is_some_and(|record| {
            matches!(&record.body, pqc_scan_knowledge::Body::Detection { adapter, values, .. }
                if adapter == "regex.v1" && values.get("selector").is_some_and(|v| v == "go_import"))
        })
    }

    /// A rule-level target is usable only with the captured matcher definition.
    /// Custom metadata may vary, but an equal ID cannot supply a target alone.
    pub fn detection_binding(&self, rule: &Rule) -> Option<&pqc_scan_knowledge::Record> {
        let kb = self.knowledge.as_ref()?;
        let kind = serde_json::to_value(rule.kind).ok()?;
        ["source-facts.v1", "regex.v1"]
            .into_iter()
            .find_map(|adapter| {
                let record = kb.detection(adapter, &rule.id)?;
                let pqc_scan_knowledge::Body::Detection {
                    rule: Some(binding),
                    ..
                } = &record.body
                else {
                    return None;
                };
                (binding_matches(rule, binding, &kind)).then_some(record)
            })
    }

    pub fn knowledge(&self) -> &pqc_scan_knowledge::KnowledgeSnapshot {
        self.knowledge
            .as_deref()
            .unwrap_or_else(|| pqc_scan_knowledge::bundled())
    }

    pub fn shared_knowledge(
        &self,
    ) -> Option<&std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>> {
        self.knowledge.as_ref()
    }

    pub fn len(&self) -> usize {
        self.rules.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    pub fn all(&self) -> &[Rule] {
        &self.rules
    }

    pub fn by_kind(&self, kind: RuleKind) -> impl Iterator<Item = &Rule> {
        self.rules.iter().filter(move |rule| rule.kind == kind)
    }

    pub fn get(&self, id: &str) -> Option<&Rule> {
        self.index_by_id
            .get(id)
            .and_then(|idx| self.rules.get(*idx))
    }

    pub fn counts_by_kind(&self) -> BTreeMap<RuleKind, usize> {
        let mut out = BTreeMap::new();
        for rule in &self.rules {
            *out.entry(rule.kind).or_insert(0) += 1;
        }
        out
    }
}

fn read_rule_entry(
    rules: &mut Vec<Rule>,
    entry: walkdir::DirEntry,
) -> std::result::Result<(), anyhow::Error> {
    let raw = std::fs::read_to_string(entry.path())
        .with_context(|| format!("failed to read {}", entry.path().display()))?;
    let mut loaded = load_rules_from_yaml(&raw)
        .with_context(|| format!("failed to parse {}", entry.path().display()))?;
    for rule in &mut loaded {
        rule.compile()?;
    }
    rules.extend(loaded);
    Ok(())
}

fn load_rules_from_yaml(raw: &str) -> Result<Vec<Rule>> {
    let value: serde_yaml::Value = serde_yaml::from_str(raw)?;
    match value {
        serde_yaml::Value::Sequence(_) => Ok(serde_yaml::from_value(value)?),
        serde_yaml::Value::Mapping(_) => Ok(vec![serde_yaml::from_value(value)?]),
        _ => anyhow::bail!("unsupported YAML structure, expected map or sequence"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn specialized_binding_requires_every_matcher_field() {
        let rules = RuleSet::from_knowledge(pqc_scan_knowledge::bundled_shared()).unwrap();
        let rule = rules
            .all()
            .iter()
            .find(|r| rules.source_binding(r).is_some())
            .unwrap();
        let mut altered = rule.clone();
        altered.pattern.push('x');
        assert!(rules.source_binding(&altered).is_none());
        altered = rule.clone();
        altered.scope.push('x');
        assert!(rules.source_binding(&altered).is_none());
        altered = rule.clone();
        altered.kind = if rule.kind == RuleKind::Regex {
            RuleKind::TreeSitter
        } else {
            RuleKind::Regex
        };
        assert!(rules.source_binding(&altered).is_none());
        altered = rule.clone();
        altered.id.push('x');
        let (_, record) = rules.source_binding(rule).unwrap();
        let pqc_scan_knowledge::Body::Detection {
            rule: Some(binding),
            ..
        } = &record.body
        else {
            panic!("expected a detector binding")
        };
        let kind = serde_json::to_value(rule.kind).unwrap();
        assert!(binding_matches(rule, binding, &kind));
        assert!(!binding_matches(&altered, binding, &kind));
        assert!(rules.source_binding(&altered).is_none());
    }
    fn temp_dir(prefix: &str) -> PathBuf {
        let mut dir = std::env::temp_dir();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock drift")
            .as_nanos();
        dir.push(format!("pqc-scan-{prefix}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn loads_yaml_sequence_and_map() {
        let sequence = r#"
- id: TEST_SEQ
  kind: regex
  category: TLS
  severity: high
  risk: non-quantum-risk
  confidence: 0.7
  migration_hint: Upgrade.
  pattern: "TLSv1\\.0"
  scope: code
"#;
        let map = r#"
id: TEST_MAP
kind: regex
category: TLS
severity: high
risk: non-quantum-risk
confidence: 0.7
migration_hint: Upgrade.
pattern: "TLSv1\\.1"
scope: code
"#;

        let seq_rules = load_rules_from_yaml(sequence).expect("parse sequence");
        let map_rules = load_rules_from_yaml(map).expect("parse map");

        assert_eq!(seq_rules.len(), 1);
        assert_eq!(map_rules.len(), 1);
        assert_eq!(seq_rules[0].id, "TEST_SEQ");
        assert_eq!(map_rules[0].id, "TEST_MAP");
    }

    #[test]
    fn matcher_only_loading_does_not_select_bundled_knowledge() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules");
        let matchers = RuleSet::load_matchers_from_dir(&path).unwrap();
        assert!(!matchers.is_empty());
        let legacy = RuleSet::load_from_dir(&path).unwrap();
        let selected = std::sync::Arc::clone(legacy.shared_knowledge().unwrap());
        let ready = matchers.with_knowledge(std::sync::Arc::clone(&selected));
        assert_eq!(legacy.definitions_sha256(), ready.definitions_sha256());
        assert!(std::sync::Arc::ptr_eq(
            ready.shared_knowledge().unwrap(),
            &selected
        ));
    }

    #[test]
    fn load_from_dir_compiles_regex() {
        let dir = temp_dir("rules-compile");
        fs::write(
            dir.join("a.yml"),
            r#"
- id: TEST_COMPILE
  kind: regex
  category: TLS
  severity: high
  risk: non-quantum-risk
  confidence: 0.7
  migration_hint: Upgrade.
  pattern: "TLSv1(?:\\.0|\\.1)?(?:$|[^0-9.])"
  scope: code
"#,
        )
        .expect("write rules file");

        let rules = RuleSet::load_from_dir(&dir).expect("load rules");
        let rule = rules.get("TEST_COMPILE").expect("compiled rule exists");
        assert!(rule.compiled_pattern().is_some());
    }

    #[test]
    fn rejects_duplicate_rule_ids() {
        let dir = temp_dir("rules-dup");
        let rule = r#"
- id: DUP_ID
  kind: regex
  category: TLS
  severity: low
  risk: non-quantum-risk
  confidence: 0.5
  migration_hint: Hint.
  pattern: "TLS"
  scope: code
"#;
        fs::write(dir.join("one.yml"), rule).expect("write first rule file");
        fs::write(dir.join("two.yml"), rule).expect("write second rule file");

        let err = RuleSet::load_from_dir(&dir).expect_err("duplicate id should fail");
        assert!(err.to_string().contains("duplicate rule id"));
    }

    #[test]
    fn tls_v1_legacy_pattern_does_not_match_tls_1_2() {
        let pattern = r#"(?m)^\s*ssl_protocols\s+[^;]*(TLSv1(?:\.0|\.1)?(?:$|[^0-9.]))"#;
        let regex = Regex::new(pattern).expect("compile test regex");

        assert!(regex.is_match("ssl_protocols TLSv1;"));
        assert!(regex.is_match("ssl_protocols TLSv1.1;"));
        assert!(!regex.is_match("ssl_protocols TLSv1.2;"));
        assert!(!regex.is_match("ssl_protocols TLSv1.3;"));
    }
}

#[cfg(test)]
mod traversal_validation_tests {
    use super::*;
    #[test]
    fn a_late_injected_traversal_error_does_not_return_a_partial_pack() {
        let root = std::env::temp_dir().join(format!("pqc028-late-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("valid.yml"), "id: VALID\nkind: regex\ncategory: custom\nseverity: low\nrisk: quantum-uncertain\nconfidence: 0.5\nmigration_hint: Review\npattern: CONTROL\nscope: code\n").unwrap();
        let good = WalkDir::new(&root).into_iter();
        let injected = WalkDir::new(root.join("missing")).into_iter();
        let error =
            RuleSet::load_entries(good.chain(injected)).expect_err("late failure must be fatal");
        assert!(error.to_string().contains("failed to traverse rules"));
        std::fs::remove_dir_all(root).unwrap();
    }
}
