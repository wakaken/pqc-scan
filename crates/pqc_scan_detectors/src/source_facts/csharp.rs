//! Bounded C# API identities and operations; all captured facts remain references.
mod names;
mod values;
use super::{builtin, context::Context, Facts, PartialCause};
use names::{in_error, Names};
use pqc_scan_rules::RuleSet;
use tree_sitter::Node;
use values::Values;
const API: &str = "CSHARP_CRYPTO_API";
const PQC: &str = "CSHARP_PQC_API";
const REFERENCE: &str = "CSHARP_CRYPTO_REFERENCE";
const STD: &str = "System.Security.Cryptography.";
const BC: &str = "Org.BouncyCastle.Crypto.";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    },
}
#[derive(Clone, Debug)]
struct Key<'k> {
    kind: Kind<'k>,
    algorithm: String,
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
            Self::RsaFormatter | Self::RsaDeformatter => Some("RSA"),
            Self::Classical(a)
            | Self::Pqc(a)
            | Self::Construction(a)
            | Self::Generator(a)
            | Self::Engine(a)
            | Self::Signer(a) => Some(a),
            Self::Encap | Self::Decap => Some("ML-KEM"),
            Self::OfficialWrapper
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
        if matches!(
            self,
            Self::OfficialWrapper | Self::CommunityWrapper | Self::BcTls
        ) {
            REFERENCE
        } else if self.family().is_some_and(|s| {
            s.starts_with("ML-")
                || s.starts_with("SLH-")
                || matches!(s, "CompositeMLKem" | "CompositeMLDsa" | "HPKE")
        }) {
            PQC
        } else {
            API
        }
    }
    fn key(self) -> Option<Key<'k>> {
        Some(Key {
            kind: self,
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
    if ctx.knowledge.is_some() {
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
        let key = if exact.is_some() {
            format!("source.csharp.class:{name}")
        } else {
            format!("source.csharp.prefix:{prefix}")
        };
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
        return Some(Kind::Configured {
            role,
            algorithm,
            rule,
        });
    }
    if name == "dotnetOQS" || name.starts_with("dotnetOQS.") {
        return Some(Kind::OfficialWrapper);
    }
    if name == "OpenForge.Cryptography.LibOqs" || name.starts_with("OpenForge.Cryptography.LibOqs.")
    {
        return Some(Kind::CommunityWrapper);
    }
    if name == "Org.BouncyCastle.Tls" || name.starts_with("Org.BouncyCastle.Tls.") {
        return Some(Kind::BcTls);
    }
    if let Some(name) = name.strip_prefix(STD) {
        return Some(match name {
            "RSAPKCS1SignatureFormatter" => Kind::RsaFormatter,
            "RSAPKCS1SignatureDeformatter" => Kind::RsaDeformatter,
            "X509Certificates.X509Chain" => Kind::CertificateChain,
            "Xml.SignedXml" => Kind::XmlSignature,
            "RSA" | "RSACryptoServiceProvider" | "RSACng" | "RSAOpenSsl" => Kind::Classical("RSA"),
            "DSA" | "DSACryptoServiceProvider" | "DSACng" | "DSAOpenSsl" => Kind::Classical("DSA"),
            "ECDsa" | "ECDsaCng" | "ECDsaOpenSsl" => Kind::Classical("EC"),
            "ECDiffieHellman" | "ECDiffieHellmanCng" | "ECDiffieHellmanOpenSsl" => {
                Kind::Classical("ECDH")
            }
            "MLKem" => Kind::Pqc("ML-KEM"),
            "MLDsa" => Kind::Pqc("ML-DSA"),
            "SlhDsa" => Kind::Pqc("SLH-DSA"),
            "CompositeMLKem" => Kind::Construction("CompositeMLKem"),
            "CompositeMLDsa" => Kind::Construction("CompositeMLDsa"),
            "Hpke" => Kind::Construction("HPKE"),
            _ => return None,
        });
    }
    Some(match name.strip_prefix(BC)? {
        "Generators.RsaKeyPairGenerator" => Kind::Generator("RSA"),
        "Generators.DsaKeyPairGenerator" => Kind::Generator("DSA"),
        "Generators.ECKeyPairGenerator" => Kind::Generator("EC"),
        "Generators.MLKemKeyPairGenerator" => Kind::Generator("ML-KEM"),
        "Generators.MLDsaKeyPairGenerator" => Kind::Generator("ML-DSA"),
        "Generators.SlhDsaKeyPairGenerator" => Kind::Generator("SLH-DSA"),
        "Engines.RsaEngine" => Kind::Engine("RSA"),
        "Signers.DsaSigner" => Kind::Signer("DSA"),
        "Signers.RsaDigestSigner" => Kind::Signer("RSA"),
        "Signers.ECDsaSigner" => Kind::Signer("EC"),
        "Agreement.ECDHBasicAgreement" => Kind::Engine("ECDH"),
        "Kems.MLKemEncapsulator" => Kind::Encap,
        "Kems.MLKemDecapsulator" => Kind::Decap,
        "Signers.MLDsaSigner" => Kind::Signer("ML-DSA"),
        "Signers.SlhDsaSigner" => Kind::Signer("SLH-DSA"),
        _ => return None,
    })
}
fn parameter(ctx: &Context<'_, '_>, name: &str) -> Option<String> {
    if ctx.knowledge.is_some() {
        return ctx
            .knowledge_target(&format!("source.csharp.parameter:{name}"))
            .map(str::to_owned);
    }
    let (kind, value, bc) = if let Some(s) = name.strip_prefix(STD) {
        let (k, v) = s.split_once('.')?;
        (k, v, false)
    } else {
        let s = name.strip_prefix(BC)?.strip_prefix("Parameters.")?;
        let (k, v) = s.split_once('.')?;
        (k, v, true)
    };
    let family = match kind {
        "MLKemAlgorithm" if !bc => "ML-KEM",
        "MLKemParameters" if bc => "ML-KEM",
        "MLDsaAlgorithm" if !bc => "ML-DSA",
        "MLDsaParameters" if bc => "ML-DSA",
        "SlhDsaAlgorithm" if !bc => "SLH-DSA",
        "SlhDsaParameters" if bc => "SLH-DSA",
        _ => return None,
    };
    let set = if bc {
        match family {
            "ML-KEM" => value.strip_prefix("ml_kem_")?,
            "ML-DSA" => value.strip_prefix("ml_dsa_")?,
            _ => value.strip_prefix("slh_dsa_")?,
        }
    } else {
        match family {
            "ML-KEM" => value.strip_prefix("MLKem")?,
            "ML-DSA" => value.strip_prefix("MLDsa")?,
            _ => value.strip_prefix("SlhDsa")?,
        }
    };
    let name = match family {
        "ML-KEM" if matches!(set, "512" | "768" | "1024") => format!("ML-KEM-{set}"),
        "ML-DSA" if matches!(set, "44" | "65" | "87") => format!("ML-DSA-{set}"),
        "SLH-DSA" => {
            let (hash, set) = if bc {
                set.strip_prefix("sha2_")
                    .map(|s| ("SHA2", s))
                    .or_else(|| set.strip_prefix("shake_").map(|s| ("SHAKE", s)))?
            } else {
                set.strip_prefix("Sha2_")
                    .map(|s| ("SHA2", s))
                    .or_else(|| set.strip_prefix("Shake").map(|s| ("SHAKE", s)))?
            };
            if !matches!(set, "128s" | "128f" | "192s" | "192f" | "256s" | "256f") {
                return None;
            }
            format!("SLH-DSA-{hash}-{set}")
        }
        _ => return None,
    };
    Some(name)
}
fn parameter_family<'k>(ctx: &'k Context<'_, '_>, name: &str) -> Option<&'k str> {
    if ctx.knowledge.is_some() {
        return ctx.knowledge_target(&format!(
            "source.csharp.parameter_family:{}",
            name.rsplit_once('.')?.0
        ));
    }
    let (typ, _) = name.rsplit_once('.')?;
    match typ {
        "System.Security.Cryptography.MLKemAlgorithm"
        | "Org.BouncyCastle.Crypto.Parameters.MLKemParameters" => Some("ML-KEM"),
        "System.Security.Cryptography.MLDsaAlgorithm"
        | "Org.BouncyCastle.Crypto.Parameters.MLDsaParameters" => Some("ML-DSA"),
        "System.Security.Cryptography.SlhDsaAlgorithm"
        | "Org.BouncyCastle.Crypto.Parameters.SlhDsaParameters" => Some("SLH-DSA"),
        _ => None,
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
    selected == family
        || selected
            .strip_prefix(family)
            .is_some_and(|s| s.starts_with('-'))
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
    true
}
fn factory_method(ctx: &Context<'_, '_>, kind: Kind<'_>, method: &str) -> bool {
    if matches!(kind, Kind::Configured { .. }) {
        return factory_binding(ctx, kind, method).is_some();
    }
    match kind {
        Kind::Classical(_) => matches!(
            method,
            "Create" | "CreateFromPem" | "CreateFromEncryptedPem"
        ),
        Kind::Pqc(_) => matches!(
            method,
            "GenerateKey"
                | "ImportFromPem"
                | "ImportFromEncryptedPem"
                | "ImportSubjectPublicKeyInfo"
                | "ImportPkcs8PrivateKey"
                | "ImportEncryptedPkcs8PrivateKey"
                | "ImportPrivateSeed"
                | "ImportDecapsulationKey"
                | "ImportEncapsulationKey"
                | "ImportMLDsaPrivateKey"
                | "ImportMLDsaPublicKey"
                | "ImportSlhDsaPrivateKey"
                | "ImportSlhDsaPublicKey"
        ),
        Kind::Construction(_) => true,
        _ => false,
    }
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
    match kind {
        Kind::Classical("RSA") => matches!(
            method,
            "SignData" | "VerifyData" | "SignHash" | "VerifyHash" | "Encrypt" | "Decrypt"
        ),
        Kind::Classical("EC" | "DSA") => matches!(
            method,
            "SignData"
                | "VerifyData"
                | "SignHash"
                | "VerifyHash"
                | "CreateSignature"
                | "VerifySignature"
        ),
        Kind::Classical("ECDH") => matches!(
            method,
            "DeriveKeyMaterial"
                | "DeriveKeyFromHash"
                | "DeriveKeyFromHmac"
                | "DeriveRawSecretAgreement"
        ),
        Kind::Pqc("ML-KEM") => matches!(method, "Encapsulate" | "Decapsulate"),
        Kind::Pqc(_) => matches!(method, "SignData" | "VerifyData"),
        Kind::Generator(_) => method == "GenerateKeyPair",
        Kind::Signer(_) => matches!(method, "GenerateSignature" | "VerifySignature"),
        Kind::RsaFormatter => method == "CreateSignature",
        Kind::RsaDeformatter => method == "VerifySignature",
        Kind::CertificateChain => method == "Build",
        Kind::XmlSignature => matches!(method, "ComputeSignature" | "CheckSignature"),
        Kind::Encap => method == "Encapsulate",
        Kind::Decap => method == "Decapsulate",
        Kind::Engine("RSA") => method == "ProcessBlock",
        Kind::Engine("ECDH") => method == "CalculateAgreement",
        _ => false,
    }
}
fn initializes_receiver(ctx: &Context<'_, '_>, kind: Kind<'_>, method: &str) -> bool {
    if let Kind::Configured { role, .. } = kind {
        return ctx
            .knowledge_values(&format!("source.csharp.init:{role}:{method}"))
            .is_some();
    }
    method == "Init"
        && matches!(
            kind,
            Kind::Generator(_) | Kind::Signer(_) | Kind::Engine(_) | Kind::Encap | Kind::Decap
        )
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
    matches!(
        kind,
        Kind::Encap | Kind::Decap | Kind::Signer("ML-DSA" | "SLH-DSA")
    )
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
    if ctx.knowledge.is_some() {
        return ctx
            .knowledge_values(&format!("source.csharp.crypto_operation:{method}"))
            .is_some();
    }
    matches!(
        method,
        "SignData"
            | "VerifyData"
            | "SignHash"
            | "VerifyHash"
            | "Encrypt"
            | "Decrypt"
            | "Encapsulate"
            | "Decapsulate"
            | "GenerateSignature"
            | "VerifySignature"
            | "GenerateKeyPair"
            | "DeriveKeyMaterial"
            | "DeriveRawSecretAgreement"
            | "CalculateAgreement"
    )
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
    rules: &RuleSet,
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
        match kind.semantics() {
            Kind::OfficialWrapper => "C# obsolete official dotnetOQS wrapper reference",
            Kind::CommunityWrapper => "C# OpenForge community OQS wrapper reference",
            Kind::BcTls => "C# Bouncy Castle TLS library reference",
            _ => "C# cryptographic source reference",
        },
    );
}
pub(super) fn inspect(ctx: &Context<'_, '_>, facts: &mut Facts, rules: &RuleSet) {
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
                let component = if ctx.knowledge.is_some() {
                    names.path(function).and_then(|method| {
                        ctx.knowledge_target(&format!(
                            "source.csharp.component:{}{method}",
                            names.namespace(*n, true)
                        ))
                    })
                } else if names.path(function).as_deref() == Some("GenerateTraditionalKeyPair")
                    && names.namespace(*n, true)
                        == "Org.BouncyCastle.Crypto.Generators.CompositeMLDsaKeyPairGenerator."
                {
                    Some("CompositeMLDsa")
                } else {
                    None
                };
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
                        if ctx.knowledge.is_some() {
                            Kind::Configured {
                                role: "pqc",
                                algorithm: families.first().copied(),
                                rule: PQC,
                            }
                        } else {
                            Kind::Pqc(families.first().copied().unwrap_or("ML-KEM"))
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
                        if ctx.knowledge.is_some() {
                            Kind::Configured {
                                role: "pqc",
                                algorithm: Some(families[0]),
                                rule: PQC,
                            }
                        } else {
                            Kind::Pqc(families[0])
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
    found.dedup();
    (found.len() == 1).then(|| found[0])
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
