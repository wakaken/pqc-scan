//! Optional, scan-local collection. Only inspect snapshots handed to the
//! detector. Never reopen a path, or charge graph work to detection budgets.
mod c_syntax;
mod languages;
mod parse;
use pqc_scan_core::{
    crypto_graph::{Builder, Graph, Kind, Point, Reason, Relation, Site},
    Detection, Detector, DetectorOutcome, DetectorStatus, RepositoryContext, ScannableFile,
};
use pqc_scan_rules::RuleSet;
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    path::{Component, Path, PathBuf},
    sync::Mutex,
};

const MAX_FILES: usize = 512;
const MAX_FACTS: usize = 128;
const MAX_PATH: usize = 512;

#[derive(Default)]
struct Module {
    // Scope is present only for same-directory package/type references.
    scope: Option<String>,
    class: Option<String>,
    java_package: Option<String>,
    php_namespace: bool,
    jwt_changed: bool,
    js_dependencies: BTreeSet<String>,
    // These facts never leave the scan. PHP checks all files in the same
    // namespace before considering the language's global function fallback.
    php_scope: Option<String>,
    php_overrides: BTreeSet<&'static str>,
    php_fallback: BTreeSet<Site>,
    compatibility_headers: BTreeSet<Site>,
    forwards_evp: bool,
    evp_next: Option<String>,
    header_guard: Option<String>,
    conditional_calls: BTreeSet<Site>,
    // Quoted sibling header and its location in the calling file.
    evp_via: Option<(String, Site)>,
    declaration_gap: Option<Reason>,
    public_type: bool,
    public_members: BTreeSet<String>,
    // An unchanged single String parameter passed straight to a JCA factory.
    java_forward: BTreeSet<Point>,
    java_methods: BTreeMap<String, Option<(usize, Point)>>,
    arguments: BTreeMap<Site, (String, Site)>,
    review: Vec<(String, Site)>,
    comparisons: Vec<(String, Site, Site)>,
    review_limited: bool,
    privacy_checked: bool,
    masks: Vec<std::ops::Range<usize>>,
    protected: Option<String>,
    exports: BTreeMap<String, Export>,
    calls: Vec<Call>,
    stops: Vec<(Site, Reason)>,
    overflow: Option<Site>,
}
// Names may justify investigating a failed dispatch. They never establish
// a dependency. Successful calls of any name can participate in reverse walks.
fn candidate_name(name: &str) -> bool {
    let member = name.rsplit(['.', ':']).next().unwrap_or(name);
    let lower = member.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "sign"
            | "verify"
            | "encrypt"
            | "decrypt"
            | "signing"
            | "sign_pss"
            | "verify_pss"
            | "sign_data"
            | "verify_data"
    ) || [
        "signToken",
        "verifyToken",
        "SignData",
        "VerifyData",
        "openssl_sign",
        "openssl_verify",
        "EVP_PKEY_sign",
        "EVP_PKEY_verify",
        "EVP_DigestSign",
        "EVP_DigestVerify",
        "SignPSS",
        "VerifyPSS",
        "SignPKCS1v15",
        "VerifyPKCS1v15",
    ]
    .iter()
    .any(|prefix| member.starts_with(prefix))
        || matches!(
            name,
            "jwt.encode"
                | "jwt.decode"
                | "JWT.encode"
                | "JWT.decode"
                | "Header::new"
                | "Validation::new"
        )
        || !matches!(
            name,
            "hash"
                | "hash_file"
                | "hash_init"
                | "hash_update"
                | "hash_final"
                | "HMAC"
                | "SHA1"
                | "SHA224"
                | "SHA256"
                | "SHA384"
                | "SHA512"
        ) && pqc_scan_core::crypto_graph::api_library(name).is_some()
}

fn python_package(method: &str) -> Option<&'static str> {
    match method {
        "jwt.encode" | "jwt.decode" => Some("jwt"),
        "hmac.new" | "hmac.digest" => Some("hmac"),
        "AES.new" | "RSA.generate" | "RSA.import_key" => Some("Crypto"),
        "rsa.generate_private_key" | "ec.generate_private_key" => Some("cryptography"),
        x if x.starts_with("hashlib.") => Some("hashlib"),
        _ => None,
    }
}

