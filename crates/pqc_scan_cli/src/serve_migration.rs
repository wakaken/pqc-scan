//! Opt-in, session-bound adapters. All decisions remain in the core evaluator.
use super::*;
use pqc_scan_core::migration::{
    self, ClaimAnswer, ClaimValue, ContextClaims, ContextSelection, InputFormat, MigrationContext,
    Provenance, SavedEvidence,
};
use serde::Deserialize;
use std::io::Read;
const INPUT_LIMIT: usize = 32 * 1024 * 1024;
const PREVIEW_LIMIT: usize = 3 * 1024 * 1024;
const RESPONSE_LIMIT: usize = 16 * 1024 * 1024;
#[derive(Clone)]
pub(super) struct Draft {
    token: String,
    input_sha256: String,
    as_of: String,
    context: Option<Vec<u8>>,
}

pub(super) struct Generation {
    token: String,
    value: Value,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ScopeRequest {
    input_sha256: String,
    keys: Vec<String>,
    module: Option<String>,
    #[serde(default)]
    excluded: Vec<usize>,
}
fn overview(state: &State, id: u64) -> Result<Value> {
    Ok(pqc_scan_report::migration_overview(&evidence(state, id)?))
}
fn scope(state: &State, id: u64, request: ScopeRequest) -> Result<Value> {
    if request.keys.len() > 256
        || request.keys.iter().any(|k| k.len() > 512)
        || request.excluded.len() > 4096
        || request.module.as_ref().is_some_and(|s| s.len() > 4096)
    {
        return Err(migration::Error::ResourceLimit.into());
    }
    let e = evidence(state, id)?;
    if e.input().sha256 != request.input_sha256 {
        return Err(migration::Error::InputBindingMismatch.into());
    }
    let keys: std::collections::BTreeSet<_> = request.keys.iter().collect();
    let valid: std::collections::BTreeSet<_> = e
        .targets()
        .iter()
        .map(pqc_scan_report::migration_scope_key)
        .collect();
    if keys.iter().any(|k| !valid.contains(*k)) {
        bail!("invalid scope");
    }
    let excluded: std::collections::BTreeSet<_> = request.excluded.into_iter().collect();
    if excluded.iter().any(|i| *i == 0 || *i > e.targets().len()) {
        bail!("invalid exclusion");
    }
    let mut rows = vec![];
    let mut cohorts = BTreeMap::<String, Value>::new();
    let mut all = 0;
    let mut ambiguous = 0;
    let mut owned = 0;
    for (i, t) in e.targets().iter().enumerate() {
        if request.module.as_ref().is_some_and(|m| {
            t.source_ref
                .path
                .as_deref()
                .unwrap_or("")
                .split(['/', '\\'])
                .next()
                .unwrap_or("")
                != m
        }) {
            continue;
        }
        let key = pqc_scan_report::migration_scope_key(t);
        let parts: Value = serde_json::from_str(&key)?;
        let entry = cohorts.entry(key.clone()).or_insert_with(|| json!({"key":key,"purpose":parts[0],"role":parts[1],"location":parts[2],"total":0,"eligible":0,"owned":0}));
        entry["total"] = (entry["total"].as_u64().unwrap() + 1).into();
        if t.is_bindable() {
            ownership_field(&excluded, i, entry);
        }
        if !keys.contains(&key) {
            continue;
        }
        all += 1;
        if !t.is_bindable() {
            ambiguous += 1;
            continue;
        }
        if excluded.contains(&(i + 1)) {
            owned += 1;
            continue;
        }
        if rows.len() == 4096 {
            return Err(migration::Error::ResourceLimit.into());
        }
        rows.push(display(i, t));
    }
    Ok(
        json!({"input":e.input(),"total":all,"ambiguous":ambiguous,"owned":owned,"targets":rows,"cohorts":cohorts.into_values().collect::<Vec<_>>()}),
    )
}

fn ownership_field(excluded: &std::collections::BTreeSet<usize>, i: usize, entry: &mut Value) {
    let field = if excluded.contains(&(i + 1)) {
        "owned"
    } else {
        "eligible"
    };
    entry[field] = (entry[field].as_u64().unwrap() + 1).into();
}

#[derive(Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
enum Answer {
    Known { field: String, value: ClaimValue },
    Unknown { field: String },
}
#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
enum Preview {
    WithoutContext {
        input_sha256: String,
        as_of: String,
    },
    Generate {
        input_sha256: String,
        as_of: String,
        organization_id: String,
        system_id: String,
        selected: Vec<usize>,
        answers: Vec<Answer>,
        actor: Option<String>,
        asserted_at: Option<String>,
        valid_until: Option<String>,
    },
    GenerateGroups {
        input_sha256: String,
        as_of: String,
        organization_id: String,
        groups: Vec<AnswerGroup>,
        #[serde(default)]
        references: Vec<migration::ContextReference>,
    },
    ImportContext {
        input_sha256: String,
        as_of: String,
        context: String,
    },
}
impl Preview {
    fn as_of(&self) -> &str {
        match self {
            Self::WithoutContext { as_of, .. }
            | Self::Generate { as_of, .. }
            | Self::GenerateGroups { as_of, .. }
            | Self::ImportContext { as_of, .. } => as_of,
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AnswerGroup {
    system_id: String,
    selected: Vec<usize>,
    answers: Vec<Answer>,
    actor: Option<String>,
    asserted_at: Option<String>,
    valid_until: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Confirmation {
    token: String,
    language: Option<String>,
}
struct TargetQuery {
    job: u64,
    page: usize,
    limit: usize,
    search: String,
    role: String,
}
fn query(query: &str) -> Result<TargetQuery> {
    let mut values = BTreeMap::new();
    for pair in query.split('&') {
        let (key, value) = pair.split_once('=').context("invalid query")?;
        if !["job", "page", "limit", "search", "role"].contains(&key)
            || values.insert(key, decode(value)?).is_some()
        {
            bail!("invalid query");
        }
    }
    let job = values.get("job").context("missing job")?.parse()?;
    let page = values
        .get("page")
        .map(|s| s.parse())
        .transpose()?
        .unwrap_or(0);
    let limit = values
        .get("limit")
        .map(|s| s.parse())
        .transpose()?
        .unwrap_or(100);
    let search = values.get("search").cloned().unwrap_or_default();
    let role = values.get("role").cloned().unwrap_or_default();
    if ![20, 100].contains(&limit) || search.len() > 256 || role.len() > 64 {
        bail!("invalid query");
    }
    Ok(TargetQuery {
        job,
        page,
        limit,
        search,
        role,
    })
}
fn body(request: &mut Request, limit: usize) -> Result<Vec<u8>> {
    if header(request, "Content-Type").and_then(|v| v.split(';').next()) != Some("application/json")
    {
        bail!("invalid content type");
    }
    let length = header(request, "Content-Length")
        .context("length required")?
        .parse::<usize>()?;
    if request.body_length() != Some(length) {
        bail!("invalid length");
    }
    if length > limit {
        return Err(migration::Error::ResourceLimit.into());
    }
    let mut bytes = Vec::with_capacity(length);
    request
        .as_reader()
        .take((limit + 1) as u64)
        .read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(migration::Error::ResourceLimit.into());
    }
    if bytes.len() != length {
        bail!("invalid body length");
    }
    Ok(bytes)
}
fn evidence(state: &State, id: u64) -> Result<SavedEvidence> {
    evidence_at(state, id, None)
}
fn evidence_at(state: &State, id: u64, as_of: Option<&str>) -> Result<SavedEvidence> {
    if !state
        .jobs
        .lock()
        .unwrap()
        .entries
        .get(&id)
        .is_some_and(|j| j["status"] == "ready" && j["migration_input"] == true)
    {
        bail!("unavailable job");
    }
    let path = state
        .output
        .join(id.to_string())
        .join("scan.inventory.v1.json");
    Ok(if let Some(kb) = &state.knowledge {
        if let Some(as_of) = as_of {
            SavedEvidence::read_with_knowledge(&path, InputFormat::InventoryV1, kb.clone(), as_of)?
        } else {
            SavedEvidence::read_with_knowledge_at_collection(
                &path,
                InputFormat::InventoryV1,
                kb.clone(),
            )?
        }
    } else {
        SavedEvidence::read(&path, InputFormat::InventoryV1)?
    })
}
fn display(index: usize, target: &migration::Target) -> Value {
    let support_fields = [
        ("unspecified", None),
        ("signature", Some("signature")),
        ("jwt", Some("jwt")),
        ("pki", Some("pki")),
        ("key_establishment", Some("key_establishment")),
        ("encryption", Some("encryption")),
        ("hashing", Some("hashing")),
    ]
    .into_iter()
    .map(|(key, usage)| {
        (
            key.to_owned(),
            json!(migration::input_support_fields(target, usage).expect("fixed supported usage")),
        )
    })
    .collect::<serde_json::Map<_, _>>();
    json!({"number":index+1,"id":target.id,"algorithm":target.technical.algorithm.identifier,"purpose":target.technical.algorithm.purpose,"role":target.source_ref.role,"role_ja":pqc_scan_report::migration_role_label(&target.source_ref.role,pqc_scan_report::ReportLanguage::Ja),"role_en":pqc_scan_report::migration_role_label(&target.source_ref.role,pqc_scan_report::ReportLanguage::En),"path":target.source_ref.path,"line":target.source_ref.line,"selectable":target.is_bindable(),"support_fields":support_fields})
}

fn targets(state: &State, query: &TargetQuery) -> Result<Value> {
    let e = evidence(state, query.job)?;
    let search = query.search.to_lowercase();
    let rows = e
        .targets()
        .iter()
        .enumerate()
        .filter(|(_, target)| {
            (query.role.is_empty() || target.source_ref.role == query.role)
                && (search.is_empty()
                    || format!(
                        "{} {}",
                        target.technical.algorithm.identifier,
                        target.source_ref.path.as_deref().unwrap_or("")
                    )
                    .to_lowercase()
                    .contains(&search))
        })
        .collect::<Vec<_>>();
    let start = query
        .page
        .checked_mul(query.limit)
        .context("invalid page")?;
    if start > rows.len() {
        bail!("invalid page");
    }
    let result = rows
        .iter()
        .skip(start)
        .take(query.limit)
        .map(|(i, t)| display(*i, t))
        .collect::<Vec<_>>();
    let roles = e
        .targets()
        .iter()
        .map(|t| t.source_ref.role.clone())
        .collect::<std::collections::BTreeSet<_>>();
    let role_labels = roles.iter().map(|role| (role.clone(), json!({"ja":pqc_scan_report::migration_role_label(role,pqc_scan_report::ReportLanguage::Ja),"en":pqc_scan_report::migration_role_label(role,pqc_scan_report::ReportLanguage::En)}))).collect::<BTreeMap<_,_>>();
    let mut value = json!({"input":e.input(),"total":rows.len(),"all_total":e.targets().len(),"roles":roles,"role_labels":role_labels,"page":query.page,"targets":result});
    if let Some(snapshot) = &state.knowledge {
        let date = evidence_date(e, snapshot);
        value["context_choices"] = context_choices(snapshot, &date);
    }
    Ok(value)
}

fn evidence_date(
    e: SavedEvidence,
    snapshot: &Arc<pqc_scan_knowledge::KnowledgeSnapshot>,
) -> String {
    e.knowledge()
        .map(|r| r.reference_date)
        .unwrap_or_else(|| snapshot.manifest().reference_date.clone())
}

// Choices are public catalog references, not deployment/support assertions.
// v1 cannot serialize every KB candidate. Keep that wire constraint explicit.
fn context_choices(snapshot: &pqc_scan_knowledge::KnowledgeSnapshot, date: &str) -> Value {
    use pqc_scan_knowledge::{Applicability, Body, Premises};
    let premises = Premises::new();
    let mut candidates = BTreeMap::<String, std::collections::BTreeSet<String>>::new();
    let mut offered = BTreeMap::new();
    let mut scopes = std::collections::BTreeSet::new();
    for record in snapshot.records() {
        let Body::Migration {
            from_ref, use_case, ..
        } = &record.body
        else {
            continue;
        };
        // Iterate the indexed, bounded claims with their actual conditions.
        if snapshot.verified_at(&record.id, date).is_none() || !scopes.insert((from_ref, use_case))
        {
            continue;
        }
        for (claim, applicability) in snapshot.migration_claims(from_ref, use_case, &premises, date)
        {
            if applicability != Applicability::Applicable {
                continue;
            }
            let Body::Migration { candidate_refs, .. } = &claim.body else {
                unreachable!();
            };
            for id in candidate_refs {
                let Some(target) = snapshot.verified_at(id, date) else {
                    continue;
                };
                let Body::Algorithm { name, .. } = &target.body else {
                    unreachable!();
                };
                if migration::context_v1_configuration_allowed(use_case, name) {
                    candidates
                        .entry(use_case.clone())
                        .or_default()
                        .insert(name.clone());
                    offered.insert(id.clone(), name.clone());
                }
            }
        }
    }
    let mut parameters = BTreeMap::<String, std::collections::BTreeSet<String>>::new();
    for record in snapshot.records() {
        if snapshot.verified_at(&record.id, date).is_none() {
            continue;
        }
        let Body::Algorithm {
            name,
            family_ref,
            legacy,
            ..
        } = &record.body
        else {
            continue;
        };
        if let Some(family) = family_ref
            .as_ref()
            .and_then(|id| offered.get(id))
            .filter(|family| name != *family)
            .or_else(|| {
                (legacy.namespace != "family")
                    .then(|| offered.get(&record.id))
                    .flatten()
            })
        {
            parameters
                .entry(family.clone())
                .or_default()
                .insert(name.clone());
        }
    }
    json!({"candidates":candidates,"parameters":parameters,"basis":"admitted_catalog_references_within_context_v1"})
}
fn group_selections(
    groups: Vec<AnswerGroup>,
    references: &[migration::ContextReference],
) -> Result<Vec<ContextSelection>> {
    if groups.len() > 4096 {
        return Err(migration::Error::ResourceLimit.into());
    }
    let mut selections = Vec::new();
    for group in groups {
        if group.selected.is_empty()
            || selections.len().saturating_add(group.selected.len()) > 4096
            || group.answers.len() > 20
        {
            return Err(migration::Error::ResourceLimit.into());
        }
        let claims = if group.answers.is_empty() {
            if group.actor.is_some() || group.asserted_at.is_some() || group.valid_until.is_some() {
                bail!("provenance without answers");
            }
            ContextClaims::default()
        } else {
            let answers = group
                .answers
                .into_iter()
                .map(|a| match a {
                    Answer::Known { field, value } => ClaimAnswer {
                        field,
                        value: Some(value.into_value()),
                    },
                    Answer::Unknown { field } => ClaimAnswer { field, value: None },
                })
                .collect::<Vec<_>>();
            ContextClaims::from_answers_with_references(
                &answers,
                Provenance::operator(
                    group.actor.as_deref().context("actor required")?,
                    group.asserted_at.as_deref().context("assertion required")?,
                    group.valid_until.as_deref(),
                )?,
                references,
            )?
        };
        append_selections(&mut selections, group.selected, &group.system_id, claims)?;
    }
    Ok(selections)
}

fn append_selections(
    selections: &mut Vec<ContextSelection>,
    selected: Vec<usize>,
    system_id: &str,
    claims: ContextClaims,
) -> anyhow::Result<()> {
    for number in selected {
        selections.push(ContextSelection {
            target_index: number.checked_sub(1).context("invalid index")?,
            system_id: system_id.to_owned(),
            claims: claims.clone(),
        });
    }
    Ok(())
}
fn import(state: &State, bytes: Vec<u8>, filename: Option<String>) -> Result<Value> {
    if filename.as_ref().is_some_and(|name| {
        name.is_empty()
            || name.len() > 1024
            || name.chars().any(char::is_control)
            || name.contains(['/', '\\'])
    }) {
        bail!("invalid filename");
    }
    read_import(state, &bytes)?;
    let mut jobs = state.jobs.lock().unwrap();
    if jobs.active || jobs.next >= 20 {
        bail!("session busy or full");
    }
    jobs.next += 1;
    let id = jobs.next;
    let dir = state.output.join(id.to_string());
    pqc_scan_core::safe_output::create_dir_all(&dir)?;
    pqc_scan_core::safe_output::write(&dir.join("scan.inventory.v1.json"), bytes)?;
    let job = json!({"id":id,"path":"Saved inventory","kind":"saved","status":"ready","migration_input":true});
    let mut job = job;
    job["created_at_ms"] = session_time_ms().into();
    if let Some(filename) = filename {
        job["display_name"] = filename.into();
    }
    jobs.entries.insert(id, job.clone());
    Ok(job)
}

fn read_import(state: &State, bytes: &[u8]) -> anyhow::Result<()> {
    if let Some(kb) = &state.knowledge {
        SavedEvidence::from_bytes_with_knowledge_at_collection(
            bytes,
            InputFormat::InventoryV1,
            kb.clone(),
        )?;
    } else {
        SavedEvidence::from_bytes(bytes, InputFormat::InventoryV1)?;
    }
    Ok(())
}
fn preview(state: &State, id: u64, request: Preview) -> Result<Value> {
    let e = evidence_at(state, id, Some(request.as_of()))?;
    let (sha, as_of, bytes) = match request {
        Preview::WithoutContext {
            input_sha256,
            as_of,
        } => {
            migration::generate_context(&e, "organization", &[], &as_of)?;
            (input_sha256, as_of, None)
        }
        Preview::Generate {
            input_sha256,
            as_of,
            organization_id,
            system_id,
            selected,
            answers,
            actor,
            asserted_at,
            valid_until,
        } => {
            if selected.len() > 4096 || answers.len() > 19 {
                return Err(migration::Error::ResourceLimit.into());
            }
            let claims = if answers.is_empty() {
                if actor.is_some() || asserted_at.is_some() || valid_until.is_some() {
                    bail!("provenance without answers");
                }
                ContextClaims::default()
            } else {
                if selected.is_empty() {
                    bail!("unbound answers");
                }
                let answers = map_answers(answers);
                ContextClaims::from_answers(
                    &answers,
                    Provenance::operator(
                        actor.as_deref().context("actor required")?,
                        asserted_at.as_deref().context("assertion required")?,
                        valid_until.as_deref(),
                    )?,
                )?
            };
            let selections = selected
                .into_iter()
                .map(|n| {
                    Ok(ContextSelection {
                        target_index: n.checked_sub(1).context("invalid index")?,
                        system_id: system_id.clone(),
                        claims: claims.clone(),
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            let bytes = migration::generate_context(&e, &organization_id, &selections, &as_of)?;
            (input_sha256, as_of, Some(bytes))
        }
        Preview::GenerateGroups {
            input_sha256,
            as_of,
            organization_id,
            groups,
            references,
        } => {
            let selections = group_selections(groups, &references)?;
            let bytes = migration::generate_context_with_references(
                &e,
                &organization_id,
                &selections,
                &as_of,
                &references,
            )?;
            let context = MigrationContext::from_bytes(&bytes)?;
            let bound = context.bind(&e, &as_of)?;
            if e.targets().iter().any(|target| {
                bound
                    .target(&target.id)
                    .is_some_and(|t| t.purpose_conflicting)
            }) {
                bail!("purpose mismatch");
            }
            (input_sha256, as_of, Some(bytes))
        }
        Preview::ImportContext {
            input_sha256,
            as_of,
            context,
        } => preview_binding(&e, input_sha256, as_of, context)?,
    };
    if sha != e.input().sha256 {
        return Err(migration::Error::InputBindingMismatch.into());
    }
    let mut scope = Vec::new();
    let mut resolved = Vec::new();
    let mut purpose_conflicting = false;
    if let Some(bytes) = &bytes {
        let v: Value = serde_json::from_slice(bytes)?;
        validate_preview_binding(
            e,
            &as_of,
            &mut scope,
            &mut resolved,
            &mut purpose_conflicting,
            v,
            bytes,
        )?;
    }
    let token = random_token()?;
    let as_of = migration::parse_as_of(&as_of)?;
    let context = bytes
        .as_ref()
        .map(|b| String::from_utf8(b.clone()))
        .transpose()?;
    state.drafts.lock().unwrap().insert(
        id,
        Draft {
            token: token.clone(),
            input_sha256: sha.clone(),
            as_of: as_of.clone(),
            context: bytes,
        },
    );
    Ok(
        json!({"token":token,"input_sha256":sha,"as_of":as_of,"scope":scope,"context":context,"resolved":resolved,"purpose_conflicting":purpose_conflicting}),
    )
}

fn validate_preview_binding(
    e: SavedEvidence,
    as_of: &str,
    scope: &mut Vec<Value>,
    resolved: &mut Vec<Value>,
    purpose_conflicting: &mut bool,
    v: Value,
    bytes: &[u8],
) -> anyhow::Result<()> {
    let context = MigrationContext::from_bytes(bytes)?;
    let bound = context.bind(&e, as_of)?;
    let lookup = e
        .targets()
        .iter()
        .enumerate()
        .map(|(i, t)| (t.id.as_str(), (i, t)))
        .collect::<BTreeMap<_, _>>();
    for binding in v["bindings"].as_array().context("invalid context")? {
        let (i, t) = lookup
            .get(binding["target_id"].as_str().context("invalid target")?)
            .context("invalid target")?;
        scope.push(display(*i, t));
        if let Some(target) = bound.target(&t.id) {
            *purpose_conflicting |= target.purpose_conflicting;
            for claim in target.claims() {
                resolved.push(
                    json!({"target_number":i+1,"field":claim.field,"freshness":claim.freshness}),
                );
            }
        }
    }
    Ok(())
}

fn preview_binding(
    e: &SavedEvidence,
    input_sha256: String,
    as_of: String,
    context: String,
) -> anyhow::Result<(String, String, Option<Vec<u8>>)> {
    let c = MigrationContext::from_bytes(context.as_bytes())?;
    c.bind(e, &as_of)?;
    Ok((input_sha256, as_of, Some(c.to_bytes()?)))
}

fn map_answers(answers: Vec<Answer>) -> Vec<ClaimAnswer> {
    answers
        .into_iter()
        .map(|a| match a {
            Answer::Known { field, value } => ClaimAnswer {
                field,
                value: Some(value.into_value()),
            },
            Answer::Unknown { field } => ClaimAnswer { field, value: None },
        })
        .collect::<Vec<_>>()
}
fn confirm(
    state: &State,
    id: u64,
    confirmation: Confirmation,
    mut progress: impl FnMut(Value),
) -> Result<Value> {
    progress(json!({"phase":"loading"}));
    let draft = state
        .drafts
        .lock()
        .unwrap()
        .get(&id)
        .filter(|d| d.token == confirmation.token)
        .cloned()
        .context("draft expired")?;
    let e = evidence_at(state, id, Some(&draft.as_of))?;
    if e.input().sha256 != draft.input_sha256 {
        state.drafts.lock().unwrap().remove(&id);
        return Err(migration::Error::InputBindingMismatch.into());
    }
    let context = draft
        .context
        .as_deref()
        .map(MigrationContext::from_bytes)
        .transpose()?;
    progress(json!({"phase":"evaluating","targets":e.targets().len()}));
    let report = confirmed_report(state, &draft, &e, &context)?;
    let language = match confirmation.language.as_deref().unwrap_or("ja") {
        "en" => pqc_scan_report::ReportLanguage::En,
        "ja" => pqc_scan_report::ReportLanguage::Ja,
        _ => bail!("invalid language"),
    };
    let dir = state.output.join(id.to_string()).join("migration");
    let context_path = dir.join("migration-context.json");
    e.validate_output_paths(
        context.as_ref(),
        &[
            context_path.clone(),
            dir.join(report.json_file_name()),
            dir.join("scan.knowledge.v2.json"),
            dir.join(pqc_scan_report::MIGRATION_HTML),
            dir.join(pqc_scan_report::MIGRATION_MARKDOWN),
        ],
    )?;
    state
        .jobs
        .lock()
        .unwrap()
        .entries
        .get_mut(&id)
        .context("unavailable job")?["migration_ready"] = false.into();
    let label = job_label(state, id);
    let mut label = label
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>();
    truncate_label(&mut label);
    let report_progress = |phase| {
        use pqc_scan_report::MigrationReportProgress as P;
        progress(match phase {
            P::Validating => json!({"phase":"validating"}),
            P::Json => json!({"phase":"json"}),
            P::Markdown => json!({"phase":"markdown"}),
            P::Html => json!({"phase":"html"}),
            P::Writing { completed, total } => {
                json!({"phase":"writing","completed":completed,"total":total})
            }
        });
    };
    let report_label = Some(if label.trim().is_empty() {
        "Saved scan"
    } else {
        &label
    });
    let mut receipts = if state.knowledge.is_some() {
        pqc_scan_report::write_knowledge_migration_assessment_reports(
            &report,
            &e,
            context.as_ref(),
            &dir,
            language,
            report_label,
            report_progress,
        )?
    } else {
        pqc_scan_report::write_migration_assessment_reports_with_label_and_progress(
            &report,
            &e,
            context.as_ref(),
            &dir,
            language,
            report_label,
            report_progress,
        )?;
        vec![]
    };
    progress(json!({"phase":"context"}));
    write_confirmed_context(draft, context_path, &mut receipts)?;
    if let Some(kb) = state.knowledge.as_deref() {
        super::super::knowledge_provenance::write_saved(
            kb,
            &e,
            context.as_ref(),
            &report,
            &receipts,
            &dir,
        )?;
    }
    state
        .jobs
        .lock()
        .unwrap()
        .entries
        .get_mut(&id)
        .context("unavailable job")?["migration_ready"] = true.into();
    state.drafts.lock().unwrap().remove(&id);
    let mut result = json!({"report":format!("reports/{id}/migration.assessment.html"),"json":format!("reports/{id}/{}", report.json_file_name()),"context":context.is_some()});
    if state.knowledge.is_some() {
        result["knowledge"] = format!("reports/{id}/migration.knowledge.v2.json").into();
    }
    Ok(result)
}

fn write_confirmed_context(
    draft: Draft,
    context_path: PathBuf,
    receipts: &mut Vec<pqc_scan_core::safe_output::OutputReceipt>,
) -> anyhow::Result<()> {
    if let Some(bytes) = draft.context {
        receipts.push(pqc_scan_core::safe_output::write_with_receipt(
            &context_path,
            bytes,
        )?);
    } else if context_path.exists() {
        std::fs::remove_file(&context_path)?;
    }
    Ok(())
}

fn confirmed_report(
    state: &State,
    draft: &Draft,
    e: &SavedEvidence,
    context: &Option<MigrationContext>,
) -> std::result::Result<migration::MigrationAssessment, anyhow::Error> {
    Ok(if state.knowledge.is_some() {
        migration::evaluate_with_knowledge(e, context.as_ref(), &draft.as_of)?
    } else {
        migration::evaluate(e, context.as_ref(), &draft.as_of)?
    })
}

fn job_label(state: &State, id: u64) -> String {
    state
        .jobs
        .lock()
        .unwrap()
        .entries
        .get(&id)
        .and_then(|j| {
            if j["kind"] == "saved" {
                j["display_name"].as_str()
            } else {
                j["path"]
                    .as_str()
                    .filter(|p| !p.is_empty() && *p != ".")
                    .or_else(|| j["display_name"].as_str())
            }
        })
        .unwrap_or("Saved scan")
        .chars()
        .take(120)
        .collect::<String>()
}

fn truncate_label(label: &mut String) {
    if label.len() > 256 {
        while label.len() > 253 {
            label.pop();
        }
        label.push_str("...");
    }
}
fn start_generation(state: &Arc<State>, id: u64, confirmation: Confirmation) -> Result<Value> {
    if !matches!(
        confirmation.language.as_deref().unwrap_or("ja"),
        "ja" | "en"
    ) {
        bail!("invalid language");
    }
    if state
        .drafts
        .lock()
        .unwrap()
        .get(&id)
        .is_none_or(|d| d.token != confirmation.token)
    {
        bail!("draft expired");
    }
    let mut jobs = state.jobs.lock().unwrap();
    if jobs.active {
        bail!("busy");
    }
    jobs.active = true;
    if let Some(job) = jobs.entries.get_mut(&id) {
        job["migration_ready"] = false.into();
    }
    drop(jobs);
    let token = confirmation.token.clone();
    state.generations.lock().unwrap().insert(
        id,
        Generation {
            token: token.clone(),
            value: json!({"status":"running","phase":"loading"}),
        },
    );
    let owner = Arc::clone(state);
    std::thread::spawn(move || {
        finish_generation(id, confirmation, owner);
    });
    Ok(json!({"token":token,"status":"running"}))
}

fn finish_generation(id: u64, confirmation: Confirmation, owner: Arc<State>) {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        confirm(&owner, id, confirmation, |phase| {
            let mut runs = owner.generations.lock().unwrap();
            if let Some(run) = runs.get_mut(&id) {
                run.value = phase;
                run.value["status"] = "running".into();
            }
        })
    }));
    let value = match result {
        Ok(Ok(result)) => json!({"status":"ready","phase":"complete","result":result}),
        Ok(Err(error)) => {
            json!({"status":"failed","error":error.downcast_ref::<migration::Error>().map(ToString::to_string).unwrap_or_else(||if error.to_string()=="resource_limit" {"resource_limit".into()}else{"generation_failed".into()})})
        }
        Err(_) => json!({"status":"failed","error":"generation_failed"}),
    };
    if value["status"] == "failed" {
        owner.drafts.lock().unwrap().remove(&id);
    }
    owner.jobs.lock().unwrap().active = false;
    if let Some(run) = owner.generations.lock().unwrap().get_mut(&id) {
        run.value = value;
    }
}
fn dispatch(
    request: &mut Request,
    state: &Arc<State>,
    route: &str,
    query_text: &str,
) -> Result<Value> {
    if route == "api/migration/import" && request.method() == &Method::Post {
        if !query_text.is_empty() {
            bail!("invalid query");
        }
        let filename = header(request, "X-Pqc-Filename").map(decode).transpose()?;
        return import(state, body(request, INPUT_LIMIT)?, filename);
    }
    let parameters = query(query_text)?;
    let id = parameters.job;
    if route != "api/migration/targets"
        && route != "api/migration/use-evidence"
        && (parameters.page != 0
            || parameters.limit != 100
            || !parameters.search.is_empty()
            || !parameters.role.is_empty())
    {
        bail!("invalid query");
    }
    if request.method() == &Method::Post
        && state
            .generations
            .lock()
            .unwrap()
            .get(&id)
            .is_some_and(|g| g.value["status"] == "running")
    {
        bail!("generation busy");
    }
    match (request.method(), route) {
        (&Method::Get, "api/migration/use-evidence") => list_use_evidence(state, &parameters, id),
        (&Method::Get, "api/migration/overview") => overview(state, id),
        (&Method::Post, "api/migration/scope") => scope(
            state,
            id,
            serde_json::from_slice(&body(request, PREVIEW_LIMIT)?)?,
        ),
        (&Method::Get, "api/migration/progress") => generation_status(request, state, id),
        (&Method::Post, "api/migration/start") => {
            start_generation(state, id, serde_json::from_slice(&body(request, 1024)?)?)
        }
        (&Method::Get, "api/migration/targets") => targets(state, &parameters),
        (&Method::Post, "api/migration/preview") => preview_response(request, state, id),
        (&Method::Post, "api/migration/assess") => {
            if state.jobs.lock().unwrap().active {
                bail!("busy");
            }
            confirm(
                state,
                id,
                serde_json::from_slice(&body(request, 1024)?)?,
                |_| {},
            )
        }
        (&Method::Post, "api/migration/cancel") => {
            let c: Confirmation = serde_json::from_slice(&body(request, 1024)?)?;
            let mut drafts = state.drafts.lock().unwrap();
            if drafts.get(&id).is_none_or(|d| d.token != c.token) {
                bail!("draft expired");
            }
            drafts.remove(&id);
            Ok(json!({"cancelled":true}))
        }
        _ => bail!("invalid route"),
    }
}

fn preview_response(request: &mut Request, state: &Arc<State>, id: u64) -> anyhow::Result<Value> {
    let mut value = preview(
        state,
        id,
        serde_json::from_slice(&body(request, PREVIEW_LIMIT)?)?,
    )?;
    if header(request, "X-Pqc-Compact-Preview") == Some("1") {
        value
            .as_object_mut()
            .unwrap()
            .retain(|key, _| ["token", "input_sha256", "as_of", "context"].contains(&key.as_str()));
    }
    Ok(value)
}

fn list_use_evidence(
    state: &Arc<State>,
    parameters: &TargetQuery,
    id: u64,
) -> anyhow::Result<Value> {
    let offset = parameters
        .page
        .checked_mul(parameters.limit)
        .context("invalid page")?;
    Ok(migration::uses::list(
        &evidence(state, id)?,
        offset,
        parameters.limit,
    )?)
}

fn generation_status(request: &mut Request, state: &Arc<State>, id: u64) -> anyhow::Result<Value> {
    let runs = state.generations.lock().unwrap();
    let run = runs
        .get(&id)
        .filter(|g| Some(g.token.as_str()) == header(request, "X-Pqc-Migration-Token"))
        .context("unavailable generation")?;
    Ok(run.value.clone())
}
// Each part stays byte-exact, including duplicate keys and line endings.
// Do not parse and reserialize the supplied context or prior inventory in JS.
fn use_report(
    request: &mut Request,
    state: &State,
    query_text: &str,
) -> Result<(&'static str, Vec<u8>)> {
    use migration::uses::{self, UseInputs};
    let q = query(query_text)?;
    if request.method() != &Method::Post
        || header(request, "Content-Type") != Some("application/octet-stream")
        || header(request, "X-Pqc-Job") != Some(q.job.to_string().as_str())
        || state.jobs.lock().unwrap().active
    {
        bail!("invalid request")
    }
    let format = match header(request, "X-Pqc-Format") {
        Some("json") => "json",
        Some("html") => "html",
        Some("md") => "md",
        Some("bundle") => "bundle",
        _ => bail!("invalid format"),
    };
    if invalid_export_query(&q) {
        bail!("invalid query");
    }
    let as_of = header(request, "X-Pqc-As-Of")
        .context("missing time")?
        .to_owned();
    let e = evidence_at(state, q.job, Some(&as_of))?;
    if header(request, "X-Pqc-Input") != Some(e.input().sha256.as_str()) {
        return Err(migration::Error::InputBindingMismatch.into());
    }
    let mut sizes = [0usize; 4];
    let mut values = header(request, "X-Pqc-Lengths")
        .context("missing sizes")?
        .split(',');
    for (s, max) in sizes.iter_mut().zip([
        uses::INPUT_LIMIT,
        uses::INPUT_LIMIT,
        uses::RESULT_LIMIT,
        INPUT_LIMIT,
    ]) {
        *s = values.next().context("missing size")?.parse()?;
        if *s > max {
            return Err(migration::Error::ResourceLimit.into());
        }
    }
    if values.next().is_some() || request.body_length() != Some(sizes.iter().sum()) || sizes[0] == 0
    {
        bail!("invalid sizes")
    }
    let mut parts = Vec::new();
    read_report_parts(request, sizes, &mut parts)?;
    let part = |i: usize| (!parts[i].is_empty()).then_some(parts[i].as_slice());
    let context = part(1).map(MigrationContext::from_bytes).transpose()?;
    let review = pqc_scan_core::application::Review::start(&e, context.as_ref(), &as_of)?;
    let result = review.assess_uses(UseInputs {
        context: &parts[0],
        previous: part(2),
        previous_inventory: part(3),
    })?;
    let lang = match header(request, "X-Pqc-Language") {
        Some("ja") => pqc_scan_report::ReportLanguage::Ja,
        Some("en") => pqc_scan_report::ReportLanguage::En,
        _ => bail!("invalid language"),
    };
    if format == "json" {
        return Ok(("application/json; charset=utf-8", uses::encode(&result)?));
    }
    let [(_, json), (_, md), (_, html)] = pqc_scan_report::use_report::artifacts(&result, lang)?;
    // A bounded, session-local preview. The first two big-endian u32 lengths
    // delimit the original JSON and Markdown bytes, followed by the HTML.
    // If they cannot fit together, use the original separate download routes.
    if format == "bundle" && 8 + json.len() + md.len() + html.len() <= RESPONSE_LIMIT {
        let mut bytes = Vec::with_capacity(8 + json.len() + md.len() + html.len());
        append_bundle_lengths(&json, &md, &mut bytes)?;
        for part in [json, md, html] {
            bytes.extend(part);
        }
        return Ok(("application/octet-stream", bytes));
    }
    Ok(report_response(format, md, html))
}

fn read_report_parts(
    request: &mut Request,
    sizes: [usize; 4],
    parts: &mut Vec<Vec<u8>>,
) -> anyhow::Result<()> {
    for size in sizes {
        let mut bytes = vec![0; size];
        request.as_reader().read_exact(&mut bytes)?;
        parts.push(bytes);
    }
    Ok(())
}

fn append_bundle_lengths(json: &[u8], md: &[u8], bytes: &mut Vec<u8>) -> anyhow::Result<()> {
    for part in [json, md] {
        bytes.extend_from_slice(&u32::try_from(part.len())?.to_be_bytes());
    }
    Ok(())
}

fn invalid_export_query(q: &TargetQuery) -> bool {
    q.page != 0 || q.limit != 100 || !q.search.is_empty() || !q.role.is_empty()
}

fn report_response(format: &str, md: Vec<u8>, html: Vec<u8>) -> (&str, Vec<u8>) {
    if format == "md" {
        ("text/markdown; charset=utf-8", md)
    } else {
        ("text/html; charset=utf-8", html)
    }
}
pub(super) fn handle(mut request: Request, state: &Arc<State>, route: &str, query: &str) {
    let result = if route == "api/migration/use-report" {
        use_report(&mut request, state, query)
    } else {
        dispatch(&mut request, state, route, query).and_then(|value| {
            Ok((
                "application/json; charset=utf-8",
                serde_json::to_vec(&value)?,
            ))
        })
    };
    match result {
        Ok((mime, bytes)) if bytes.len() <= RESPONSE_LIMIT => reply(request, 200, mime, bytes),
        Ok(_) => json_reply(request, 413, json!({"error":"resource_limit"})),
        Err(error) => {
            let code = error
                .downcast_ref::<migration::Error>()
                .map(ToString::to_string)
                .unwrap_or_else(|| "invalid_request".to_owned());
            let status = if code == "resource_limit" { 413 } else { 400 };
            json_reply(request, status, json!({"error":code}));
        }
    }
}
