//! The inventory digest binds an export to its exact input, not its authenticity.
use super::*;
use crate::{
    migration::{bounded, uses, SavedEvidence},
    NativeScan,
};
use anyhow::{ensure, Result};
use serde_json::Value;
use std::path::Path;

pub const JSON_LIMIT: usize = 16 * 1024 * 1024;
const FORMAT: &str = "pqc-scan.crypto-graph";

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Binding {
    site: Site,
    observation: String,
    findings: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Node {
    id: usize,
    point: Point,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    #[serde(skip)]
    excerpts: Vec<super::snippets::Snippet>,
    format: String,
    version: u32,
    inventory_sha256: String,
    scope: Value,
    coverage: Value,
    nodes: Vec<Node>,
    edges: Vec<Edge>,
    bindings: Vec<Binding>,
    stops: Vec<Stop>,
    truncated: bool,
    #[serde(skip_deserializing, skip_serializing_if = "Option::is_none")]
    assessment: Option<Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    snippets: Vec<super::snippets::Snippet>,
    // A view of the accompanying inventory, never accepted from graph JSON.
    #[serde(skip)]
    unmatched: Vec<Value>,
    // Non-binding syntax leads exist only for the current scan's HTML.
    #[serde(skip)]
    review: Option<Vec<(String, Site)>>,
    #[serde(skip)]
    review_limited: bool,
}

fn bindings(native: &NativeScan, edges: &[Edge]) -> Vec<Binding> {
    let sites: BTreeMap<_, _> = edges
        .iter()
        .flat_map(|e| &e.evidence)
        .filter_map(|s| Some(((s.path.as_str(), s.line, s.byte_start?), s)))
        .collect();
    let mut links: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for a in &native.legacy_associations {
        for id in &a.observation_ids {
            links.entry(id).or_default().insert(a.legacy_id.clone());
        }
    }
    native
        .observations
        .iter()
        .filter_map(|o| {
            let t = &o.target;
            let site = sites.get(&(t.path.as_deref()?, t.line?, t.byte_start?))?;
            Some(Binding {
                site: (*site).clone(),
                observation: o.id.clone(),
                findings: links
                    .remove(o.id.as_str())
                    .unwrap_or_default()
                    .into_iter()
                    .collect(),
            })
        })
        .collect()
}

const MAX_HINTS: usize = 1000;

fn unmatched(native: &NativeScan, linked: &[Binding]) -> Vec<Value> {
    let bound: BTreeSet<_> = linked.iter().map(|b| b.observation.as_str()).collect();
    let algorithms: BTreeMap<_, _> = native
        .assets
        .iter()
        .filter(|a| a.kind == "algorithm")
        .filter_map(|a| Some((a.id.as_str(), a.attributes["identifier"].as_str()?)))
        .filter(|(_, name)| crate::identity::safe_token(name) && name.len() <= 64)
        .collect();
    let mut hints = Vec::new();
    for o in &native.observations {
        let Some(rule) = o.rule_id.as_deref() else {
            continue;
        };
        if bound.contains(o.id.as_str()) || !crate::identity::safe_token(rule) {
            continue;
        }
        let t = &o.target;
        let (Some(path), Some(line)) = (&t.path, t.line) else {
            continue;
        };
        let site = Site {
            path: path.clone(),
            line,
            column: t.column.unwrap_or(1),
            byte_start: None,
        };
        let eligible = match path.rsplit('.').next() {
            Some("js" | "ts" | "mjs" | "mts" | "cjs" | "cts" | "tsx" | "jsx") => {
                rule.contains("JOSE") || rule.contains("JWT")
            }
            Some(
                "java" | "go" | "py" | "rs" | "rb" | "php" | "phtml" | "cs" | "c" | "h" | "C"
                | "cc" | "cpp" | "cxx" | "hh" | "hpp" | "hxx",
            ) => true,
            _ => false,
        };
        if !valid_site(&site) || !eligible {
            continue;
        }
        let algorithm = o
            .asset_ids
            .iter()
            .find_map(|id| algorithms.get(id.as_str()));
        hints.push(
            serde_json::json!({"site":site,"rule":rule,"algorithm":algorithm,"observation":o.id}),
        );
        if hints.len() > MAX_HINTS {
            break;
        }
    }
    hints
}

fn valid_site(s: &Site) -> bool {
    s.byte_start.is_none_or(|n| n < 65536)
        && s.line > 0
        && s.column > 0
        && s.line <= 65537
        && s.column <= 65537
        && s.path.len() <= 512
        && !s.path.contains(['\\', ':'])
        && !s.path.chars().any(char::is_control)
        && s.path.split('/').all(|p| !matches!(p, "" | "." | ".."))
        && !crate::file_selection::is_secret_key_path(Path::new(&s.path))
}

fn valid_point(p: &Point) -> bool {
    if p.site.as_ref().is_some_and(|s| !valid_site(s)) {
        return false;
    }
    let label = p.label.as_str();
    match p.kind {
        Kind::Api => p.site.is_some() && api_library(label).is_some(),
        Kind::Library => p.site.is_none() && valid_library(label),
        Kind::Scheme => p.site.is_none() && valid_scheme_label(label),
        Kind::Function | Kind::Setting => {
            p.site.is_some()
                && (matches!(label, "…" | "<module>")
                    || (!label.is_empty()
                        && label.len() <= 64
                        && label
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"_$".contains(&b))
                        && !crate::privacy::is_sensitive_name(label)))
        }
        Kind::Use => false,
    }
}

