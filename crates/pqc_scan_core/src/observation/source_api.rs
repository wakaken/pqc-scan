//! Finite source-API facts. This does not change legacy lexical normalization.
use super::{AlgorithmSpec, ObservationDraft};
use std::collections::BTreeMap;
#[cfg(test)]
mod tests;
/// Finite project references, never an installation or runtime-capability claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceLibraryReference {
    PhpOqsNative,
    PhpOqsFfi,
    CSharpOqsOfficial,
    CSharpOqsCommunity,
    CSharpBcTls,
    COpenSslInclude,
    CLibOqsInclude,
    CppLibOqsInclude,
}
impl SourceLibraryReference {
    pub fn label(self) -> &'static str {
        self.binding(pqc_scan_knowledge::bundled())
            .map(|(_, label)| label)
            .unwrap_or("Unknown library reference")
    }
    fn binding(
        self,
        knowledge: &pqc_scan_knowledge::KnowledgeSnapshot,
    ) -> Option<(&pqc_scan_knowledge::Record, &str)> {
        let mut choices = knowledge
            .detections_with_prefix(
                "lookup.v1",
                "source.library:",
                &knowledge.manifest().reference_date,
            )
            .filter_map(|record| {
                let pqc_scan_knowledge::Body::Detection { key, values, .. } = &record.body else {
                    return None;
                };
                if values.get("marker").map(String::as_str) != Some(self.marker()) {
                    return None;
                }
                Some((record, key.strip_prefix("source.library:")?))
            });
        let first = choices.next()?;
        choices.next().is_none().then_some(first)
    }
    pub fn marker(self) -> &'static str {
        match self {
            Self::PhpOqsNative => "library_ref_php_oqsphp_native",
            Self::PhpOqsFfi => "library_ref_php_liboqs_ffi",
            Self::CSharpOqsOfficial => "library_ref_csharp_dotnetoqs_legacy",
            Self::CSharpOqsCommunity => "library_ref_csharp_openforge_community",
            Self::CSharpBcTls => "library_ref_csharp_bouncycastle_tls",
            Self::COpenSslInclude => "library_ref_c_openssl_include",
            Self::CLibOqsInclude => "library_ref_c_liboqs_include",
            Self::CppLibOqsInclude => "library_ref_cpp_liboqs_include",
        }
    }
    /// Resolve an admitted bundled label to a compatibility marker.
    pub fn from_label(label: &str) -> Option<Self> {
        if label.is_empty() || label.len() > 256 {
            return None;
        }
        let record = pqc_scan_knowledge::bundled()
            .detection("lookup.v1", &format!("source.library:{label}"))?;
        let pqc_scan_knowledge::Body::Detection { values, .. } = &record.body else {
            return None;
        };
        let marker = values.get("marker")?;
        [
            Self::PhpOqsNative,
            Self::PhpOqsFfi,
            Self::CSharpOqsOfficial,
            Self::CSharpOqsCommunity,
            Self::CSharpBcTls,
            Self::COpenSslInclude,
            Self::CLibOqsInclude,
            Self::CppLibOqsInclude,
        ]
        .into_iter()
        .find(|v| v.marker() == marker)
    }
}
impl AlgorithmSpec {
    pub(super) fn source_api_canonical_record<'k>(
        name: &str,
        knowledge: &'k pqc_scan_knowledge::KnowledgeSnapshot,
    ) -> Option<&'k pqc_scan_knowledge::Record> {
        let pqc_scan_knowledge::Resolution::Known(record) =
            knowledge.identify_at("named", name, &knowledge.manifest().reference_date)
        else {
            return None;
        };
        matches!(&record.body, pqc_scan_knowledge::Body::Algorithm { legacy, .. }
            if legacy.namespace == "named" && legacy.identifier == name)
        .then_some(record)
    }
    pub fn source_api_with_knowledge(
        name: &str,
        parameters: &BTreeMap<String, String>,
        knowledge: &pqc_scan_knowledge::KnowledgeSnapshot,
    ) -> Option<Self> {
        Self::source_api_with_knowledge_for_language(name, parameters, knowledge, None)
    }

    pub fn source_api_with_knowledge_for_language(
        name: &str,
        parameters: &BTreeMap<String, String>,
        knowledge: &pqc_scan_knowledge::KnowledgeSnapshot,
        language: Option<&str>,
    ) -> Option<Self> {
        if name.len() > 64 {
            return None;
        }
        let binding = knowledge.detection("lookup.v1", &format!("source.source_api:{name}"));
        let mut value = if binding.is_some() {
            // An explicit language/parameter projection must still match.
            Self::from_knowledge_binding("source_api", name, knowledge, language)?
        } else {
            // Typed handlers already selected this admitted canonical identity.
            // They do not need an independently maintained spelling copy.
            let record = Self::source_api_canonical_record(name, knowledge)?;
            let pqc_scan_knowledge::Body::Algorithm { legacy, .. } = &record.body else {
                unreachable!();
            };
            Self {
                namespace: legacy.namespace.clone(),
                identifier: legacy.identifier.clone(),
                purpose: "reference".into(),
                parameters: legacy.parameters.clone(),
            }
        };
        if parameters.is_empty() {
            return Some(value);
        }
        if parameters.len() > 2 || parameters.values().any(|v| v.len() > 64) {
            value
                .parameters
                .insert("parameter_interpretation".into(), "not_available".into());
            return Some(value);
        }
        let Some(record) = binding else {
            value
                .parameters
                .insert("parameter_interpretation".into(), "not_available".into());
            return Some(value);
        };
        let pqc_scan_knowledge::Body::Detection { values, .. } = &record.body else {
            return None;
        };
        let mut incomplete = false;
        for (key, parameter) in parameters {
            if values
                .get(&format!("allow.{key}"))
                .is_none_or(|v| v != "true")
            {
                incomplete = true;
                continue;
            }
            match key.as_str() {
                "key_bits" => {
                    if parameter
                        .parse::<u32>()
                        .is_ok_and(|n| n > 0 && n <= 32768 && n.to_string() == *parameter)
                    {
                        value.parameters.insert(key.clone(), parameter.clone());
                    } else {
                        incomplete = true;
                    }
                }
                "named_curve_oid" => {
                    let date = &knowledge.manifest().reference_date;
                    let pqc_scan_knowledge::Resolution::Known(curve) =
                        knowledge.curve_for_oid(parameter, date)
                    else {
                        incomplete = true;
                        continue;
                    };
                    // Only an admitted curve spelling may be retained. Unknown
                    // source strings do not enter facts or output as parameters.
                    value.parameters.insert(key.clone(), parameter.clone());
                    let pqc_scan_knowledge::Resolution::Known(
                        pqc_scan_knowledge::FactValue::Integer(expected),
                    ) = knowledge.assessment(&curve.id, "field_bits", &Default::default(), date)
                    else {
                        incomplete = true;
                        continue;
                    };
                    incomplete |= parameters
                        .get("key_bits")
                        .is_some_and(|v| v.parse::<u64>().ok() != Some(*expected));
                }
                _ => incomplete = true,
            }
        }
        if incomplete {
            value
                .parameters
                .insert("parameter_interpretation".into(), "not_available".into());
        }
        Some(value)
    }

    /// Compatibility entry point: reject parameters that cannot be interpreted.
    /// The explicit-snapshot API can retain a known identity with uncertainty.
    /// No backend, execution success, active usage or signing purpose is inferred.
    pub fn source_api(name: &str, parameters: &BTreeMap<String, String>) -> Option<Self> {
        Self::source_api_with_knowledge(name, parameters, pqc_scan_knowledge::bundled())
            .filter(|value| !value.parameters.contains_key("parameter_interpretation"))
    }
}

