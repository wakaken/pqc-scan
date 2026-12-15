//! Bounded C# API identities and operations; all captured facts remain references.
mod names;
mod values;
use super::SourceRules;
use super::{builtin, context::Context, Facts, PartialCause};
use names::{in_error, Names};
use tree_sitter::Node;
use values::Values;
const API: &str = "CSHARP_CRYPTO_API";
const PQC: &str = "CSHARP_PQC_API";
const REFERENCE: &str = "CSHARP_CRYPTO_REFERENCE";
#[derive(Clone, Copy, Debug)]
enum Kind<'k> {
    Classical(&'k str),
    Pqc(&'k str),
    Construction(&'k str),
    Generator(&'k str),
    Engine(&'k str),
    Encap,
    Decap,
    Signer(&'k str),
    OfficialWrapper,
    CommunityWrapper,
    BcTls,
    CertificateChain,
    XmlSignature,
    RsaFormatter,
    RsaDeformatter,
    Configured {
        role: &'k str,
        algorithm: Option<&'k str>,
        rule: &'static str,
        label: Option<&'k str>,
        binding_key: Option<&'k str>,
    },
}
// Context provenance must not change legacy candidate equivalence.
impl PartialEq for Kind<'_> {
    fn eq(&self, other: &Self) -> bool {
        match (*self, *other) {
            (
                Self::Configured {
                    role: a,
                    algorithm: b,
                    rule: c,
                    label: d,
                    ..
                },
                Self::Configured {
                    role: e,
                    algorithm: f,
                    rule: g,
                    label: h,
                    ..
                },
            ) => (a, b, c, d) == (e, f, g, h),
            _ => {
                std::mem::discriminant(self) == std::mem::discriminant(other)
                    && self.family() == other.family()
            }
        }
    }
}
impl Eq for Kind<'_> {}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RsaOrigin {
    Unknown,
    Factory,
    Declaration,
}
#[derive(Clone, Debug)]
struct Key<'k> {
    kind: Kind<'k>,
    algorithm: String,
    rsa_origin: RsaOrigin,
}
impl<'k> Kind<'k> {
    fn semantics(self) -> Self {
        let Self::Configured {
            role, algorithm, ..
        } = self
        else {
            return self;
        };
        let algorithm = algorithm.unwrap_or("");
        match role {
            "classical" => Self::Classical(algorithm),
            "pqc" => Self::Pqc(algorithm),
            "construction" => Self::Construction(algorithm),
            "generator" => Self::Generator(algorithm),
            "engine" => Self::Engine(algorithm),
            "signer" => Self::Signer(algorithm),
            "encap" => Self::Encap,
            "decap" => Self::Decap,
            "official_wrapper" => Self::OfficialWrapper,
            "community_wrapper" => Self::CommunityWrapper,
            "bc_tls" => Self::BcTls,
            "certificate_chain" => Self::CertificateChain,
            "xml_signature" => Self::XmlSignature,
            "rsa_formatter" => Self::RsaFormatter,
            "rsa_deformatter" => Self::RsaDeformatter,
            _ => self,
        }
    }
    fn family(self) -> Option<&'k str> {
        match self {
            Self::Configured { algorithm, .. } => algorithm,
            Self::Classical(a)
            | Self::Pqc(a)
            | Self::Construction(a)
            | Self::Generator(a)
            | Self::Engine(a)
            | Self::Signer(a) => Some(a),
            Self::RsaFormatter
            | Self::RsaDeformatter
            | Self::Encap
            | Self::Decap
            | Self::OfficialWrapper
            | Self::CommunityWrapper
            | Self::BcTls
            | Self::CertificateChain
            | Self::XmlSignature => None,
        }
    }
    fn id(self) -> &'static str {
        if let Self::Configured { rule, .. } = self {
            return rule;
        }
        API
    }
    fn key(self) -> Option<Key<'k>> {
        Some(Key {
            kind: self,
            rsa_origin: RsaOrigin::Unknown,
            algorithm: if matches!(
                self.semantics(),
                Self::CertificateChain | Self::XmlSignature
            ) {
                String::new()
            } else {
                self.family()?.into()
            },
        })
    }
}
fn class_info<'k>(ctx: &'k Context<'_, '_>, name: &str) -> Option<Kind<'k>> {
    {
        let exact = ctx.knowledge_values(&format!("source.csharp.class:{name}"));
        let mut prefix = name;
        let mut binding = exact;
        if binding.is_none() {
            for _ in 0..32 {
                binding = ctx.knowledge_values(&format!("source.csharp.prefix:{prefix}"));
                if binding.is_some() {
                    break;
                }
                let Some((parent, _)) = prefix.rsplit_once('.') else {
                    break;
                };
                prefix = parent;
            }
        }
        let binding = binding?;
        let role = binding.get("role")?.as_str();
        let rule = match binding.get("rule")?.as_str() {
            "CSHARP_CRYPTO_API" => API,
            "CSHARP_PQC_API" => PQC,
            "CSHARP_CRYPTO_REFERENCE" => REFERENCE,
            _ => return None,
        };
        let key = class_key(name, exact, prefix);
        let algorithm = ctx.knowledge_target(&key);
        if algorithm.is_none()
            && !matches!(
                role,
                "official_wrapper"
                    | "community_wrapper"
                    | "bc_tls"
                    | "certificate_chain"
                    | "xml_signature"
            )
        {
            return None;
        }
        Some(Kind::Configured {
            role,
            algorithm,
            rule,
            label: binding.get("label").map(String::as_str),
            binding_key: ctx
                .knowledge
                .as_ref()
                .and_then(|kb| kb.detection("lookup.v1", &key))
                .and_then(class_binding),
        })
    }
}