impl Document {
    pub fn new(graph: Graph, native: &NativeScan, digest: &str) -> Result<Self> {
        let edges: Vec<_> = graph.edges.into_iter().collect();
        let bindings = bindings(native, &edges);
        let doc = Self {
            format: FORMAT.into(),
            version: 1,
            inventory_sha256: digest.into(),
            scope: native.scope.clone(),
            coverage: native.coverage.clone(),
            nodes: graph
                .points
                .into_iter()
                .enumerate()
                .map(|(id, point)| Node { id, point })
                .collect(),
            unmatched: unmatched(native, &bindings),
            review: None,
            excerpts: Vec::new(),
            review_limited: false,
            bindings,
            edges,
            stops: graph.stops.into_iter().collect(),
            truncated: graph.truncated,
            assessment: None,
            snippets: Vec::new(),
        };
        doc.validate()?;
        Ok(doc)
    }
    /// Scan links are valid only for the freshly exported inventory. Stream the
    /// same pretty JSON as the inventory writer without a second output buffer.
    pub fn validate_for_scan(&self, native: &NativeScan) -> Result<()> {
        use sha2::{Digest, Sha256};
        self.validate()?;
        ensure!(self.assessment.is_none(), "invalid_graph_binding");
        let mut hash = Sha256::new();
        serde_json::to_writer_pretty(&mut hash, native)?;
        ensure!(
            self.inventory_sha256 == hex::encode(hash.finalize()),
            "graph_input_mismatch"
        );
        self.validate_bindings(native)
    }

    fn validate_bindings(&self, native: &NativeScan) -> Result<()> {
        ensure!(
            self.scope == native.scope
                && self.coverage == native.coverage
                && self.bindings == bindings(native, &self.edges),
            "invalid_graph_binding"
        );
        Ok(())
    }

    /// Positions in the accompanying HTML graph only. Prefer the relationship
    /// anchored at the observation (e.g. a declaration over its readers).
    /// A shared header or multiple candidate relationships cannot select one.
    pub fn finding_edges(&self) -> BTreeMap<&str, usize> {
        let mut sites = BTreeMap::new();
        for (index, edge) in self.edges.iter().enumerate() {
            for (position, site) in edge.evidence.iter().enumerate() {
                let (primary, indices) = sites.entry(site).or_insert((false, Vec::new()));
                if position == 0 && !*primary {
                    *primary = true;
                    indices.clear();
                }
                if (position == 0) == *primary && indices.last() != Some(&index) {
                    indices.push(index);
                }
            }
        }
        // A hash constructor may also specify the scheme at the call token.
        // Collapse only corroborating evidence belonging to that same call.
        let sites: BTreeMap<_, _> = sites
            .into_iter()
            .map(|(site, (primary, indices))| {
                let target = match indices.as_slice() {
                    [one] => Some(*one),
                    _ if primary => self.unique_call(&indices),
                    _ => None,
                };
                (site, target)
            })
            .collect();
        let mut targets = BTreeMap::new();
        for binding in &self.bindings {
            let edge = sites.get(&binding.site).copied().flatten();
            for finding in &binding.findings {
                let target = targets.entry(finding.as_str()).or_insert(edge);
                if *target != edge {
                    *target = None;
                }
            }
        }
        targets
            .into_iter()
            .filter_map(|(id, edge)| Some((id, edge?)))
            .collect()
    }

