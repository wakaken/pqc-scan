//! A prospective migration is separate from support in the current deployment.
use crate::{conditions, Body, Condition, Error, Manifest, Premises, Record, Result};

pub(crate) const CAPABILITY: &str = "remediation-transition.v1";
pub(crate) const PREFIX: &str = "remediation.migration.";
const KEYS: &[&str] = &[
    "role",
    "stage",
    "version_field",
    "minimum_version",
    "tested_version",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MigrationRole {
    Primary,
    Alternative,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeclaredVersion {
    Below(String),
    AtOrAbove(String),
    Missing,
    Unresolved,
    Conflict,
}

/// Validated version labels only; never contains source text or credentials.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MigrationPlan {
    pub role: MigrationRole,
    pub version_field: String,
    pub minimum_version: String,
    pub tested_version: String,
    pub declared_version: DeclaredVersion,
    pub build_target: Option<String>,
}

pub(crate) fn has_plan(record: &Record) -> bool {
    matches!(&record.body, Body::Message { fields, .. } if fields.keys().any(|key| key.starts_with(PREFIX)))
}

pub(crate) fn validate_gate(record: &Record, manifest: &Manifest) -> Result<()> {
    let new_semantics = match &record.body {
        Body::Detection { key, values, .. } => implementation_key(key, values),
        Body::Recommendation { when, .. } => when.iter().any(requires_migration_field),
        _ => has_plan(record),
    };
    if new_semantics
        && !manifest
            .required_capabilities
            .iter()
            .any(|c| c == CAPABILITY)
    {
        return Err(Error::UnsupportedCapability);
    }
    if let Body::Message { fields, .. } = &record.body {
        if fields
            .get("remediation.migration.minimum_version")
            .is_some_and(|v| portable_openssh(v))
            && !manifest
                .required_capabilities
                .iter()
                .any(|c| c == "middleware-reference-context.v1")
        {
            return Err(Error::UnsupportedCapability);
        }
    }
    if let Body::Detection {
        adapter,
        key,
        values,
        language,
        rule,
        target_ref,
        message_ref,
        ..
    } = &record.body
    {
        let implementation = key.starts_with("source.implementation.");
        let webcrypto = key.starts_with("source.node.webcrypto.");
        if implementation || webcrypto {
            if implementation && !key.starts_with("source.implementation.java.provider:")
                || webcrypto && !key.starts_with("source.node.webcrypto.algorithm:")
            {
                return Err(Error::UnsupportedCapability);
            }
            let required: &[&str] = if implementation {
                &["api", "implementation", "provider", "provider_mode"]
            } else {
                &["api", "source_api"]
            };
            if adapter != "lookup.v1"
                || rule.is_some()
                || target_ref.is_some()
                || message_ref.is_some()
                || required.iter().any(|k| !values.contains_key(*k))
                || implementation && language.as_deref() != Some("java")
                || webcrypto && language.is_some()
                || values
                    .keys()
                    .any(|k| !(required.contains(&k.as_str()) || implementation && k == "package"))
                || values.values().any(|v| {
                    v.is_empty()
                        || v.len() > 256
                        || !v
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"._:+-/".contains(&b))
                })
            {
                return Err(Error::InvalidData);
            }
        }
    }
    Ok(())
}

fn requires_migration_field(c: &Condition) -> bool {
    let field = match c {
        Condition::Equal { field, .. }
        | Condition::NotEqual { field, .. }
        | Condition::IntegerRange { field, .. }
        | Condition::VersionRange { field, .. }
        | Condition::VersionBaseline { field, .. } => field,
    };
    [
        "occurrence.implementation",
        "occurrence.provider",
        "occurrence.provider_mode",
    ]
    .contains(&field.as_str())
        || field.starts_with("target.")
        || field.starts_with("migration.")
        || field.starts_with("project.build.")
}

fn implementation_key(key: &str, values: &std::collections::BTreeMap<String, String>) -> bool {
    key.starts_with("source.implementation.")
        || key.starts_with("source.node.webcrypto.")
        || key.starts_with("source.remediation.")
            && values
                .get("api")
                .is_some_and(|v| v.starts_with("webcrypto."))
}