fn class_binding(r: &pqc_scan_knowledge::Record) -> Option<&str> {
    if let pqc_scan_knowledge::Body::Detection { key, .. } = &r.body {
        Some(key.as_str())
    } else {
        None
    }
}

fn class_key(
    name: &str,
    exact: Option<&std::collections::BTreeMap<String, String>>,
    prefix: &str,
) -> String {
    if exact.is_some() {
        format!("source.csharp.class:{name}")
    } else {
        format!("source.csharp.prefix:{prefix}")
    }
}
fn parameter(ctx: &Context<'_, '_>, name: &str) -> Option<String> {
    {
        ctx.knowledge_target(&format!("source.csharp.parameter:{name}"))
            .map(str::to_owned)
    }
}
fn parameter_family<'k>(ctx: &'k Context<'_, '_>, name: &str) -> Option<&'k str> {
    {
        ctx.knowledge_target(&format!(
            "source.csharp.parameter_family:{}",
            name.rsplit_once('.')?.0
        ))
    }
}
fn compatible(ctx: &Context<'_, '_>, family: &str, selected: &str) -> bool {
    if let Some(kb) = &ctx.knowledge {
        let root = |name: &str| -> Option<String> {
            let pqc_scan_knowledge::Resolution::Known(mut record) = kb.identify("named", name)
            else {
                return None;
            };
            for _ in 0..8 {
                ctx.knowledge_record_ids
                    .borrow_mut()
                    .insert(record.id.clone());
                let pqc_scan_knowledge::Body::Algorithm { family_ref, .. } = &record.body else {
                    return None;
                };
                match family_ref {
                    Some(id) => record = kb.verified_at(id, &kb.manifest().reference_date)?,
                    None => return Some(record.id.clone()),
                }
            }
            None
        };
        return root(family)
            .zip(root(selected))
            .is_some_and(|(a, b)| a == b);
    }
    false
}
fn factory_binding<'k>(
    ctx: &'k Context<'_, '_>,
    kind: Kind<'_>,
    method: &str,
) -> Option<&'k std::collections::BTreeMap<String, String>> {
    let Kind::Configured { role, .. } = kind else {
        return None;
    };
    let family = kind.family().unwrap_or("reference");
    ctx.knowledge_values(&format!("source.csharp.factory:{role}:{family}:{method}"))
        .or_else(|| {
            if role == "pqc" {
                None
            } else {
                ctx.knowledge_values(&format!("source.csharp.factory:{role}:*:{method}"))
            }
        })
        .or_else(|| {
            if role == "construction" {
                ctx.knowledge_values("source.csharp.factory:construction:*:*")
            } else {
                None
            }
        })
}
fn factory_selects_parameter(ctx: &Context<'_, '_>, kind: Kind<'_>, method: &str) -> bool {
    if matches!(kind, Kind::Configured { .. }) {
        return factory_binding(ctx, kind, method)
            .and_then(|v| v.get("selector"))
            .is_some_and(|v| v == "argument0");
    }
    false
}
fn factory_method(ctx: &Context<'_, '_>, kind: Kind<'_>, method: &str) -> bool {
    if matches!(kind, Kind::Configured { .. }) {
        return factory_binding(ctx, kind, method).is_some();
    }
    false
}
fn operation(ctx: &Context<'_, '_>, kind: Kind<'_>, method: &str) -> bool {
    if let Kind::Configured { role, .. } = kind {
        return ctx
            .knowledge_values(&format!(
                "source.csharp.operation:{role}:{}:{method}",
                kind.family().unwrap_or("reference")
            ))
            .is_some();
    }
    false
}
fn initializes_receiver(ctx: &Context<'_, '_>, kind: Kind<'_>, method: &str) -> bool {
    if let Kind::Configured { role, .. } = kind {
        return ctx
            .knowledge_values(&format!("source.csharp.init:{role}:{method}"))
            .is_some();
    }
    false
}
fn constructor_selector(ctx: &Context<'_, '_>, kind: Kind<'_>) -> bool {
    if let Kind::Configured { role, .. } = kind {
        return ctx
            .knowledge_values(&format!(
                "source.csharp.constructor_selector:{role}:{}",
                kind.family().unwrap_or("reference")
            ))
            .is_some();
    }
    false
}
fn required_factory_selector(ctx: &Context<'_, '_>, kind: Kind<'_>, method: &str) -> bool {
    if matches!(kind, Kind::Configured { .. }) {
        return factory_binding(ctx, kind, method)
            .and_then(|v| v.get("selector_required"))
            .is_some_and(|v| v == "true");
    }
    method == "GenerateKey"
}
fn crypto_operation_name(ctx: &Context<'_, '_>, method: &str) -> bool {
    {
        ctx.knowledge_values(&format!("source.csharp.crypto_operation:{method}"))
            .is_some()
    }
}
fn method_name<'s>(mut node: Node<'_>, names: &Names<'_, 's, '_>) -> Option<&'s str> {
    loop {
        if !names.charge() {
            return None;
        }
        node = match node.kind() {
            "identifier" => return Some(names.ctx.source(node)),
            "generic_name" => node.named_child(0)?,
            "member_binding_expression" => node.child_by_field_name("name")?,
            "conditional_access_expression" => node.named_child(1)?,
            _ => return None,
        };
    }
}
fn emit(
    facts: &mut Facts,
    rules: &SourceRules<'_>,
    node: Node<'_>,
    kind: Kind<'_>,
    algorithm: Option<&str>,
    reason: &'static str,
) {
    if !rules.get(kind.id()).is_some_and(|r| builtin(r, rules)) {
        return;
    }
    let names: Vec<_> = algorithm.into_iter().collect();
    facts.source_api(
        kind.id(),
        node,
        reason,
        &names,
        match kind {
            Kind::Configured {
                label: Some(label), ..
            } => label,
            _ => "C# cryptographic source reference",
        },
    );
    if let Kind::Configured {
        binding_key: Some(key),
        ..
    } = kind
    {
        use pqc_scan_core::recommendation::context::SourceKind;
        let source_kind = if matches!(
            node.kind(),
            "invocation_expression" | "object_creation_expression"
        ) {
            SourceKind::ApiCall
        } else {
            SourceKind::Symbol
        };
        facts.bind_context(
            kind.id(),
            node.start_byte(),
            format!("{key}:{}", source_kind.as_str()),
            source_kind,
        );
    }
}
pub(super) fn inspect(ctx: &Context<'_, '_>, facts: &mut Facts, rules: &SourceRules<'_>) {
    let names = Names::new(ctx);
    if ctx.truncated.get() {
        return;
    }
    let values = Values::new(&names);
    if ctx.truncated.get() {
        return;
    }
    for (node, target) in &names.references {
        if !names.external_path(target) {
            continue;
        }
        if let Some(kind) = class_info(ctx, target) {
            emit(
                facts,
                rules,
                *node,
                kind,
                kind.family(),
                "qualified_type_or_wrapper_reference",
            );
        }
    }
    for n in &ctx.nodes {
        if !names.charge() {
            break;
        }
        if in_error(*n, ctx) {
            continue;
        }
        match n.kind() {
            "object_creation_expression" => {
                if let Some(key) = values.key(*n) {
                    emit(
                        facts,
                        rules,
                        *n,
                        key.kind,
                        Some(&key.algorithm),
                        "qualified_constructor_reference",
                    );
                } else if let Some(kind) = n
                    .child_by_field_name("type")
                    .and_then(|t| unique_kind(&names, t, true))
                    .filter(|k| k.family().is_none())
                {
                    emit(facts, rules, *n, kind, None, "qualified_library_reference");
                }
            }
            "invocation_expression" => {
                let Some(function) = n.child_by_field_name("function") else {
                    continue;
                };
                let component = {
                    names.path(function).and_then(|method| {
                        ctx.knowledge_target(&format!(
                            "source.csharp.component:{}{method}",
                            names.namespace(*n, true)
                        ))
                    })
                };
                record_component(facts, rules, n, component);
                if let Some(key) = values.factory(*n, 0) {
                    emit(
                        facts,
                        rules,
                        *n,
                        key.kind,
                        Some(&key.algorithm),
                        "qualified_factory_or_import_reference",
                    );
                    continue;
                }
                if function.kind() == "member_access_expression" {
                    let (Some(object), Some(method)) = (
                        function.child_by_field_name("expression"),
                        function.child_by_field_name("name"),
                    ) else {
                        continue;
                    };
                    let Some(method) = names.path(method) else {
                        if method_name(method, &names)
                            .is_some_and(|method| crypto_operation_name(ctx, method))
                        {
                            names.mark_partial(PartialCause::UnresolvedCryptoBinding);
                        }
                        continue;
                    };
                    if let Some(key) = values.key(object) {
                        if operation(ctx, key.kind, &method) {
                            emit(
                                facts,
                                rules,
                                *n,
                                key.kind,
                                Some(&key.algorithm),
                                "bounded_local_receiver_reference",
                            );
                            if method == "SignData"
                                && object.kind() == "identifier"
                                && key.rsa_origin == RsaOrigin::Declaration
                            {
                                let binding = "source.csharp.class:System.Security.Cryptography.RSA:api_call_reference:System.Security.Cryptography.RSA.SignData";
                                if ctx
                                    .knowledge_values(&format!("source.remediation.{binding}"))
                                    .is_some()
                                {
                                    facts.bind_context(
                                        key.kind.id(),
                                        n.start_byte(),
                                        binding.into(),
                                        pqc_scan_core::recommendation::context::SourceKind::ApiCall,
                                    );
                                }
                            }
                        } else if crypto_operation_name(ctx, &method) {
                            names.mark_partial(PartialCause::UnresolvedCryptoBinding);
                        }
                    } else if crypto_operation_name(ctx, &method) {
                        names.mark_partial(PartialCause::UnresolvedCryptoBinding);
                    }
                } else if method_name(function, &names)
                    .is_some_and(|method| crypto_operation_name(ctx, method))
                {
                    names.mark_partial(PartialCause::UnresolvedCryptoBinding);
                }
            }
            "member_access_expression" => {
                if inside_call(*n, ctx) {
                    continue;
                }
                let paths = names.resolve(*n, false);
                let mut selected: Vec<_> = paths.iter().filter_map(|s| parameter(ctx, s)).collect();
                selected.sort();
                selected.dedup();
                let mut families: Vec<_> = paths
                    .iter()
                    .filter_map(|s| parameter_family(ctx, s))
                    .collect();
                families.sort();
                families.dedup();
                if selected.len() == 1 {
                    emit(
                        facts,
                        rules,
                        *n,
                        {
                            Kind::Configured {
                                role: "pqc",
                                algorithm: families.first().copied(),
                                rule: PQC,
                                label: None,
                                binding_key: None,
                            }
                        },
                        Some(&selected[0]),
                        "qualified_parameter_reference",
                    );
                } else if families.len() == 1 {
                    names.mark_partial(PartialCause::UnresolvedCryptoBinding);
                    emit(
                        facts,
                        rules,
                        *n,
                        {
                            Kind::Configured {
                                role: "pqc",
                                algorithm: Some(families[0]),
                                rule: PQC,
                                label: None,
                                binding_key: None,
                            }
                        },
                        Some(families[0]),
                        "unresolved_parameter_reference",
                    );
                }
            }
            "parameter" | "variable_declaration" => {
                if let Some(typ) = n.child_by_field_name("type") {
                    if let Some(kind) = unique_kind(&names, typ, true) {
                        emit(
                            facts,
                            rules,
                            typ,
                            kind,
                            kind.family(),
                            "qualified_type_reference",
                        );
                    }
                }
            }
            _ => {}
        }
    }
    if values.binding_limited {
        ctx.limit("csharp_same_name_bindings", 64, 64);
    }
    facts.extend_partial_causes(names.partial_causes());
}

