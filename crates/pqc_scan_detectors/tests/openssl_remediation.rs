//! Static fixture inspection only; fixture processes run separately in098.
use pqc_scan_core::{Detector, ScannableFile};
use pqc_scan_detectors::{regex_detector::RegexDetector, tree_sitter_detector::TreeSitterDetector};
use pqc_scan_rules::RuleSet;
use std::path::Path;
fn inspect(ext: &str, text: &str) -> pqc_scan_core::DetectorOutcome {
    let rules =
        RuleSet::load_matchers_from_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules"))
            .unwrap()
            .with_knowledge(
                std::env::var_os("PQC_TASK098_DRAFT")
                    .map(|p| {
                        std::sync::Arc::new(
                            pqc_scan_knowledge::KnowledgeSnapshot::load(Path::new(&p)).unwrap(),
                        )
                    })
                    .unwrap_or_else(pqc_scan_knowledge::bundled_shared),
            );
    let file = ScannableFile::from_bytes(format!("input.{ext}").into(), text.as_bytes().to_vec());
    if ext == "rb" {
        RegexDetector.detect_detailed(&file, &rules).unwrap()
    } else {
        TreeSitterDetector.detect_detailed(&file, &rules).unwrap()
    }
}
fn known(out: &pqc_scan_core::DetectorOutcome) -> usize {
    out.source_occurrences()
        .iter()
        .filter(|o| {
            o.premises()
                .get("occurrence.purpose")
                .is_some_and(|v| v == "tls_key_agreement")
        })
        .count()
}
const C: &str = include_str!("fixtures/task098/client.c");
const RUBY: &str = include_str!("fixtures/task098/client.rb");
#[test]
fn exact_native_and_ruby_group_apis_have_bound_purpose() {
    for (ext, text) in [("c", C), ("cpp", C), ("rb", RUBY)] {
        let out = inspect(ext, text);
        assert!(known(&out) > 0, "{ext}: {:?}", out.source_occurrences());
    }
}
#[test]
fn ruby_unknown_shadowed_rebound_and_comment_contexts_are_code_free() {
    for text in [
        RUBY.replace("require 'openssl'", "require 'other'"),
        RUBY.replace("OpenSSL::SSL::SSLContext.new", "Other::SSLContext.new"),
        RUBY.replace(
            "context.groups = 'X25519'",
            "context = other\ncontext.groups = 'X25519'",
        ),
        RUBY.replace("context.groups = 'X25519'", "# context.groups = 'X25519'"),
        format!("OpenSSL = Other\n{RUBY}"),
        format!("class OpenSSL; end\n{RUBY}"),
        RUBY.replace(
            "context.groups = 'X25519'",
            "alias_ctx = context\ncontext.groups = 'X25519'",
        ),
        RUBY.replace("context.groups = 'X25519'", "context.groups = dynamic"),
        RUBY.replace(
            "context.groups = 'X25519'",
            "context.define_singleton_method(:groups=) { |v| }\ncontext.groups = 'X25519'",
        ),
        RUBY.replace(
            "context.groups = 'X25519'",
            "context.instance_eval { }\ncontext.groups = 'X25519'",
        ),
    ] {
        assert_eq!(known(&inspect("rb", &text)), 0, "{text}");
    }
}
#[test]
fn native_macro_local_override_and_wrong_api_do_not_bind() {
    for ext in ["c", "cpp"] {
        for text in [
            C.replace("SSL_CTX_set1_groups_list", "other_groups"),
            format!("#define SSL_CTX_set1_groups_list fake\n{C}"),
            format!("int SSL_CTX_set1_groups_list(void *a, const char *b) {{ return 1; }}\n{C}"),
        ] {
            assert_eq!(known(&inspect(ext, &text)), 0, "{ext}: {text}");
        }
    }
}