pub(crate) fn validate(record: &Record) -> Result<()> {
    let Body::Message { fields, .. } = &record.body else {
        return Ok(());
    };
    if !has_plan(record) {
        return Ok(());
    }
    if fields.get("remediation.kind").map(String::as_str) == Some("strategy") {
        return check_plan_fields(fields);
    }
    if fields
        .keys()
        .filter_map(|key| key.strip_prefix(PREFIX))
        .any(|key| !KEYS.contains(&key))
        || KEYS
            .iter()
            .any(|key| !fields.contains_key(&format!("{PREFIX}{key}")))
    {
        return Err(Error::InvalidData);
    }
    let value = |key| &fields[&format!("{PREFIX}{key}")];
    let field = value("version_field");
    if !matches!(value("role").as_str(), "primary" | "alternative")
        || value("stage") != "after_upgrade"
        || !matches!(
            fields.get("remediation.kind").map(String::as_str),
            Some("code" | "configuration")
        )
        || !(field.starts_with("project.runtime.") || field.starts_with("project.library."))
        || field.len() > 192
        || field.ends_with('.')
        || !field
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._:+-/".contains(&b))
        || !(conditions::version(value("minimum_version")).is_some()
            && conditions::version(value("tested_version")).is_some()
            && conditions::version(value("tested_version"))
                >= conditions::version(value("minimum_version"))
            || field == "project.library.openssh"
                && portable_openssh(value("minimum_version"))
                && value("minimum_version") == value("tested_version"))
    {
        return Err(Error::InvalidData);
    }
    Ok(())
}

fn check_plan_fields(
    fields: &std::collections::BTreeMap<String, String>,
) -> std::result::Result<(), Error> {
    if fields.keys().filter(|k| k.starts_with(PREFIX)).count() == 1
        && matches!(
            fields.get(&format!("{PREFIX}role")).map(String::as_str),
            Some("primary" | "alternative")
        )
    {
        Ok(())
    } else {
        Err(Error::InvalidData)
    }
}

fn portable_openssh(value: &str) -> bool {
    let Some((base, patch)) = value.split_once('p') else {
        return false;
    };
    value.len() <= 64
        && base.split('.').count() == 2
        && conditions::version(base).is_some()
        && !patch.is_empty()
        && !patch.starts_with('0')
        && patch.bytes().all(|b| b.is_ascii_digit())
        && patch.parse::<u64>().is_ok()
}

pub fn migration_plan(record: &Record, facts: &Premises) -> Option<MigrationPlan> {
    if !has_plan(record) || validate(record).is_err() {
        return None;
    }
    let Body::Message { fields, .. } = &record.body else {
        return None;
    };
    if fields.get("remediation.kind").map(String::as_str) == Some("strategy") {
        return None;
    }
    let value = |key| fields[&format!("{PREFIX}{key}")].clone();
    let version_field = value("version_field");
    let minimum_version = value("minimum_version");
    let kind = facts
        .get(&format!("{version_field}.kind"))
        .map(String::as_str);
    let declared_version = match kind {
        Some("conflict") => DeclaredVersion::Conflict,
        Some("exact_declaration") if portable_openssh(&minimum_version) => facts
            .get(&format!("{version_field}.declared_version"))
            .filter(|v| *v == &minimum_version)
            .map_or(DeclaredVersion::Unresolved, |v| {
                DeclaredVersion::AtOrAbove(v.clone())
            }),
        Some("exact_declaration") => facts
            .get(&format!("{version_field}.declared_version"))
            .filter(|v| v.len() <= 64 && conditions::version(v).is_some())
            .map_or(DeclaredVersion::Unresolved, |v| {
                if conditions::version(v) < conditions::version(&minimum_version) {
                    DeclaredVersion::Below(v.clone())
                } else {
                    DeclaredVersion::AtOrAbove(v.clone())
                }
            }),
        Some("missing") | None => DeclaredVersion::Missing,
        _ => DeclaredVersion::Unresolved,
    };
    let build_target = build_target(facts);
    Some(MigrationPlan {
        role: if value("role") == "primary" {
            MigrationRole::Primary
        } else {
            MigrationRole::Alternative
        },
        version_field,
        minimum_version,
        tested_version: value("tested_version"),
        declared_version,
        build_target,
    })
}