impl Module {
    fn record_call(&mut self, call: Call) {
        if self.calls.len() + self.stops.len() < MAX_FACTS {
            self.calls.push(call);
            return;
        }
        // Preserve the first omitted location even if a late API displaces
        // a potential caller. The retained budget never grows.
        let omitted = if matches!(call.target, Target::Api { .. }) {
            if let Some((site, _)) = self.stops.pop() {
                self.calls.push(call);
                site
            } else if let Some(slot) = self
                .calls
                .iter_mut()
                .rev()
                .find(|c| !matches!(c.target, Target::Api { .. }))
            {
                std::mem::replace(slot, call).at
            } else {
                call.at
            }
        } else {
            call.at
        };
        self.overflow.get_or_insert(omitted);
    }

    fn record_stop(&mut self, at: Site, reason: Reason) {
        if self.calls.len() + self.stops.len() < MAX_FACTS {
            self.stops.push((at, reason));
        } else {
            self.overflow.get_or_insert(at);
        }
    }
}

enum Export {
    Function(Point),
    Constant(Point, String, Site),
    Duplicate,
}
struct Reference {
    source: String,
    name: String,
    import: Site,
}
struct Call {
    owner: Point,
    at: Site,
    target: Target,
    java_arity: Option<usize>,
}
enum Target {
    Direct(Reference),
    Local(Point),
    AmbiguousLocal(String),
    Api {
        method: &'static str,
        import: Site,
        scheme: Scheme,
    },
}
type LocalOptions = (Point, Site, Vec<(String, Site)>);
enum Scheme {
    // A context consumer does not make another algorithm selection.
    ContextOnly,
    Literal(Vec<(String, Site)>),
    Imported(Reference, Site),
    Local(Box<LocalOptions>),
    Unknown,
}

#[derive(Default)]
struct Collection {
    files: BTreeMap<String, Result<Module, Reason>>,
    // Lexically stable within each tier, independent of worker arrival order.
    priority: BTreeSet<(bool, String)>,
    limited: bool,
}
pub struct GraphCollector {
    root: PathBuf,
    collection: Mutex<Collection>,
}

