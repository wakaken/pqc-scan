//! YAML owns rule definitions; this registry owns only implemented analysis handlers.
use pqc_scan_rules::Rule;

pub(super) use pqc_scan_knowledge::SourceHandler as Handler;

pub(super) trait HandlerExt {
    fn id(self) -> &'static str;
    fn handles(self, language: &str) -> bool;
    fn replaces_generic(self) -> bool;
}
impl HandlerExt for Handler {
    fn id(self) -> &'static str {
        match self {
            Self::JavaPqc => "PQC_JAVA_API",
            Self::NodePqc => "PQC_NODE_API",
            Self::PythonPqc => "PQC_PYTHON_API",
            Self::RustPqc => "PQC_RUST_API",
            Self::NodeRsa => "TS_NODE_RSA_USAGE",
            Self::NodeRsaSign => "API_NODE_CRYPTO_SIGN_RSA",
            Self::RubyCipher => "API_RUBY_OPENSSL_CIPHER",
            Self::RubyPqc => "PQC_RUBY_API",
            Self::RustTls => "API_RUST_OPENSSL_TLS",
            Self::NodeJose => "TS_NODE_JOSE_USAGE",
            Self::PhpClassical => "PHP_CRYPTO_API",
            Self::PhpPqc => "PHP_PQC_API",
            Self::PhpReference => "PHP_CRYPTO_REFERENCE",
            Self::CSharpClassical => "CSHARP_CRYPTO_API",
            Self::CSharpPqc => "CSHARP_PQC_API",
            Self::CSharpReference => "CSHARP_CRYPTO_REFERENCE",
            Self::CFamilyClassical => "C_FAMILY_CRYPTO_API",
            Self::CFamilyPqc => "C_FAMILY_PQC_API",
            Self::CFamilyTls => "C_FAMILY_TLS_REFERENCE",
            Self::ImplementationReference => "SOURCE_IMPLEMENTATION_REFERENCE",
            Self::ConstructionReference => "SOURCE_CONSTRUCTION_REFERENCE",
        }
    }
    fn handles(self, language: &str) -> bool {
        match self {
            Self::ImplementationReference => matches!(language, "c" | "cpp"),
            Self::ConstructionReference => matches!(language, "c" | "cpp" | "csharp"),
            Self::JavaPqc => language == "java",
            Self::PythonPqc => language == "python",
            Self::RustPqc => language == "rust",
            Self::RustTls => language == "rust",
            Self::RubyCipher | Self::RubyPqc => language == "ruby",
            Self::PhpClassical | Self::PhpPqc | Self::PhpReference => language == "php",
            Self::CSharpClassical | Self::CSharpPqc | Self::CSharpReference => language == "csharp",
            Self::CFamilyClassical | Self::CFamilyPqc | Self::CFamilyTls => {
                matches!(language, "c" | "cpp")
            }
            Self::NodePqc | Self::NodeRsa | Self::NodeRsaSign | Self::NodeJose => {
                matches!(language, "javascript" | "typescript")
            }
        }
    }
    fn replaces_generic(self) -> bool {
        !matches!(
            self,
            Self::NodeRsa | Self::NodeRsaSign | Self::NodeJose | Self::RubyPqc
        )
    }
}

/// Matcher identity and semantics must match an admitted descriptor exactly.
pub(super) fn handler(rule: &Rule, rules: &pqc_scan_rules::RuleSet) -> Option<Handler> {
    let (handler, _) = rules.source_binding(rule)?;
    Some(handler)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn installed_rule_copies_bind_but_modified_semantics_do_not() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules/default");
        let rules = pqc_scan_rules::RuleSet::load_from_dir(&root).unwrap();
        for expected in Handler::ALL {
            let original = rules.get(expected.id()).unwrap();
            assert_eq!(handler(original, &rules), Some(expected));
            for field in ["pattern", "scope", "kind", "id"] {
                let mut custom = original.clone();
                match field {
                    "pattern" => custom.pattern = "CONTROL".into(),
                    "scope" => custom.scope = "custom".into(),
                    "kind" => {
                        custom.kind = if original.kind == pqc_scan_rules::RuleKind::Regex {
                            pqc_scan_rules::RuleKind::TreeSitter
                        } else {
                            pqc_scan_rules::RuleKind::Regex
                        }
                    }
                    _ => custom.id = "CUSTOM".into(),
                }
                assert_eq!(handler(&custom, &rules), None, "{} {field}", original.id);
            }
            let mut presentation = original.clone();
            presentation.description = Some("Local wording".into());
            assert_eq!(handler(&presentation, &rules), Some(expected));
        }
    }
}