fn build_target(facts: &std::collections::BTreeMap<String, String>) -> Option<String> {
    (facts.get("occurrence.language").map(String::as_str) == Some("java")
        && facts.get("project.build.java.kind").map(String::as_str) == Some("exact_declaration"))
    .then(|| facts.get("project.build.java.declared_version"))
    .flatten()
    .filter(|v| v.len() <= 64 && conditions::version(v).is_some())
    .cloned()
}

pub fn migration_role(record: &Record) -> Option<MigrationRole> {
    let Body::Message { fields, .. } = &record.body else {
        return None;
    };
    match fields.get("remediation.migration.role").map(String::as_str) {
        Some("primary") => Some(MigrationRole::Primary),
        Some("alternative") => Some(MigrationRole::Alternative),
        _ => None,
    }
}

impl MigrationPlan {
    /// Localize the selected plan, never the code. The same full payload binds
    /// both the English action and its Japanese projection.
    pub fn project(&self, record: &mut Record) {
        let Body::Message {
            language,
            fields,
            steps,
            ..
        } = &mut record.body
        else {
            return;
        };
        let ja = language == "ja";
        let role = role_label(self.role, ja);
        if let Some(title) = fields.get_mut("title") {
            *title = format!("{role}: {title}");
        }
        let current = match (&self.declared_version, ja) {
            (DeclaredVersion::Below(v), false) => format!("Declared {v}: upgrade is required to meet the documented minimum {}.", self.minimum_version),
            (DeclaredVersion::Below(v), true) => format!("宣言版{v}は文書上の対応境界{}より古いため、先に更新が必要です。", self.minimum_version),
            (DeclaredVersion::AtOrAbove(v), false) => format!("Declared {v} meets the documented version boundary {}; do not downgrade to the tested version. Verify actual API/provider/build support.", self.minimum_version),
            (DeclaredVersion::AtOrAbove(v), true) => format!("宣言版{v}は文書上の版境界{}を満たします。検証版へ下げず、実際のAPI・provider・build対応を確認してください。", self.minimum_version),
            (DeclaredVersion::Conflict, false) => "Conflicting declarations: resolve the project version before choosing a target.".into(),
            (DeclaredVersion::Conflict, true) => "宣言が競合しています。移行先を選ぶ前に所属プロジェクトの版を確認してください。".into(),
            (DeclaredVersion::Unresolved, false) => "The declared version is constrained or unresolved; establish the effective requirement before upgrading.".into(),
            (DeclaredVersion::Unresolved, true) => "宣言版は制約付き、または未解決です。更新前に有効な版条件を確認してください。".into(),
            (DeclaredVersion::Missing, false) => "No exact scoped declaration is available; check the current version before choosing an upgrade.".into(),
            (DeclaredVersion::Missing, true) => "所属範囲の正確な宣言版は不明です。更新を決める前に現在版を確認してください。".into(),
        };
        let stage = if ja {
            format!("{current} このコードは必要な更新・設定後の参考例であり、現在環境で使えることや更新の実施済みを意味しません。実行検証版: {}。宣言は導入済み環境の証明ではありません。", self.tested_version)
        } else {
            format!("{current} This is a reference for the environment after required upgrades/configuration, not evidence of current support or a completed upgrade. Executed fixture version: {}. A declaration does not attest the installed environment.", self.tested_version)
        };
        steps.insert(0, stage);
        if let Some(version) = &self.build_target {
            steps.insert(1, if ja {
                format!("Javaのビルド対象は宣言上{version}です。これは稼働中JVMの版ではありません。ビルド設定と実際のランタイム対応を別々に確認してください。ビルド対象の数値だけでランタイム更新を必須とは判断しません。")
            } else {
                format!("The declared Java compilation target is {version}, not the running JVM version. Check build compatibility and actual runtime support separately; this build-target number alone does not require a runtime upgrade.")
            });
        }
    }
}
fn role_label(role: MigrationRole, ja: bool) -> &'static str {
    match (role, ja) {
        (MigrationRole::Primary, false) => "Primary migration after upgrade",
        (MigrationRole::Primary, true) => "更新後の移行例（第一候補）",
        (MigrationRole::Alternative, false) => "Alternative implementation after upgrade",
        (MigrationRole::Alternative, true) => "更新後の参考例（代替手段）",
    }
}