impl GraphCollector {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.into(),
            collection: Mutex::default(),
        }
    }
    pub fn finish(self) -> anyhow::Result<Graph> {
        let collection = self
            .collection
            .into_inner()
            .map_err(|_| anyhow::anyhow!("graph_collection_failed"))?;
        Ok(collection.build())
    }
    /// Keep the saved graph and scan-only review context separate.
    pub fn finish_document(
        self,
        native: &pqc_scan_core::NativeScan,
        digest: &str,
    ) -> anyhow::Result<pqc_scan_core::crypto_graph::Document> {
        let collection = self
            .collection
            .into_inner()
            .map_err(|_| anyhow::anyhow!("graph_collection_failed"))?;
        let graph = collection.build();
        let reviewed = collection
            .files
            .values()
            .filter_map(|m| m.as_ref().ok())
            .filter(|m| m.privacy_checked);
        let limited = reviewed.clone().any(|m| m.review_limited);
        let doc = pqc_scan_core::crypto_graph::Document::new(graph, native, digest)?
            .with_review_sites(
                reviewed.clone().flat_map(|m| m.review.iter().cloned()),
                limited,
            )
            .with_setter_comparisons(reviewed.flat_map(|m| m.comparisons.iter()));
        let sources = collection
            .files
            .into_iter()
            .filter_map(|(path, module)| Some((path, module.ok()?.protected?)));
        doc.with_sources(sources)
    }
    fn observe(&self, file: &ScannableFile, rules: &RuleSet) -> anyhow::Result<()> {
        if !matches!(
            file.ext(),
            Some(
                "ts" | "tsx"
                    | "js"
                    | "mts"
                    | "mjs"
                    | "java"
                    | "go"
                    | "py"
                    | "rs"
                    | "rb"
                    | "php"
                    | "phtml"
                    | "cs"
                    | "c"
                    | "h"
                    | "C"
                    | "cc"
                    | "cpp"
                    | "cxx"
                    | "hh"
                    | "hpp"
                    | "hxx"
            )
        ) {
            return Ok(());
        }
        let path = file.as_relative_path(&self.root);
        let valid = !path.is_empty()
            && path.len() <= MAX_PATH
            && !path.contains(['\\', ':'])
            && !path.chars().any(char::is_control)
            && path.split('/').all(|p| !matches!(p, "" | "." | ".."))
            && file.path.to_str().is_some();
        let mut c = self
            .collection
            .lock()
            .map_err(|_| anyhow::anyhow!("graph_collection_failed"))?;
        if !valid {
            c.limited = true;
            return Ok(());
        }
        // This hint chooses what to retain, never what to link. Even a
        // matching comment needs full syntax and binding checks afterwards.
        let candidate = file.text.as_deref().is_some_and(|src| {
            file.bytes.len() <= 64 * 1024
                && [
                    ".getInstance",
                    "jsonwebtoken",
                    "crypto/rsa",
                    "EVP_",
                    "openssl_sign",
                    "openssl_verify",
                    "jwt",
                    "JWT",
                    "SignData",
                    "crypto.subtle.",
                    "node:crypto",
                    "crypto/sha",
                    "crypto/ed25519",
                    "/sha3",
                    "hashlib",
                    "OpenSSL::",
                    "hash_hmac",
                    "sodium_crypto_sign",
                    "Security.Cryptography",
                    "SecurityUtils.",
                    "sha2::",
                    "VerifyData",
                ]
                .iter()
                .any(|token| src.contains(token))
        });
        let rank = (!candidate, path.clone());
        if c.files.len() >= MAX_FILES {
            c.limited = true;
            if c.priority.last().is_some_and(|last| last <= &rank) {
                return Ok(());
            }
            if let Some((_, old)) = c.priority.pop_last() {
                c.files.remove(&old);
            }
        }
        c.priority.insert(rank);
        let module = parse::module(&path, file, rules);
        c.files.insert(path, module);
        Ok(())
    }
}

impl Detector for GraphCollector {
    fn name(&self) -> &'static str {
        "crypto_graph"
    }
    fn detect(&self, file: &ScannableFile, rules: &RuleSet) -> anyhow::Result<Vec<Detection>> {
        self.observe(file, rules)?;
        Ok(vec![])
    }
    fn observe_protected_source(
        &self,
        relative: &str,
        source: &pqc_scan_core::pipeline::ProtectedSource<'_>,
    ) {
        let Ok(mut collection) = self.collection.lock() else {
            return;
        };
        let Some(Ok(module)) = collection.files.get_mut(relative) else {
            return;
        };
        module
            .review
            .retain(|(_, site)| source.allows_review_line(site.line));
        module.privacy_checked = true;
        module.comparisons.retain(|(_, site, api)| {
            source.allows_review_line(site.line) && source.allows_review_line(api.line)
        });
        module.protected = source
            .masked_text(&std::mem::take(&mut module.masks))
            .filter(|s| s.len() <= 128 * 1024);
    }
    fn detect_in_repository(
        &self,
        file: &ScannableFile,
        rules: &RuleSet,
        _: Option<&RepositoryContext>,
        _: bool,
    ) -> anyhow::Result<DetectorOutcome> {
        // This observer must never upgrade or downgrade legacy coverage.
        self.observe(file, rules)?;
        Ok(DetectorOutcome::new(vec![], DetectorStatus::NotApplicable))
    }
}

fn named(kind: Kind, label: &str) -> Point {
    Point {
        kind,
        label: label.to_owned(),
        site: None,
    }
}

type Scopes<'a> = BTreeMap<&'a str, BTreeMap<String, Result<&'a Export, Reason>>>;