    fn unique_call(&self, indices: &[usize]) -> Option<usize> {
        let index = *indices
            .iter()
            .find(|&&i| self.edges[i].kind == Relation::Calls)?;
        let call = &self.edges[index];
        if self.nodes.get(call.to)?.point.kind != Kind::Api {
            return None;
        }
        indices
            .iter()
            .all(|&i| {
                let edge = &self.edges[i];
                i == index
                    || edge.kind == Relation::Specifies && edge.from == call.from
                    || edge.kind == Relation::Imports && edge.from == call.to
            })
            .then_some(index)
    }

    fn snippet_sites(&self) -> impl Iterator<Item = &Site> {
        let settings = self
            .nodes
            .iter()
            .filter(|n| n.point.kind == Kind::Setting)
            .filter_map(|n| n.point.site.as_ref());
        self.edges.iter().map(|e| &e.evidence[0]).chain(settings)
    }
    /// Offer a comparison only for an existing unlinked observation.
    /// This navigation hint never binds the setting to an API call.
    pub fn with_setter_comparisons<'a>(
        mut self,
        comparisons: impl Iterator<Item = &'a (String, Site, Site)>,
    ) -> Self {
        let mut setters = BTreeMap::new();
        for (label, site, api) in comparisons.take(MAX_HINTS) {
            if site.path == api.path && valid_site(api) {
                setters.insert(
                    (label.as_str(), site.path.as_str(), site.line, site.column),
                    api,
                );
            }
        }
        for item in self.unmatched.iter_mut().take(MAX_HINTS) {
            let site = &item["site"];
            let Some(label) = item["algorithm"].as_str() else {
                continue;
            };
            let key = (
                label,
                site["path"].as_str().unwrap_or_default(),
                site["line"].as_u64().unwrap_or_default() as usize,
                site["column"].as_u64().unwrap_or_default() as usize,
            );
            if let Some(api) = setters.get(&key) {
                item["compare"] = serde_json::json!(api);
            }
        }
        self
    }
    /// Add optional, already masked context without displacing any graph facts.
    pub fn with_sources(mut self, sources: impl Iterator<Item = (String, String)>) -> Result<Self> {
        let remaining = JSON_LIMIT.saturating_sub(self.bytes()?.len() + 32);
        let sources: Vec<_> = sources.collect();
        let inputs = || sources.iter().map(|(p, s)| (p.as_str(), s.as_str()));
        self.snippets = super::snippets::collect(self.snippet_sites(), inputs(), remaining)?;
        // Keep auxiliary excerpts outside v1, within the original combined budget.
        let saved: BTreeSet<_> = self.snippet_sites().map(|s| (&s.path, s.line)).collect();
        let inventory: Vec<Site> = self
            .unmatched
            .iter()
            .take(MAX_HINTS)
            .filter_map(|v| serde_json::from_value(v["site"].clone()).ok())
            .collect();
        let sites = inventory
            .iter()
            .filter(|s| !saved.contains(&(&s.path, s.line)));
        let available = remaining
            .min(super::snippets::MAX_BYTES)
            .saturating_sub(serde_json::to_vec(&self.snippets)?.len());
        self.excerpts = super::snippets::collect(sites, inputs(), available)?;
        self.excerpts
            .truncate(MAX_ITEMS.saturating_sub(self.snippets.len()));
        Ok(self)
    }
    fn validate(&self) -> Result<()> {
        ensure!(
            self.format == FORMAT && self.version == 1,
            "unsupported_graph_version"
        );
        ensure!(
            self.nodes.len() <= MAX_ITEMS
                && self.edges.len() <= MAX_ITEMS
                && self.stops.len() <= MAX_ITEMS,
            "graph_resource_limit"
        );
        ensure!(
            self.inventory_sha256.len() == 64
                && self.inventory_sha256.bytes().all(|c| c.is_ascii_hexdigit()),
            "invalid_graph_digest"
        );
        let mut points = BTreeSet::new();
        for (id, n) in self.nodes.iter().enumerate() {
            ensure!(
                id == n.id && valid_point(&n.point) && points.insert(&n.point),
                "invalid_graph_node"
            );
        }
        let values: BTreeSet<_> = self
            .edges
            .iter()
            .filter(|e| e.kind == Relation::Specifies)
            .filter_map(|e| Some((e.from, e.evidence.first()?)))
            .collect();
        let mut seen = BTreeSet::new();
        let mut linked = BTreeSet::new();
        for e in &self.edges {
            let (Some(a), Some(b)) = (self.nodes.get(e.from), self.nodes.get(e.to)) else {
                anyhow::bail!("invalid_graph_reference")
            };
            ensure!(
                (1..=3).contains(&e.evidence.len())
                    && e.evidence.iter().all(valid_site)
                    && seen.insert(e),
                "invalid_graph_evidence"
            );
            linked.extend([e.from, e.to]);
            let first = &e.evidence[0];
            ensure!(
                a.point.site.as_ref().is_some_and(|s| s.path == first.path)
                    && e.evidence.iter().all(|s| s.byte_start.is_some()),
                "invalid_graph_origin"
            );
            let valid = match (a.point.kind, e.kind, b.point.kind) {
                (Kind::Function, Relation::Calls, Kind::Function) => {
                    matches!(e.evidence.len(), 2 | 3)
                        && e.evidence.last() == b.point.site.as_ref()
                        && e.evidence[1].path == first.path
                }
                (Kind::Function, Relation::Calls, Kind::Api) => {
                    e.evidence.len() == 1
                        && b.point.site.as_ref().is_some_and(|s| s.path == first.path)
                }
                (Kind::Function, Relation::Reads, Kind::Setting) => {
                    e.evidence.len() == 3
                        && e.evidence[1].path == first.path
                        && b.point
                            .site
                            .as_ref()
                            .is_some_and(|s| s.path == e.evidence[2].path)
                        && values.contains(&(e.to, &e.evidence[2]))
                }
                (Kind::Setting | Kind::Function, Relation::Specifies, Kind::Scheme) => {
                    e.evidence.len() == 1
                }
                (Kind::Api, Relation::Imports, Kind::Library) => {
                    e.evidence.len() == 1
                        && a.point.site.as_ref() == Some(first)
                        && api_library(&a.point.label) == Some(&b.point.label)
                }
                _ => false,
            };
            ensure!(valid, "invalid_graph_relationship");
        }
        ensure!(
            linked.len() == self.nodes.len()
                && self
                    .stops
                    .iter()
                    .all(|s| s.site.as_ref().is_none_or(valid_site)),
            "invalid_graph_reference"
        );
        Ok(())
    }
    pub fn bytes(&self) -> Result<Vec<u8>> {
        let data = serde_json::to_vec(self)?;
        ensure!(data.len() <= JSON_LIMIT, "graph_resource_limit");
        Ok(data)
    }

    pub fn read(path: &Path, input: &SavedEvidence) -> Result<Self> {
        let (bytes, _) = bounded::read(path, JSON_LIMIT)?;
        let mut doc: Self = serde_json::from_value(bounded::parse(&bytes, JSON_LIMIT)?)
            .map_err(|_| anyhow::anyhow!("invalid_graph_input"))?;
        doc.validate()?;
        super::snippets::validate(doc.snippet_sites(), &doc.snippets)?;
        ensure!(
            doc.inventory_sha256 == input.input().sha256,
            "graph_input_mismatch"
        );
        let native = uses::inventory(input)?;
        doc.validate_bindings(&native)?;
        doc.unmatched = unmatched(&native, &doc.bindings);
        Ok(doc)
    }
    /// These locations are not observations, graph edges or saved evidence.
    pub fn with_review_sites(
        mut self,
        sites: impl Iterator<Item = (String, Site)>,
        limited: bool,
    ) -> Self {
        let mut sites: Vec<_> = sites
            .filter(|(label, site)| super::review_scheme(label) && valid_site(site))
            .take(MAX_HINTS + 1)
            .collect();
        self.review_limited = limited || sites.len() > MAX_HINTS;
        sites.truncate(MAX_HINTS);
        self.review = Some(sites);
        self
    }

    pub fn scheme_labels(&self) -> impl Iterator<Item = &str> {
        self.nodes
            .iter()
            .filter(|n| n.point.kind == Kind::Scheme)
            .map(|n| n.point.label.as_str())
            .chain(
                self.unmatched
                    .iter()
                    .take(MAX_HINTS)
                    .filter_map(|h| h["algorithm"].as_str()),
            )
            .chain(self.review.iter().flatten().map(|(name, _)| name.as_str()))
    }

    pub fn inventory_hints(&self) -> Value {
        let items = &self.unmatched[..self.unmatched.len().min(MAX_HINTS)];
        let tests: BTreeSet<_> = self
            .edges
            .iter()
            .map(|e| e.evidence[0].path.as_str())
            .chain(items.iter().filter_map(|h| h["site"]["path"].as_str()))
            .chain(self.review.iter().flatten().map(|(_, s)| s.path.as_str()))
            .filter(|path| crate::file_selection::is_test_path(Path::new(path)))
            .collect();
        serde_json::json!({"items":items,"limited":self.unmatched.len()>MAX_HINTS,
            "excerpts": self.excerpts, "tests":tests, "review":self.review, "reviewLimited":self.review_limited})
    }
}