#[test]
fn ruby_constructor_order_and_local_bounds_are_conservative() {
    let reversed = RUBY
        .replace(
            "context = OpenSSL::SSL::SSLContext.new",
            "context.groups = 'X25519'\ncontext = OpenSSL::SSL::SSLContext.new",
        )
        .replace(
            "context.groups = 'X25519'\ncontext.groups = override",
            "context.groups = override",
        );
    assert_eq!(known(&inspect("rb", &reversed)), 0);
    for construct in [
        "make = -> { context = OpenSSL::SSL::SSLContext.new }",
        "1.times { context = OpenSSL::SSL::SSLContext.new }",
    ] {
        assert_eq!(
            known(&inspect(
                "rb",
                &format!("require 'openssl'\n{construct}\ncontext.groups = 'X25519'\n")
            )),
            0
        );
    }
    let many = (0..17)
        .map(|i| format!("c{i} = OpenSSL::SSL::SSLContext.new\nc{i}.groups = 'X25519'\n"))
        .collect::<String>();
    assert_eq!(
        known(&inspect("rb", &format!("require 'openssl'\n{many}"))),
        0
    );
    let large = format!("{}\n{}", "# padding\n".repeat(53000), RUBY);
    assert_eq!(known(&inspect("rb", &large)), 0);
    assert!(!inspect("rb", &large).detections().is_empty());
}

#[test]
fn guidance_does_not_change_existing_detection_or_inspection_budgets() {
    use pqc_scan_detectors::DetectorBudget;
    use pqc_scan_knowledge::KnowledgeSnapshot;
    use std::{collections::BTreeMap, sync::Arc};
    let root = std::env::var_os("PQC_TASK098_DRAFT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../knowledge"));
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("manifest.json")).unwrap()).unwrap();
    manifest["files"].as_array_mut().unwrap().retain(|v| {
        !v["path"]
            .as_str()
            .unwrap()
            .ends_with("reference-openssl-ruby.yml")
    });
    // Other native Go/rustls contexts also use this capability now. Keep it
    // while removing only the C/Ruby descriptors under comparison.

    let mut files: BTreeMap<String, Vec<u8>> = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            let p = v["path"].as_str().unwrap();
            (p.into(), std::fs::read(root.join(p)).unwrap())
        })
        .collect();
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    let old = Arc::new(KnowledgeSnapshot::from_files(files).unwrap());
    let current = Arc::new(KnowledgeSnapshot::load(&root).unwrap());
    let raw =
        RuleSet::load_matchers_from_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules"))
            .unwrap();
    let before = raw.clone().with_knowledge(old);
    let after = raw.with_knowledge(current);
    for (ext, text) in [("c", C), ("cpp", C), ("rb", RUBY)] {
        let file =
            ScannableFile::from_bytes(format!("budget.{ext}").into(), text.as_bytes().to_vec());
        for n in 0..1024 {
            let budget = DetectorBudget {
                max_ast_candidates: n,
                max_ast_nodes: n,
                max_match_candidates: n,
                ..Default::default()
            };
            let run = |r: &RuleSet| {
                if ext == "rb" {
                    RegexDetector::with_budget(budget)
                        .detect_observed(&file, r)
                        .unwrap()
                } else {
                    TreeSitterDetector::with_budget(budget)
                        .detect_observed(&file, r)
                        .unwrap()
                }
            };
            let a = run(&before);
            let b = run(&after);
            assert_eq!(
                format!("{:?}", a.detections()),
                format!("{:?}", b.detections()),
                "{ext}/{n}"
            );
            assert_eq!(a.status(), b.status(), "{ext}/{n}");
            assert_eq!(a.diagnostic_message(), b.diagnostic_message(), "{ext}/{n}");
        }
    }
}