impl Collection {
    fn resolve<'a>(&'a self, r: &Reference, scopes: &Scopes<'a>) -> Result<&'a Export, Reason> {
        if let Some(package) = r
            .source
            .strip_prefix("java:")
            .filter(|_| r.import.path.ends_with(".java"))
        {
            if self.limited {
                return Err(Reason::Limit);
            }
            return *scopes
                .get(package)
                .and_then(|s| s.get(&r.name))
                .ok_or(Reason::Unavailable)?;
        }
        if r.source.is_empty() {
            if self.limited {
                return Err(Reason::Limit);
            }
            let scope = self
                .files
                .get(&r.import.path)
                .and_then(|v| v.as_ref().ok())
                .and_then(|m| m.scope.as_ref())
                .ok_or(Reason::Unavailable)?;
            return *scopes
                .get(scope.as_str())
                .and_then(|items| items.get(&r.name))
                .ok_or(Reason::Unavailable)?;
        }
        let m = self.relative_module(&r.import.path, &r.source)?;
        match m.exports.get(&r.name) {
            Some(Export::Duplicate) => Err(Reason::Ambiguous),
            Some(item) => Ok(item),
            None => Err(Reason::Unavailable),
        }
    }

    fn relative_path(origin: &str, source: &str) -> Result<PathBuf, Reason> {
        let mut path = Path::new(origin)
            .parent()
            .ok_or(Reason::Unavailable)?
            .to_owned();
        if source.contains(['\\', '?', '#', ':']) {
            return Err(Reason::Unsupported);
        }
        for part in Path::new(source).components() {
            match part {
                Component::CurDir => {}
                Component::Normal(s) => path.push(s),
                Component::ParentDir if path.pop() => {}
                _ => return Err(Reason::Unavailable),
            }
        }
        Ok(path)
    }