impl Document {
    /// Attach only a freshly validated use projection. Match the declared
    /// caller to a unique function, never jump across a declared edit site.
    pub(crate) fn attach(&mut self, result: &Value) -> Result<()> {
        use serde_json::json;
        let basis = &result["basis"];
        ensure!(
            basis["input"]["sha256"] == self.inventory_sha256,
            "graph_input_mismatch"
        );
        let mut locations = BTreeMap::new();
        for loc in result["locations"]
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("invalid_use_locations"))?
        {
            locations.insert(loc["id"].as_str().unwrap_or_default(), loc);
        }
        let mut owners: BTreeMap<(&str, usize), BTreeMap<usize, Site>> = BTreeMap::new();
        for n in &self.nodes {
            if let (Kind::Function, Some(s)) = (n.point.kind, &n.point.site) {
                owners
                    .entry((&s.path, s.line))
                    .or_default()
                    .insert(n.id, s.clone());
            }
        }
        for e in &self.edges {
            if e.kind == Relation::Calls {
                let s = &e.evidence[0];
                owners
                    .entry((&s.path, s.line))
                    .or_default()
                    .insert(e.from, s.clone());
            }
        }
        // A declaration only supplies a line, not a column. An unresolved
        // call on that line may belong to a different, unindexed function.
        for site in self.stops.iter().filter_map(|s| s.site.as_ref()) {
            owners.remove(&(site.path.as_str(), site.line));
        }
        let records: Vec<_> = result["sources"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|r| r["group"] == "records" && r["assertion"]["kind"] == "usage")
            .map(|r| {
                json!({
                    "id": r["id"], "use": r["use"], "value": r["assertion"]["value"],
                    "status": r["status"], "source": r["source"], "reference": r["reference"]
                })
            })
            .collect();
        // Keep this projection closed over usage records. Other kinds
        // remain available in the full use assessment.
        let usage_ids: BTreeSet<_> = records
            .iter()
            .filter_map(|r| Some((r["use"].as_str()?, r["id"].as_str()?)))
            .collect();
        let mut uses = vec![];
        let mut declared = BTreeSet::new();
        let mut extra = vec![];
        let mut stops = BTreeSet::new();
        for u in result["uses"]
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("invalid_graph_uses"))?
        {
            let id = u["id"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("invalid_use_id"))?;
            let node = self.nodes.len() + extra.len();
            ensure!(node < MAX_ITEMS, "graph_resource_limit");
            extra.push(Node {
                id: node,
                point: Point {
                    kind: Kind::Use,
                    label: id.into(),
                    site: None,
                },
            });
            let mut links = vec![];
            for link in u["links"].as_array().into_iter().flatten() {
                let location =
                    |key: &str| link[key].as_str().and_then(|k| locations.get(k).copied());
                let caller = location("caller");
                let key = caller
                    .and_then(|loc| Some((loc["path"].as_str()?, loc["line"].as_u64()? as usize)));
                let matched = key
                    .and_then(|k| owners.get(&k))
                    .filter(|m| m.len() == 1)
                    .and_then(|m| m.first_key_value());
                if let Some((&to, site)) = matched {
                    declared.insert(Edge {
                        from: node,
                        to,
                        kind: Relation::Declared,
                        evidence: vec![site.clone()],
                    });
                } else {
                    stops.insert(Stop {
                        site: key.map(|(path, line)| Site {
                            path: path.into(),
                            line,
                            column: 1,
                            byte_start: None,
                        }),
                        reason: Reason::Unbound,
                    });
                }
                links.push(json!({"caller":caller,"site":location("site"),"evidence":link["evidence"],"target":matched.map(|(id,_)|id)}));
            }
            let record_ids: Vec<_> = u["record_ids"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .filter(|record| usage_ids.contains(&(id, *record)))
                .collect();
            uses.push(json!({"id":id,"node":node,"operation":u["operation"],"role":u["role"],"scope":u["scope"],"peer":u["peer"],"confirmation":u["confirmation"],"record_ids":record_ids,"links":links}));
        }
        ensure!(
            self.edges.len() + declared.len() <= MAX_ITEMS
                && self.stops.len() + stops.len() <= MAX_ITEMS,
            "graph_resource_limit"
        );
        self.nodes.extend(extra);
        self.edges.extend(declared);
        self.stops.extend(stops);
        self.assessment = Some(
            json!({"records":records,"uses":uses,"scopes":result["scopes"],"as_of":basis["as_of"],"uses_sha256":basis["uses_sha256"],"evidence":result["evidence"]}),
        );
        if !self.snippets.is_empty() {
            let mut snippets = std::mem::take(&mut self.snippets);
            let budget = JSON_LIMIT.saturating_sub(self.bytes()?.len() + 32);
            super::snippets::trim(&mut snippets, budget)?;
            self.snippets = snippets;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_api_call_can_own_a_shared_selector_site() {
        let site = serde_json::json!({"path":"work.go","line":4,"column":2,"byte_start":50});
        let point = |id, kind, label| serde_json::json!({"id":id,"point":{"kind":kind,"label":label,"site":matches!(kind,"function"|"api").then_some(&site)}});
        let edge =
            |from, to, kind| serde_json::json!({"from":from,"to":to,"kind":kind,"evidence":[site]});
        let mut doc:Document=serde_json::from_value(serde_json::json!({
            "format":FORMAT,"version":1,"inventory_sha256":"0".repeat(64),"scope":{},"coverage":{},
            "nodes":[point(0,"function","run"),point(1,"api","sha256.New"),point(2,"scheme","SHA256"),point(3,"library","crypto/sha256")],
            "edges":[edge(0,2,"specifies"),edge(0,1,"calls"),edge(1,3,"imports")],
            "bindings":[{"site":site,"observation":"obs","findings":["hit"]}],"stops":[],"truncated":false
        })).unwrap();
        assert_eq!(doc.finding_edges().get("hit"), Some(&1));
        doc.validate().unwrap();
        doc.nodes
            .push(serde_json::from_value(point(4, "api", "sha256.Sum256")).unwrap());
        doc.edges
            .push(serde_json::from_value(edge(0, 4, "calls")).unwrap());
        doc.validate().unwrap();
        assert!(doc.finding_edges().is_empty());
    }
}