#[test]
fn explicit_ruby_namespace_and_dispatch_mutations_do_not_bind() {
    for mutation in [
        "klass = OpenSSL::SSL::SSLContext; klass.attr_writer(:groups)",
        "klass = OpenSSL :: SSL :: SSLContext; klass.attr_writer(:groups)",
        "klass = Object::OpenSSL::SSL::SSLContext; klass.attr_writer(:groups)",
        "klass = ::Object :: OpenSSL :: SSL :: SSLContext; klass.attr_writer(:groups)",
        "root = OpenSSL :: SSL; root::SSLContext.attr_writer(:groups)",
        "OpenSSL :: SSL :: SSLContext.attr_writer(:groups)",
        "klass = ::OpenSSL::SSL::SSLContext; klass.attr_writer(:groups)",
        "change(OpenSSL::SSL::SSLContext)",
        "change(OpenSSL::SSL::SSLSocket)",
        "OpenSSL::SSL::SSLContext.new.class.attr_writer(:groups)",
        "other_class.alias_method(:groups=, :other)",
        "mod = OpenSSL::SSL; mod::SSLContext.attr_writer(:groups)",
        "root = OpenSSL; root::SSL::SSLContext.attr_writer(:groups)",
        "change(OpenSSL)",
        "change(::OpenSSL::SSL)",
        "::OpenSSL::SSL::SSLContext.attr_writer(:groups)",
        "OpenSSL::SSL::SSLContext.prepend(Other)",
        "OpenSSL::SSL::SSLContext.include(Other)",
        "OpenSSL::SSL::SSLContext.extend(Other)",
        "Object.__send__(:class_eval, 'change')",
        "Object.instance_exec { change }",
        "Object.class_exec { change }",
        "Object.module_exec { change }",
    ] {
        assert_eq!(
            known(&inspect("rb", &format!("{mutation}\n{RUBY}"))),
            0,
            "{mutation}"
        );
    }
}

#[test]
fn actual_gem_declarations_project_to_canonical_ruby_library_without_sibling_leakage() {
    use pqc_scan_core::{scan_repository_detailed, ScanConfig};
    use pqc_scan_detectors::dependency_detector::DependencyDetector;
    use pqc_scan_knowledge::DeclaredVersion;
    use std::{collections::BTreeMap, sync::Arc};
    let root = std::env::temp_dir().join(format!("q098-scope-{}", std::process::id()));
    assert!(!root.exists());
    std::fs::create_dir(&root).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }
    let _cleanup = Cleanup(root.clone());
    for (name, version) in [
        ("exact", Some("=4.0.0")),
        ("old", Some("=3.3.0")),
        ("above", Some("=4.0.1")),
        ("constraint", Some(">=4.0.0")),
        ("missing", None),
        ("conflict", Some("=3.3.0")),
    ] {
        let dir = root.join(name);
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("app.rb"), RUBY).unwrap();
        if let Some(version) = version {
            let mut text = format!("gem 'openssl', '{version}'\n");
            if name == "conflict" {
                text.push_str("gem 'openssl', '=4.0.0'\n");
            }
            std::fs::write(dir.join("Gemfile"), text).unwrap();
        }
    }
    std::fs::create_dir(root.join("sibling")).unwrap();
    std::fs::write(root.join("sibling/Gemfile"), "gem 'openssl', '=4.0.0'\n").unwrap();
    let rules =
        RuleSet::load_from_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules")).unwrap();
    let detectors: Vec<Arc<dyn Detector>> = vec![
        Arc::new(RegexDetector),
        Arc::new(TreeSitterDetector),
        Arc::new(DependencyDetector),
    ];
    let doc = scan_repository_detailed(
        &ScanConfig {
            root,
            max_file_size_bytes: 1024 * 1024,
            threads: 1,
        },
        &rules,
        &detectors,
    )
    .unwrap();
    let mut observed = BTreeMap::new();
    for f in &doc.legacy().findings {
        for a in &f.recommended_actions {
            if a.action_id != "reference.ruby-tls" || a.code_examples.is_empty() {
                continue;
            }
            let plan = doc.migration_guidance(&f.finding_id, a).unwrap();
            assert_eq!(plan.version_field, "project.library.ruby:openssl");
            observed.insert(f.location.file.clone(), plan.declared_version.clone());
        }
    }
    assert_eq!(
        observed,
        BTreeMap::from([
            (
                "exact/app.rb".into(),
                DeclaredVersion::AtOrAbove("4.0.0".into())
            ),
            ("old/app.rb".into(), DeclaredVersion::Below("3.3.0".into())),
            (
                "above/app.rb".into(),
                DeclaredVersion::AtOrAbove("4.0.1".into())
            ),
            ("constraint/app.rb".into(), DeclaredVersion::Unresolved),
            ("missing/app.rb".into(), DeclaredVersion::Missing),
        ])
    );
}