fn record_component(
    facts: &mut Facts,
    rules: &SourceRules<'_>,
    n: &Node<'_>,
    component: Option<&str>,
) {
    if let Some(component) = component.filter(|_| {
        rules
            .get("SOURCE_CONSTRUCTION_REFERENCE")
            .is_some_and(|r| builtin(r, rules))
    }) {
        facts.source_api(
            "SOURCE_CONSTRUCTION_REFERENCE",
            *n,
            "composite_traditional_component_reference_not_whole_construction_safety",
            &[component],
            "C# composite implementation component reference",
        );
    }
}
fn unique_kind<'k>(
    names: &Names<'_, '_, 'k>,
    node: Node<'_>,
    ignore_vars: bool,
) -> Option<Kind<'k>> {
    if node.kind() == "predefined_type" {
        return None;
    }
    let mut found: Vec<_> = names
        .resolve(node, ignore_vars)
        .iter()
        .filter_map(|s| class_info(names.ctx, s))
        .collect();
    let bindings: std::collections::BTreeSet<_> = found
        .iter()
        .filter_map(|kind| match kind {
            Kind::Configured { binding_key, .. } => *binding_key,
            _ => None,
        })
        .collect();
    found.dedup();
    (found.len() == 1).then(|| {
        let mut kind = found[0];
        if bindings.len() > 1 {
            if let Kind::Configured { binding_key, .. } = &mut kind {
                *binding_key = None;
            }
        }
        kind
    })
}
fn inside_call(mut node: Node<'_>, ctx: &Context<'_, '_>) -> bool {
    for _ in 0..64 {
        let Some(p) = node.parent() else {
            return false;
        };
        if matches!(
            p.kind(),
            "invocation_expression" | "object_creation_expression"
        ) {
            return true;
        }
        if matches!(
            p.kind(),
            "expression_statement" | "variable_declarator" | "return_statement" | "block"
        ) {
            return false;
        }
        node = p;
    }
    ctx.limit("csharp_ancestor_depth", 64, 64);
    true
}