    fn relative_module(&self, origin: &str, source: &str) -> Result<&Module, Reason> {
        let path = Self::relative_path(origin, source)?;
        let key = path.to_str().ok_or(Reason::Unavailable)?;
        let module = if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            let from = origin.rsplit('.').next().unwrap_or_default();
            if !languages::compatible(from, ext) {
                return Err(Reason::Unsupported);
            }
            self.files.get(key)
        } else {
            if self.limited {
                return Err(Reason::Limit);
            }
            if !languages::compatible(origin.rsplit('.').next().unwrap_or_default(), "js") {
                return Err(Reason::Unsupported);
            }
            let mut candidates = ["js", "ts", "mjs", "mts", "tsx"]
                .into_iter()
                .filter_map(|ext| self.files.get(&format!("{key}.{ext}")));
            let first = candidates.next();
            if candidates.next().is_some() {
                return Err(Reason::Ambiguous);
            }
            first
        };
        module.ok_or(Reason::Unavailable)?.as_ref().map_err(|r| *r)
    }

    // A relative side-effect import can change the shared namespace for
    // sibling modules, too. Consider every selected candidate of an ambiguous
    // import for this veto only. Never use it to establish a dependency.
    fn changed_jwt_modules(&self) -> BTreeSet<&str> {
        let mut neighbours: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        let mut queue = VecDeque::new();
        for (path, m) in &self.files {
            let Ok(m) = m else { continue };
            if m.jwt_changed {
                queue.push_back(path.as_str());
            }
            for source in &m.js_dependencies {
                let Ok(relative) = Self::relative_path(path, source) else {
                    continue;
                };
                let mut link = |name: &Path| {
                    if let Some((file, _)) = name.to_str().and_then(|s| self.files.get_key_value(s))
                    {
                        neighbours.entry(file).or_default().push(path);
                        neighbours.entry(path).or_default().push(file);
                    }
                };
                if relative.extension().is_some() {
                    link(&relative);
                } else if relative.file_name().is_some() {
                    for ext in ["js", "ts", "tsx", "mjs", "mts", "jsx", "cjs", "cts"] {
                        link(&relative.with_extension(ext));
                    }
                }
            }
        }
        let mut changed = BTreeSet::new();
        while let Some(path) = queue.pop_front() {
            if changed.insert(path) {
                if let Some(adjacent) = neighbours.get(path) {
                    queue.extend(adjacent.iter().copied());
                }
            }
        }
        changed
    }

    fn scopes(&self) -> Scopes<'_> {
        let mut scopes = Scopes::new();
        let mut types = BTreeMap::new();
        for m in self.files.values().flatten() {
            if let (Some(package), Some(class)) = (&m.java_package, &m.class) {
                *types.entry((package, class)).or_insert(0usize) += 1;
            }
        }
        for m in self.files.values().filter_map(|r| r.as_ref().ok()) {
            let Some(scope) = &m.scope else { continue };
            let keys = std::iter::once(scope.as_str()).chain(m.java_package.as_deref());
            for key in keys {
                let items = scopes.entry(key).or_default();
                for (name, item) in &m.exports {
                    if m.java_package.as_deref() == Some(key)
                        && (!m.public_type || !m.public_members.contains(name))
                    {
                        continue;
                    }
                    let key = m
                        .class
                        .as_ref()
                        .map_or_else(|| name.clone(), |class| format!("{class}.{name}"));
                    let duplicate = m
                        .java_package
                        .as_ref()
                        .zip(m.class.as_ref())
                        .is_some_and(|ty| types.get(&ty).copied().unwrap_or(0) > 1);
                    let result = if duplicate || matches!(item, Export::Duplicate) {
                        Err(Reason::Ambiguous)
                    } else {
                        Ok(item)
                    };
                    items
                        .entry(key)
                        .and_modify(|v| *v = Err(Reason::Ambiguous))
                        .or_insert(result);
                }
            }
        }
        scopes
    }

    // Follow at most four unambiguous sibling headers in the captured set.
    fn provides_evp(&self, caller: &str, first: &str) -> Result<(), Reason> {
        let mut next = first;
        let mut guards = BTreeSet::new();
        let mut headers = BTreeSet::new();
        if let Some(Ok(m)) = self.files.get(caller) {
            if let Some(name) = &m.header_guard {
                guards.insert(name);
            }
        }
        for _ in 0..4 {
            if !headers.insert(next) {
                return Err(Reason::Ambiguous);
            }
            let path = Path::new(caller).with_file_name(next);
            let module = path
                .to_str()
                .and_then(|p| self.files.get(p))
                .ok_or(if self.limited {
                    Reason::Limit
                } else {
                    Reason::Unavailable
                })?
                .as_ref()
                .map_err(|r| *r)?;
            if module
                .header_guard
                .as_ref()
                .is_some_and(|g| !guards.insert(g))
            {
                return Err(Reason::Ambiguous);
            }
            if module.forwards_evp {
                return Ok(());
            }
            next = module.evp_next.as_deref().ok_or(Reason::Unavailable)?;
        }
        Err(Reason::Limit)
    }

    fn build(&self) -> Graph {
        let changed_jwt = self.changed_jwt_modules();
        let mut php_overrides = BTreeSet::new();
        let mut php_incomplete = self.limited;
        for (path, file) in &self.files {
            if !matches!(path.rsplit_once('.'), Some((_, "php" | "phtml"))) {
                continue;
            }
            match file {
                Ok(m) => {
                    for &api in &m.php_overrides {
                        php_overrides.insert((m.php_scope.as_deref(), api));
                    }
                }
                Err(_) => php_incomplete = true,
            }
        }
        let scopes = self.scopes();
        let mut graph = Builder::default();
        if self.limited {
            graph.stop(None, Reason::Limit)
        }
        let mut callers: BTreeMap<Point, Vec<(&Call, Vec<Site>)>> = BTreeMap::new();
        let mut queue = VecDeque::new();
        let forwarded: BTreeSet<_> = self
            .files
            .values()
            .filter_map(|r| r.as_ref().ok())
            .flat_map(|m| m.java_forward.iter())
            .collect();
        let mut unresolved = vec![];
        let mut ambiguous_local = vec![];
        for (path, module) in &self.files {
            let m = match module {
                Ok(m) => m,
                Err(reason) => {
                    graph.stop(
                        Some(Site {
                            path: path.clone(),
                            line: 1,
                            column: 1,
                            byte_start: None,
                        }),
                        *reason,
                    );
                    continue;
                }
            };
            if let Some(reason) = m.declaration_gap {
                graph.stop(
                    Some(Site {
                        path: path.clone(),
                        line: 1,
                        column: 1,
                        byte_start: None,
                    }),
                    reason,
                );
            }
            if let Some(at) = &m.overflow {
                graph.stop(Some(at.clone()), Reason::Limit);
            }
            for (site, reason) in &m.stops {
                graph.stop(Some(site.clone()), *reason)
            }
            for call in &m.calls {
                let mut proof = vec![call.at.clone()];
                let target = match &call.target {
                    Target::Api {
                        method,
                        import,
                        scheme,
                    } => {
                        if matches!(*method, "jwt.sign" | "jwt.verify")
                            && changed_jwt.contains(path.as_str())
                        {
                            graph.stop(Some(call.at.clone()), Reason::Ambiguous);
                            continue;
                        }
                        if let Some((header, site)) =
                            m.evp_via.as_ref().filter(|(_, site)| site == import)
                        {
                            if let Err(reason) = self.provides_evp(&site.path, header) {
                                graph.stop(Some(call.at.clone()), reason);
                                continue;
                            }
                        }
                        if let Some(package) = python_package(method) {
                            let parent = Path::new(path).parent().unwrap_or(Path::new(""));
                            if self.limited
                                || [Path::new(""), parent].iter().any(|dir| {
                                    let Some(prefix) =
                                        dir.join(package).to_str().map(str::to_owned)
                                    else {
                                        return true;
                                    };
                                    let folder = format!("{prefix}/");
                                    self.files.contains_key(&format!("{prefix}.py"))
                                        || self
                                            .files
                                            .range(folder.clone()..)
                                            .next()
                                            .is_some_and(|(path, _)| path.starts_with(&folder))
                                })
                            {
                                graph.stop(
                                    Some(call.at.clone()),
                                    if self.limited {
                                        Reason::Limit
                                    } else {
                                        Reason::Ambiguous
                                    },
                                );
                                continue;
                            }
                        }
                        let fallback = m.php_fallback.contains(&call.at);
                        if fallback
                            && (php_incomplete
                                || php_overrides.contains(&(None, *method))
                                || php_overrides.contains(&(m.php_scope.as_deref(), *method)))
                        {
                            graph.stop(Some(call.at.clone()), Reason::Ambiguous);
                            continue;
                        }
                        let mut api = named(Kind::Api, method);
                        api.site = Some(import.clone());
                        if fallback || m.conditional_calls.contains(&call.at) {
                            // A possible namespace fallback or inactive build branch
                            // is not a seed for imports, selectors or reverse callers.
                            graph.candidate_call(call.owner.clone(), api, call.at.clone());
                            continue;
                        }
                        graph.connect(call.owner.clone(), api.clone(), Relation::Calls, proof);
                        // A compatibility header witnesses the API spelling but
                        // does not establish a dependency on OpenSSL itself.
                        if !m.compatibility_headers.contains(import) {
                            graph.connect(
                                api,
                                named(
                                    Kind::Library,
                                    pqc_scan_core::crypto_graph::api_library(method)
                                        .expect("registered graph API"),
                                ),
                                Relation::Imports,
                                vec![import.clone()],
                            );
                        }
                        self.scheme(&mut graph, call, scheme, &scopes);
                        queue.push_back(call.owner.clone());
                        continue;
                    }
                    Target::Local(point) => point,
                    Target::AmbiguousLocal(name) => {
                        ambiguous_local.push((&call.at, name));
                        continue;
                    }
                    Target::Direct(r) => match self.resolve(r, &scopes) {
                        Ok(Export::Function(point)) => {
                            if let Some(actual) = call.java_arity {
                                let declaration = point
                                    .site
                                    .as_ref()
                                    .and_then(|site| self.files.get(&site.path))
                                    .and_then(|file| file.as_ref().ok())
                                    .and_then(|file| file.java_methods.get(&point.label))
                                    .and_then(Option::as_ref);
                                if !matches!(declaration, Some((arity, p)) if *arity == actual && p == point)
                                {
                                    unresolved.push((call, r, Reason::Ambiguous));
                                    continue;
                                }
                            }
                            proof.push(r.import.clone());
                            point
                        }
                        other => {
                            unresolved.push((call, r, other.err().unwrap_or(Reason::Unsupported)));
                            continue;
                        }
                    },
                };
                if forwarded.contains(target) {
                    if let Some((value, site)) = m.arguments.get(&call.at) {
                        graph.connect(
                            call.owner.clone(),
                            named(Kind::Scheme, value),
                            Relation::Specifies,
                            vec![site.clone()],
                        );
                    }
                }
                if let Some(site) = &target.site {
                    proof.push(site.clone())
                }
                callers
                    .entry(target.clone())
                    .or_default()
                    .push((call, proof));
            }
        }
        // Keep only direct-call components that actually reach a supported API.
        let mut visited = BTreeSet::new();
        while let Some(target) = queue.pop_front() {
            if !visited.insert(target.clone()) {
                continue;
            }
            for (call, proof) in callers.remove(&target).unwrap_or_default() {
                graph.connect(call.owner.clone(), target.clone(), Relation::Calls, proof);
                queue.push_back(call.owner.clone());
            }
        }
        // Compare failed direct references against the actual API-connected
        // components. Do not turn ordinary library calls into crypto warnings.
        let functions: BTreeSet<_> = visited.iter().map(|p| p.label.as_str()).collect();
        let local_functions: BTreeSet<_> = visited
            .iter()
            .filter_map(|p| Some((&p.site.as_ref()?.path, &p.label)))
            .collect();
        for (site, name) in ambiguous_local {
            if candidate_name(name) || local_functions.contains(&(&site.path, name)) {
                graph.stop(Some(site.clone()), Reason::Ambiguous);
            }
        }
        for (call, r, reason) in unresolved {
            let member = r.name.rsplit('.').next().unwrap_or_default();
            if candidate_name(&r.name) || functions.contains(member) {
                graph.stop(Some(call.at.clone()), reason);
            }
        }
        graph.finish()
    }

    fn scheme(&self, g: &mut Builder, call: &Call, scheme: &Scheme, scopes: &Scopes<'_>) {
        match scheme {
            Scheme::ContextOnly => {}
            Scheme::Unknown => g.stop(Some(call.at.clone()), Reason::Unsupported),
            Scheme::Literal(values) => {
                for (name, site) in values {
                    g.connect(
                        call.owner.clone(),
                        named(Kind::Scheme, name),
                        Relation::Specifies,
                        vec![site.clone()],
                    );
                }
            }
            Scheme::Local(value) => {
                let (setting, at, choices) = value.as_ref();
                // A single reference can expose several allowed algorithms.
                // Keep one read, anchored at the first literal, and each specification.
                if let (Some(decl), Some((_, value))) = (&setting.site, choices.first()) {
                    for (name, site) in choices {
                        g.connect(
                            setting.clone(),
                            named(Kind::Scheme, name),
                            Relation::Specifies,
                            vec![site.clone()],
                        );
                    }
                    g.connect(
                        call.owner.clone(),
                        setting.clone(),
                        Relation::Reads,
                        vec![at.clone(), decl.clone(), value.clone()],
                    );
                }
            }
            Scheme::Imported(r, at) => match self.resolve(r, scopes) {
                Ok(Export::Constant(setting, name, value)) => {
                    g.connect(
                        setting.clone(),
                        named(Kind::Scheme, name),
                        Relation::Specifies,
                        vec![value.clone()],
                    );
                    g.connect(
                        call.owner.clone(),
                        setting.clone(),
                        Relation::Reads,
                        vec![at.clone(), r.import.clone(), value.clone()],
                    );
                }
                // Anchor the unresolved selector at the exact API call so two
                // calls on a single line cannot share a warning.
                other => g.stop(
                    Some(call.at.clone()),
                    other.err().unwrap_or(Reason::Unsupported),
                ),
            },
        }
    }
}