impl ObservationDraft {
    /// Source byte interval without source text or arguments. Coordinates are
    /// decoded UTF-8 before file binding and original file bytes after binding.
    pub fn source_span(&self) -> Option<(usize, usize)> {
        if self.method != "ast_pattern" {
            return None;
        }
        self.target
            .byte_start
            .zip(self.target.byte_end)
            .filter(|(start, end)| start < end)
    }
    /// A parser has identified this exact literal as a public algorithm selector.
    /// Keep the original method/assurance; other literals in the call are opaque.
    pub(crate) fn use_public_algorithm_literal(
        &mut self,
        names: &std::collections::BTreeSet<String>,
    ) {
        if self.knowledge.is_none()
            || self.usage != "referenced"
            || !matches!(
                self.method.as_str(),
                "lexical_match" | "ast_pattern" | "configuration_match"
            )
        {
            return;
        }
        self.source_api_typed = true;
        self.algorithms.clear();
        for name in names.iter().take(16) {
            if let Some(algorithm) = AlgorithmSpec::source_api_with_knowledge_for_language(
                name,
                &BTreeMap::new(),
                self.knowledge.as_ref().unwrap(),
                self.knowledge_language.as_deref(),
            ) {
                self.record_knowledge_binding("source_api", name);
                self.algorithms.push(algorithm);
            }
        }
        self.algorithms.sort_by_key(AlgorithmSpec::key);
        self.algorithms.dedup();
    }
    /// Replace token-derived guesses with only the bounded handler's exact API
    /// facts. Raw arguments must not introduce additional algorithm identities.
    pub fn with_source_api_references(mut self, names: &[String]) -> Self {
        if self.method != "ast_pattern"
            || self.assurance != "syntactic"
            || self.usage != "referenced"
        {
            return self;
        }
        self.source_api_typed = true;
        self.algorithms.clear();
        for name in names.iter().take(16) {
            let algorithm = match &self.knowledge {
                Some(kb) => AlgorithmSpec::source_api_with_knowledge_for_language(
                    name,
                    &BTreeMap::new(),
                    kb,
                    self.knowledge_language.as_deref(),
                ),
                None => AlgorithmSpec::source_api(name, &BTreeMap::new()),
            };
            if let Some(algorithm) = algorithm {
                self.record_knowledge_binding("source_api", name);
                self.algorithms.push(algorithm);
            }
        }
        self.algorithms.sort_by_key(AlgorithmSpec::key);
        self.algorithms.dedup();
        self
    }
    /// Retain only an opaque, finite project identity in the existing marker
    /// field. It carries no version, primitive, backend or active-use assertion.
    pub fn with_source_library_reference(mut self, reference: SourceLibraryReference) -> Self {
        if self.source_api_typed
            && self.method == "ast_pattern"
            && self.assurance == "syntactic"
            && self.usage == "referenced"
            && self.algorithms.is_empty()
        {
            let knowledge = self
                .knowledge
                .clone()
                .unwrap_or_else(pqc_scan_knowledge::bundled_shared);
            let Some((_, label)) = reference.binding(&knowledge) else {
                return self;
            };
            let label = label.to_owned();
            self.knowledge = Some(knowledge);
            return self.with_source_library_name(&label);
        }
        self
    }
    /// Preserve an admitted project reference without asserting installation,
    /// backend support, version or active use. Scanned labels are never accepted.
    pub fn with_source_library_name(mut self, label: &str) -> Self {
        if !self.source_api_typed
            || self.method != "ast_pattern"
            || self.assurance != "syntactic"
            || self.usage != "referenced"
            || !self.algorithms.is_empty()
            || label.len() > 256
        {
            return self;
        }
        let Some(kb) = &self.knowledge else {
            return self;
        };
        let Some(record) = kb.detection("lookup.v1", &format!("source.library:{label}")) else {
            return self;
        };
        let pqc_scan_knowledge::Body::Detection {
            values,
            language,
            key,
            ..
        } = &record.body
        else {
            return self;
        };
        if language
            .as_deref()
            .is_some_and(|expected| self.knowledge_language.as_deref() != Some(expected))
        {
            return self;
        }
        let Some(marker) = values.get("marker") else {
            return self;
        };
        self.knowledge_record_ids.insert(record.id.clone());
        self.source_library = None;
        self.source_configuration = None;
        self.source_library_name = key.strip_prefix("source.library:").map(str::to_owned);
        self.evidence.marker_kind = Some(marker.clone());
        self
    }
    /// Preserve an exact finite public setting, without an algorithm asset or
    /// any claim that the provider/group was enabled, available or negotiated.
    pub fn with_source_configuration_reference(
        mut self,
        reference: super::SourceConfigurationReference,
    ) -> Self {
        if self.source_api_typed
            && self.method == "ast_pattern"
            && self.assurance == "syntactic"
            && self.usage == "referenced"
            && self.algorithms.is_empty()
        {
            self.source_library = None;
            self.source_library_name = None;
            self.evidence.marker_kind = Some(reference.marker());
            self.source_configuration = Some(reference);
        }
        self
    }
    /// A finite public API token only; never accepts source arguments, receivers
    /// or arbitrary metadata. This transient admission token is not serialized or
    /// included in observation/finding identities. Core may replace it only with
    /// an inspected, span-bound and redacted source excerpt after all detectors.
    pub fn with_source_api_display_name(mut self, name: &str) -> Self {
        if self.source_api_typed
            && self.method == "ast_pattern"
            && self.assurance == "syntactic"
            && self.usage == "referenced"
        {
            self.source_api_display = match &self.knowledge {
                Some(kb) => {
                    let key = format!("source.display_api:{name}");
                    let record = kb.detection("lookup.v1", &key).or_else(|| {
                        (self.knowledge_language.as_deref() == Some("php"))
                            .then(|| {
                                kb.detection(
                                    "lookup.v1",
                                    &format!("source.display_api:{}", name.to_ascii_lowercase()),
                                )
                            })
                            .flatten()
                    });
                    record.and_then(|record| {
                        let pqc_scan_knowledge::Body::Detection {
                            values, language, ..
                        } = &record.body
                        else {
                            return None;
                        };
                        if language.as_deref().is_some_and(|expected| {
                            self.knowledge_language.as_deref() != Some(expected)
                        }) {
                            return None;
                        }
                        let name = values.get("name")?;
                        self.knowledge_record_ids.insert(record.id.clone());
                        Some(format!("{name}(/* arguments omitted */)"))
                    })
                }
                None => {
                    public_api_name(name).map(|name| format!("{name}(/* arguments omitted */)"))
                }
            };
        }
        self
    }
    pub(crate) fn public_source_label(&self) -> Option<String> {
        self.source_library_name
            .clone()
            .or_else(|| {
                self.source_library.and_then(|reference| {
                    reference
                        .binding(
                            self.knowledge
                                .as_deref()
                                .unwrap_or_else(|| pqc_scan_knowledge::bundled()),
                        )
                        .map(|(_, label)| label.to_owned())
                })
            })
            .or_else(|| self.source_configuration.as_ref().map(|r| r.label()))
            .or_else(|| self.source_api_display.clone())
    }
    /// The source producer computed these columns with line_col_for_offset.
    /// Legacy producers retain their existing mixed-column annotation.
    pub fn with_code_point_columns(mut self) -> Self {
        if self.method == "ast_pattern" {
            self.target.column_kind = "unicode_code_points".into();
        }
        self
    }
    /// Compare opaque source facts across ambiguous grammar candidates without
    /// exposing raw arguments or merging different primitive/parameter bindings.
    pub fn equivalent_source_reference(&self, other: &Self) -> bool {
        self.method == "ast_pattern"
            && other.method == "ast_pattern"
            && self.source_span().is_some()
            && self.producer == other.producer
            && self.assurance == other.assurance
            && self.usage == other.usage
            && self.raw_path == other.raw_path
            && self.rule_id == other.rule_id
            && self.target.byte_start == other.target.byte_start
            && self.target.byte_end == other.target.byte_end
            && self.target.line == other.target.line
            && self.target.column == other.target.column
            && self.target.column_kind == other.target.column_kind
            && self.algorithms == other.algorithms
            && self.source_library == other.source_library
            && self.source_library_name == other.source_library_name
            && self.source_configuration == other.source_configuration
    }
}