#[test]
fn ruby_server_native_p256_context_keeps_role_and_key_agreement_identity() {
    let source = "require 'openssl'\ncontext = OpenSSL::SSL::SSLContext.new\ncontext.groups = 'P-256'\nif secure\n context.cert = certificate\n context.key = private_key\n context.ssl_version = :TLSv1_2\n context.options = OpenSSL::SSL::SSLContext::DEFAULT_PARAMS[:options]\n context.ciphers = OpenSSL::SSL::SSLContext::DEFAULT_PARAMS[:ciphers]\n context.alpn_protocols = ['h2']\n server = OpenSSL::SSL::SSLServer.new(tcp, context)\nend\n";
    let conditional = format!(
        "require 'openssl'\nif secure\n{}\nend",
        source
            .strip_prefix("require 'openssl'\n")
            .unwrap()
            .replace("if secure\n", "")
            .strip_suffix("end\n")
            .unwrap()
    );
    assert_eq!(
        known(&inspect(
            "rb",
            &conditional.replace("\ncontext", "\n  context")
        )),
        1,
        "conditional context must not require changing the plain application path"
    );
    let split = "require 'openssl'\nif secure\n context = OpenSSL::SSL::SSLContext.new\nelse\n context.groups = 'P-256'\nend";
    assert_eq!(known(&inspect("rb", split)), 0);
    let out = inspect("rb", source);
    assert_eq!(known(&out), 1, "{:?}", out.source_occurrences());
    let p = out.source_occurrences()[0].premises();
    assert_eq!(p["occurrence.algorithm_ref"], "curve:p-256");
    for text in [
        source.replace("require 'openssl'", "require \"openssl\""),
        source.replace("require 'openssl'", "require('openssl')"),
        source.replace("SSLContext.new", "SSLContext.new()"),
        source.replace("SSLContext.new", "SSLContext . new( # comment\n)"),
        source.replace("context.groups", "context . groups"),
        source.replace("context", "transport_policy"),
    ] {
        assert_eq!(known(&inspect("rb", &text)), 1, "{text}");
    }
    for text in [
        source.replace("SSLContext.new", "OtherContext.new"),
        source.replace("require 'openssl'", "loader.require('openssl')"),
        source.replace("require 'openssl'", "require(dynamic)"),
        source.replace("require 'openssl'", "require('openssl', other)"),
        source.replace("SSLContext.new", "SSLContext.new(dynamic)"),
        source.replace("SSLContext.new", "SSLContext.new { |c| foreign(c) }"),
        source.replace(
            "SSLServer.new(tcp, context)",
            "OtherServer.new(tcp, context)",
        ),
        source.replace(
            "context.groups = 'P-256'",
            "context = other\ncontext.groups = 'P-256'",
        ),
        format!("OpenSSL = Other\n{source}"),
        source.replace("context.groups = 'P-256'", "context.groups = dynamic"),
        source.replace(
            "context.groups = 'P-256'",
            "context.groups = 'X25519MLKEM768'",
        ),
        source.replace(
            "context.groups = 'P-256'",
            "other(context)\ncontext.groups = 'P-256'",
        ),
        source.replace(
            "context.cert = certificate",
            "context.define_singleton_method(:groups=) { |x| }",
        ),
        source.replace(
            "context.cert = certificate",
            "OpenSSL::SSL::SSLContext::DEFAULT_PARAMS[:options] = unsafe_options",
        ),
        source.replace(
            "context.cert = certificate",
            "params = OpenSSL::SSL::SSLContext::DEFAULT_PARAMS",
        ),
        source.replace(
            "context.cert = certificate",
            "klass = OpenSSL::SSL::SSLServer",
        ),
        source.replace(
            "context.cert = certificate",
            "OpenSSL::SSL::SSLServer.singleton_class",
        ),
        source.replace(
            "context.groups = 'P-256'",
            "klass = OpenSSL::SSL::SSLContext\ncontext.groups = 'P-256'",
        ),
    ] {
        assert_eq!(known(&inspect("rb", &text)), 0, "{text}");
    }
}