// Finite public tokens, canonicalized only after language-aware acceptance.
// No prefix/pattern allowlist. In particular, a scanned
// receiver, alias, credential or string literal can never extend this set.
fn public_api_name(name: &str) -> Option<&'static str> {
    if name.len() > 256 {
        return None;
    }
    let kb = pqc_scan_knowledge::bundled();
    let record = kb
        .detection("lookup.v1", &format!("source.display_api:{name}"))
        .or_else(|| {
            // The legacy public constructor accepted ASCII case variants of
            // its finite display vocabulary. Explicit-KB paths separately
            // enforce the parser's language before admitting a spelling.
            let mut matches = kb.records().filter(|record| {
                kb.verified(&record.id).is_some()
                    && matches!(&record.body, pqc_scan_knowledge::Body::Detection {
                        adapter, key, values, ..
                    } if adapter == "lookup.v1"
                        && key.starts_with("source.display_api:")
                        && values.get("name").is_some_and(|value| value.eq_ignore_ascii_case(name)))
            });
            let first = matches.next()?;
            matches.next().is_none().then_some(first)
        })?;
    let pqc_scan_knowledge::Body::Detection { values, .. } = &record.body else {
        return None;
    };
    values.get("name").map(String::as_str)
}

#[cfg(test)]
mod display_names_tests {
    use super::public_api_name;
    #[test]
    fn only_exact_public_api_tokens_can_be_displayed() {
        assert_eq!(
            public_api_name("secp256k1_ecdsa_sign"),
            Some("secp256k1_ecdsa_sign")
        );
        assert_eq!(public_api_name("OPENSSL_SIGN"), Some("openssl_sign"));
        for name in [
            "secp256k1_ecdsa_sign_PRIVATE086",
            "RSA_new(secret)",
            "PRIVATE086",
            "x.sign",
            "signData\nPRIVATE086",
            "",
            "RS256",
        ] {
            assert!(public_api_name(name).is_none());
        }
    }
}
