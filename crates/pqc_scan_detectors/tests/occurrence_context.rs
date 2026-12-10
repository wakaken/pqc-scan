use pqc_scan_core::{Detector, ScannableFile};
use pqc_scan_detectors::{regex_detector::RegexDetector, tree_sitter_detector::TreeSitterDetector};
use pqc_scan_rules::RuleSet;
use std::path::Path;

fn rules() -> RuleSet {
    RuleSet::load_from_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules")).unwrap()
}
fn inspect(path: &str, text: &str, regex: bool) -> pqc_scan_core::DetectorOutcome {
    let file = ScannableFile::from_bytes(path.into(), text.as_bytes().to_vec());
    if regex {
        RegexDetector.detect_detailed(&file, &rules()).unwrap()
    } else {
        TreeSitterDetector.detect_detailed(&file, &rules()).unwrap()
    }
}
fn known(outcome: &pqc_scan_core::DetectorOutcome) -> Vec<&pqc_scan_knowledge::Premises> {
    outcome
        .source_occurrences()
        .iter()
        .map(|o| o.premises())
        .filter(|p| p.get("occurrence.binding").map(String::as_str) == Some("known"))
        .collect()
}

#[test]
fn imported_calls_keep_distinct_operations_without_executing_source() {
    for ext in ["js", "ts"] {
        let out = inspect(&format!("input.{ext}"), "import * as c from 'node:crypto'; const pair=c.generateKeyPairSync('rsa',{modulusLength:2048}); const s=c.createSign('SHA256'); s.sign(pair.privateKey);", false);
        let facts = known(&out);
        assert!(
            facts
                .iter()
                .any(|p| p.get("occurrence.api").map(String::as_str)
                    == Some("crypto.generateKeyPairSync")
                    && p["occurrence.operation"] == "generate_keypair"),
            "{facts:?}"
        );
        assert!(
            facts
                .iter()
                .any(
                    |p| p.get("occurrence.api").map(String::as_str) == Some("crypto.Sign.sign")
                        && p["occurrence.operation"] == "sign"
                        && p["occurrence.algorithm_ref"] == "alg:rsa"
                ),
            "{facts:?}"
        );
        assert!(facts
            .iter()
            .all(|p| p["occurrence.library"] == "node:crypto"));
    }
}

#[test]
fn node_signature_options_preserve_only_unambiguous_generated_key_provenance() {
    for ext in ["js", "ts"] {
        for (options, expected) in [
            (
                "{key: pair.privateKey, padding: c.constants.RSA_PKCS1_PSS_PADDING}",
                true,
            ),
            ("{'key': pair.privateKey}", true),
            ("{\"key\": pair.privateKey}", true),
            (
                "{key: pair.privateKey, 'padding': c.constants.RSA_PKCS1_PSS_PADDING}",
                true,
            ),
            ("{key: pair.privateKey, 'key': other}", false),
            (r"{key: pair.privateKey, k\u0065y: other}", false),
            (r"{key: pair.privateKey, 'k\u0065y': other}", false),
            ("{key: pair.privateKey, get padding() { return 6 }}", false),
            ("{key: pair.privateKey, set padding(v) {} }", false),
            ("{key: other}", false),
            ("{key: {key: pair.privateKey}}", false),
            ("{key: pair.privateKey, ...other}", false),
            ("{...other, key: pair.privateKey}", false),
            ("{key: pair.privateKey, key: other}", false),
            ("{get key() { return pair.privateKey }}", false),
            ("{[name]: pair.privateKey}", false),
        ] {
            let source = format!("import * as c from 'node:crypto'; const pair=c.generateKeyPairSync('rsa',{{modulusLength:2048}}); const s=c.createSign('SHA256'); s.sign({options});");
            let out = inspect(&format!("input.{ext}"), &source, false);
            let has_rsa_sign = known(&out).iter().any(|p| {
                p.get("occurrence.api").map(String::as_str) == Some("crypto.Sign.sign")
                    && p.get("occurrence.algorithm_ref").map(String::as_str) == Some("alg:rsa")
            });
            assert_eq!(has_rsa_sign, expected, "{ext}: {options}");
            let verify_source = source
                .replace("createSign", "createVerify")
                .replace("s.sign(", "s.verify(")
                .replace("pair.privateKey", "pair.publicKey");
            let verify_out = inspect(&format!("input.{ext}"), &verify_source, false);
            assert_eq!(
                known(&verify_out).iter().any(|p| {
                    p.get("occurrence.api").map(String::as_str) == Some("crypto.Verify.verify")
                        && p.get("occurrence.algorithm_ref").map(String::as_str) == Some("alg:rsa")
                }),
                expected,
                "verify {ext}: {options}"
            );
            for mutation in ["pair.privateKey = other;", "pair = other;"] {
                let changed = source.replace("s.sign(", &format!("{mutation} s.sign("));
                let changed_out = inspect(&format!("input.{ext}"), &changed, false);
                assert!(
                    !known(&changed_out)
                        .iter()
                        .any(|p| p.get("occurrence.api").map(String::as_str)
                            == Some("crypto.Sign.sign")),
                    "{changed}"
                );
            }
        }
    }
}

#[test]
fn names_comments_strings_shadowing_and_dependencies_never_become_calls() {
    for source in [
        "// c.generateKeyPairSync('rsa')\nconst label='RSA';",
        "const c={generateKeyPairSync(x){return x}}; c.generateKeyPairSync('rsa');",
        "import * as c from 'node:crypto'; function f(c){c.generateKeyPairSync('rsa');}",
        "import * as c from 'node:crypto'; const text=\"c.generateKeyPairSync('rsa')\";",
        "import * as c from 'node:crypto'; c=other; c.generateKeyPairSync('rsa');",
    ] {
        assert!(
            known(&inspect("input.js", source, false)).is_empty(),
            "{source}"
        );
    }
    assert!(known(&inspect(
        "package.json",
        r#"{"dependencies":{"crypto":"1.0.0"}}"#,
        false
    ))
    .is_empty());
}

#[test]
fn python_and_c_operations_are_bound_to_selected_api_not_algorithm_guess() {
    let cpp = inspect(
        "input.cpp",
        "#include <openssl/rsa.h>\nvoid f(RSA *key){::RSA_sign(0,0,0,0,0,key);}",
        false,
    );
    assert!(known(&cpp)
        .iter()
        .any(|p| p.get("occurrence.operation").map(String::as_str) == Some("sign")));
    let python = inspect("input.py", "from cryptography.hazmat.primitives.asymmetric import mldsa\nk = mldsa.MLDSA44PrivateKey.generate()\n", false);
    assert!(known(&python)
        .iter()
        .any(|p| p["occurrence.library"] == "cryptography"
            && p["occurrence.operation"] == "generate_keypair"));
    let c = inspect("input.c", "#include <openssl/rsa.h>\nvoid f(RSA *key){RSA_sign(0,0,0,0,0,key); RSA_verify(0,0,0,0,0,key);}", false);
    assert!(
        known(&c)
            .iter()
            .any(|p| p.get("occurrence.operation").map(String::as_str) == Some("sign")),
        "{:?}",
        known(&c)
    );
    assert!(
        known(&c)
            .iter()
            .any(|p| p.get("occurrence.operation").map(String::as_str) == Some("verify")),
        "{:?}",
        known(&c)
    );
}

#[test]
fn directives_require_actual_syntax_role_and_unambiguous_scope() {
    for (path, role) in [("ssh_config", "client"), ("sshd_config", "server")] {
        let out = inspect(path, "KexAlgorithms diffie-hellman-group1-sha1\n", true);
        assert!(
            known(&out).iter().any(|p| p["occurrence.role"] == role
                && p["occurrence.directive"] == "KexAlgorithms"
                && p["occurrence.operation"] == "configure_ssh_kex"
                && p["occurrence.purpose"] == "ssh_key_agreement"),
            "{:?}",
            known(&out)
        );
        for text in [
            "# KexAlgorithms diffie-hellman-group1-sha1\n",
            "Include other\nKexAlgorithms diffie-hellman-group1-sha1\n",
            "Match all\nKexAlgorithms diffie-hellman-group1-sha1\n",
            "Host *\nKexAlgorithms diffie-hellman-group1-sha1\n",
            "KexAlgorithms ${value},diffie-hellman-group1-sha1\n",
            "KexAlgorithms +diffie-hellman-group1-sha1\n",
            "Banner diffie-hellman-group1-sha1\n",
        ] {
            assert!(
                known(&inspect(path, text, true)).is_empty(),
                "{path} {text}"
            );
        }
    }
    assert!(known(&inspect(
        "notes.txt",
        "KexAlgorithms diffie-hellman-group1-sha1\n",
        true
    ))
    .is_empty());
    let nginx = inspect(
        "nginx.conf",
        "http {\nserver {\nssl_protocols TLSv1.1;\n}\n}\n",
        true,
    );
    assert!(
        known(&nginx)
            .iter()
            .any(|p| p["occurrence.format"] == "nginx" && p["occurrence.role"] == "tls_server"),
        "{:?}",
        known(&nginx)
    );
    for text in [
        "ssl_protocols TLSv1.1;\n",
        "http {\nserver {\ninclude other;\nssl_protocols TLSv1.1;\n}\n}\n",
        "http {\nserver {\n# ssl_protocols TLSv1.1;\n}\n}\n",
    ] {
        assert!(
            known(&inspect("nginx.conf", text, true)).is_empty(),
            "{text}"
        );
    }
}

fn test_knowledge() -> std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot> {
    use serde_json::json;
    test_knowledge_for(
        "TS_NODE_RSA_USAGE",
        vec![
            json!({"operator":"equal","field":"occurrence.kind","value":"api_call_reference"}),
            json!({"operator":"equal","field":"occurrence.operation","value":"sign"}),
            json!({"operator":"equal","field":"project.runtime.node.kind","value":"exact_declaration"}),
            json!({"operator":"equal","field":"project.runtime.node.declared_version","value":"25.9.0"}),
        ],
    )
}
fn test_knowledge_for(
    rule: &str,
    conditions: Vec<serde_json::Value>,
) -> std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot> {
    use serde_json::json;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../knowledge");
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("manifest.json")).unwrap()).unwrap();
    let mut files: std::collections::BTreeMap<String, Vec<u8>> = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            let path = f["path"].as_str().unwrap();
            (path.into(), std::fs::read(root.join(path)).unwrap())
        })
        .collect();
    let path = "curated/detection/occurrence-context.yml";
    let mut rows: Vec<serde_json::Value> = serde_json::from_slice(&files[path]).unwrap();
    let evidence = rows
        .iter()
        .find(|r| r["body"]["kind"] == "detection")
        .unwrap()["evidence"]
        .clone();
    let mut add = |id: &str, body: serde_json::Value| {
        rows.push(json!({"id":id,"verification":"verified","reviewed_by":"synthetic-test-only","reviewed_at":"2026-12-06","evidence":evidence,"valid_from":null,"valid_until":null,"supersedes":[],"body":body}))
    };
    add(
        "action:occurrence-probe",
        json!({"kind":"message","action_id":"test.occurrence","language":"en","fields":{"title":"Synthetic scoped declaration probe","rationale":"Test only; no replacement code","priority":"advisory","output_id":"test.occurrence"},"steps":[],"references":[]}),
    );
    add(
        "guidance:occurrence-probe",
        json!({"kind":"recommendation","match_field":"finding.rule_id","match_value":rule,"when":conditions,"order":1,"terminal":false,"action_ref":"action:occurrence-probe"}),
    );
    files.insert(path.into(), serde_json::to_vec(&rows).unwrap());
    for entry in manifest["files"].as_array_mut().unwrap() {
        let name = entry["path"].as_str().unwrap();
        entry["sha256"] = json!(pqc_scan_knowledge::sha256(&files[name]));
    }
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    std::sync::Arc::new(pqc_scan_knowledge::KnowledgeSnapshot::from_files(files).unwrap())
}

#[test]
fn pipeline_uses_exact_scoped_facts_and_retains_legacy_output_and_assurance() {
    use pqc_scan_core::{scan_repository_native, NativeOptions, ScanConfig};
    use pqc_scan_detectors::dependency_detector::DependencyDetector;
    use std::sync::Arc;
    let root = std::env::temp_dir().join(format!(
        "pqc-task093-engine-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(root.join("child")).unwrap();
    std::fs::write(
        root.join("package.json"),
        r#"{"engines":{"node":"25.9.0"}}"#,
    )
    .unwrap();
    std::fs::write(
        root.join("child/package.json"),
        r#"{"engines":{"node":"24.0.0"}}"#,
    )
    .unwrap();
    let source="import * as c from 'node:crypto'; const pair=c.generateKeyPairSync('rsa',{modulusLength:2048}); const s=c.createSign('SHA256'); s.sign(pair.privateKey);";
    std::fs::write(root.join("app.js"), source).unwrap();
    std::fs::write(root.join("child/app.js"), source).unwrap();
    let config = ScanConfig {
        root: root.clone(),
        max_file_size_bytes: 2 * 1024 * 1024,
        threads: 1,
    };
    let detectors: Vec<Arc<dyn Detector>> = vec![
        Arc::new(TreeSitterDetector),
        Arc::new(RegexDetector),
        Arc::new(DependencyDetector),
    ];
    let original =
        scan_repository_native(&config, &rules(), &detectors, &NativeOptions::default()).unwrap();
    let custom_rules = rules().with_knowledge(test_knowledge());
    let result = scan_repository_native(
        &config,
        &custom_rules,
        &detectors,
        &NativeOptions::default(),
    )
    .unwrap();
    let selected: Vec<_> = result
        .legacy()
        .findings
        .iter()
        .filter(|f| {
            f.recommended_actions
                .iter()
                .any(|a| a.action_id == "test.occurrence")
        })
        .collect();
    assert!(!selected.is_empty());
    assert!(selected.iter().all(|f| f.location.file == "app.js"));
    for (left, right) in original
        .legacy()
        .findings
        .iter()
        .zip(&result.legacy().findings)
    {
        assert_eq!(left.finding_id, right.finding_id);
        assert_eq!(left.risk, right.risk);
        assert_eq!(left.confidence, right.confidence);
        assert_eq!(left.evidence.metadata, right.evidence.metadata);
    }
    // A nearer malformed or unsupported runtime declaration must block the root.
    for manifest in [
        r#"{"engines":{"node":25}}"#,
        r#"{"engines":{"node":"^25"}}"#,
        r#"{"engines":{"node":"25"}}"#,
        r#"{"engines":{"node":"25.9"}}"#,
        r#"{"engines":{"node":"025.9.0"}}"#,
        "{",
    ] {
        std::fs::write(root.join("child/package.json"), manifest).unwrap();
        let result = scan_repository_native(
            &config,
            &custom_rules,
            &detectors,
            &NativeOptions::default(),
        )
        .unwrap();
        assert!(result
            .legacy()
            .findings
            .iter()
            .filter(|f| f.location.file.starts_with("child/"))
            .all(|f| !f
                .recommended_actions
                .iter()
                .any(|a| a.action_id == "test.occurrence")));
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn actual_cargo_gem_and_nuget_declarations_use_admitted_package_identity() {
    use pqc_scan_core::{scan_repository_detailed, ScanConfig};
    use pqc_scan_detectors::dependency_detector::DependencyDetector;
    use serde_json::json;
    use std::sync::Arc;
    let fixtures=[
        ("package.json", r#"{"dependencies":{"jsonwebtoken":"9.0.0"}}"#, "app.js", "import jwt from 'jsonwebtoken'; jwt.sign(payload,key,{algorithm:'RS256'});", "TS_NODE_JOSE_USAGE","jsonwebtoken","9.0.0"),
        ("Cargo.toml", "[package]\nname='test'\nversion='0.0.0'\n[dependencies]\nml-kem='=0.2.1'\n", "app.rs", "use ml_kem::MlKem768; fn f(){MlKem768::generate(&mut rng);}","PQC_RUST_API","ml_kem","0.2.1"),
        ("Gemfile", "gem 'openssl', '= 3.3.0'\n", "app.rb", "OpenSSL::Cipher.new('aes-256-cbc')\n", "API_RUBY_OPENSSL_CIPHER","ruby:openssl","3.3.0"),
        ("app.csproj", "<Project><ItemGroup><PackageReference Include='BouncyCastle.Cryptography' Version='[2.6.2]' /></ItemGroup></Project>", "app.cs", "using Org.BouncyCastle.Crypto.Generators; class A { void F(){ var x=new RsaKeyPairGenerator(); } }", "CSHARP_CRYPTO_API","BouncyCastle.Cryptography","2.6.2"),
    ];
    for (manifest_name, manifest, source_name, source, rule, library, version) in fixtures {
        let root = std::env::temp_dir().join(format!(
            "pqc-task093-declarations-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        std::fs::write(root.join(manifest_name), manifest).unwrap();
        std::fs::write(root.join(source_name), source).unwrap();
        let kb = test_knowledge_for(
            rule,
            vec![
                json!({"operator":"equal","field":"occurrence.library","value":library}),
                json!({"operator":"equal","field":format!("project.library.{library}.kind"),"value":"exact_declaration"}),
                json!({"operator":"equal","field":format!("project.library.{library}.declared_version"),"value":version}),
            ],
        );
        let config = ScanConfig {
            root: root.clone(),
            ..Default::default()
        };
        let rules = rules().with_knowledge(kb);
        let detectors: Vec<Arc<dyn Detector>> =
            vec![Arc::new(TreeSitterDetector), Arc::new(DependencyDetector)];
        let result = scan_repository_detailed(&config, &rules, &detectors).unwrap();
        assert!(
            result.legacy().findings.iter().any(|f| f
                .recommended_actions
                .iter()
                .any(|a| a.action_id == "test.occurrence")),
            "{manifest_name} {:?}",
            result
                .legacy()
                .findings
                .iter()
                .map(|f| (&f.rule_id, &f.location))
                .collect::<Vec<_>>()
        );
        // A non-exact declaration cannot borrow the positive version.
        let constraint = match manifest_name {
            "package.json" => manifest.replace("9.0.0", "^9.0.0"),
            "Cargo.toml" => manifest.replace("=0.2.1", "0.2.1"),
            "Gemfile" => manifest.replace("= 3.3.0", ">= 3.3.0"),
            _ => manifest.replace("[2.6.2]", "2.6.2"),
        };
        std::fs::write(root.join(manifest_name), constraint).unwrap();
        let result = scan_repository_detailed(&config, &rules, &detectors).unwrap();
        assert!(
            result.legacy().findings.iter().all(|f| !f
                .recommended_actions
                .iter()
                .any(|a| a.action_id == "test.occurrence")),
            "{manifest_name}"
        );
        if manifest_name == "Cargo.toml" {
            for unsupported in ["=00.2.1", "=0.2"] {
                std::fs::write(
                    root.join(manifest_name),
                    manifest.replace("=0.2.1", unsupported),
                )
                .unwrap();
                let result = scan_repository_detailed(&config, &rules, &detectors).unwrap();
                assert!(
                    result.legacy().findings.iter().all(|f| !f
                        .recommended_actions
                        .iter()
                        .any(|a| a.action_id == "test.occurrence")),
                    "{unsupported}"
                );
            }
        }
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn additional_handlers_and_secret_canaries_retain_only_known_public_facts() {
    for (path, source, library) in [
        (
            "app.php",
            "<?php openssl_sign($data,$signature,$key);",
            "php:openssl",
        ),
        (
            "app.js",
            "import jwt from 'jsonwebtoken'; jwt.sign(payload,key,{algorithm:'RS256'});",
            "jsonwebtoken",
        ),
        (
            "app.cs",
            "using System.Security.Cryptography; class A { void F(){ var key=RSA.Create(); } }",
            "dotnet",
        ),
        (
            "app.rs",
            "use ml_kem::MlKem768; fn f(){MlKem768::generate(&mut rng);}",
            "ml_kem",
        ),
        (
            "app.rb",
            "OpenSSL::Cipher.new('aes-256-cbc')",
            "ruby:openssl",
        ),
    ] {
        let out = inspect(path, source, false);
        assert!(
            known(&out)
                .iter()
                .any(|p| p["occurrence.library"] == library),
            "{path} {:?}",
            known(&out)
        );
    }
    let out = inspect(
        "app.php",
        "<?php openssl_sign('TASK093_SECRET_CANARY',$signature,$key);",
        false,
    );
    assert!(!format!("{:?}", out.source_occurrences()).contains("TASK093_SECRET_CANARY"));
    let source="import * as c from 'node:crypto'; const x='RSA'; const p=c.generateKeyPairSync('rsa',{modulusLength:2048});";
    let file = ScannableFile::from_bytes("input.js".into(), source.as_bytes().to_vec());
    let limited = TreeSitterDetector::with_budget(pqc_scan_detectors::DetectorBudget {
        max_ast_candidates: 0,
        ..Default::default()
    })
    .detect_detailed(&file, &rules())
    .unwrap();
    assert!(known(&limited).is_empty());
}

#[test]
fn java_reference_context_requires_exact_owned_factory_without_ambiguous_resolution() {
    let call = "java.security.Signature.getInstance(\"SHA256withRSA\")";
    let positive = format!("class C {{ void f() throws Exception {{ {call}; }} }}");
    let out = inspect("C.java", &positive, false);
    assert!(
        known(&out)
            .iter()
            .any(|p| p.get("occurrence.api").map(String::as_str)
                == Some("java.security.Signature.getInstance")
                && p["occurrence.operation"] == "prepare_signature"
                && p["occurrence.algorithm_ref"] == "alg:rsa"),
        "{:?}",
        known(&out)
    );
    for source in [
        format!("class C {{ Object java; void f() {{ {call}; }} }}"),
        format!("class C {{ void f(Object java) {{ {call}; }} }}"),
        format!("class C {{ void f() {{ Object java=null; {call}; }} }}"),
        format!("class java {{ void f() {{ {call}; }} }}"),
        format!("import other.java; class C {{ void f() {{ {call}; }} }}"),
        format!("import other.*; class C {{ void f() {{ {call}; }} }}"),
        format!("import static other.C.*; class C {{ void f() {{ {call}; }} }}"),
        format!("interface C extends Unknown {{ default void f() {{ {call}; }} }}"),
        format!("class C {{ Object c = new Unknown() {{ void f() {{ {call}; }} }}; }}"),
        format!("class C extends Unknown {{ void f() {{ {call}; }} }}"),
        format!("class C implements Unknown {{ void f() {{ {call}; }} }}"),
        format!("class C {{ void f() {{ // {call}\n }} }}"),
        "class C { void f() { Signature.getInstance(\"SHA256withRSA\"); } }".into(),
        "class C { void f() { java.security.Cipher.getInstance(\"RSA\"); } }".into(),
        "class C { void f() { java.security.Signature.getInstance(algorithm); } }".into(),
        format!("class C {{ void f( {{ {call}; }}"),
    ] {
        assert!(
            known(&inspect("C.java", &source, false)).is_empty(),
            "{source}"
        );
    }
}

#[test]
fn java_imports_and_provider_modes_choose_trustworthy_source_families() {
    for (imports, call, implementation, mode) in [
        ("import java.security.Signature;", "Signature.getInstance(\"SHA256withRSA\",\"SunRsaSign\")", "standard_jdk", "name"),
        ("", "java.security.Signature.getInstance(\"SHA256withRSA\",\"BC\")", "bouncycastle", "name"),
        ("import java.security.Signature; import org.bouncycastle.jce.provider.BouncyCastleProvider;", "Signature.getInstance(\"SHA256withRSA\",new BouncyCastleProvider())", "bouncycastle", "object"),
        ("", "java.security.Signature.getInstance(\"SHA256withRSA\",new org.bouncycastle.jce.provider.BouncyCastleProvider())", "bouncycastle", "object"),
        ("import java.security.Signature;", "Signature.getInstance(\"SHA256withRSA\")", "unknown", "default_selection"),
        ("", "java.security.Signature.getInstance(\"SHA256withRSA\",provider)", "unknown", "dynamic"),
    ] {
        let source = format!("{imports} class C {{ void f() throws Exception {{ {call}; }} }}");
        let out = inspect("C.java", &source, false);
        assert!(known(&out).iter().any(|p| p.get("occurrence.implementation").map(String::as_str) == Some(implementation)
            && p.get("occurrence.provider_mode").map(String::as_str) == Some(mode)), "{source}: {:?}", known(&out));
        assert!(known(&out).iter().all(|p| !p.contains_key("provider.loaded")));
    }
    for source in [
        "import java.security.Signature; class C { void f(Object Signature){ Signature.getInstance(\"SHA256withRSA\",\"BC\"); }}",
        "import other.Signature; class C { void f(){ Signature.getInstance(\"SHA256withRSA\",\"BC\"); }}",
        "import java.security.Signature; import other.Signature; class C { void f(){ Signature.getInstance(\"SHA256withRSA\",\"BC\"); }}",
        "class Signature { void f(){ Signature.getInstance(\"SHA256withRSA\",\"BC\"); }}",
        "class C { void f(){ java.security.Signature.getInstance(\"SHA256withRSA\",\"BC\",\"extra\"); }}",
        "class C { void f(){ java.security.Signature.getInstance(\"SHA256withRSA\",new org.bouncycastle.jce.provider.BouncyCastleProvider(1)); }}",
        "import java.security.Signature; class C { void f(){ Object x = Signature -> Signature.getInstance(\"SHA256withRSA\",\"BC\"); }}",
        "class C { void f(){ Object x = java -> java.security.Signature.getInstance(\"SHA256withRSA\",\"BC\"); }}",
        "import java.security.Signature; class C { void f(){ for (var Signature : values) { Signature.getInstance(\"SHA256withRSA\",\"BC\"); } }}",
    ] {
        assert!(known(&inspect("C.java", source, false)).is_empty(), "{source}");
    }
}

#[test]
fn node_webcrypto_generation_enriches_existing_key_size_finding_only() {
    let object =
        "{name:'RSA-PSS',modulusLength:2048,publicExponent:new Uint8Array([1,0,1]),hash:'SHA-256'}";
    for ext in ["js", "ts"] {
        for prefix in [
            "const {webcrypto}=require('node:crypto');",
            "import {webcrypto} from 'node:crypto';",
        ] {
            let source = format!("{prefix} async function f() {{ return webcrypto.subtle.generateKey({object},false,['sign','verify']); }}");
            let out = inspect(&format!("app.{ext}"), &source, false);
            assert_eq!(out.detections().len(), 1, "{source}");
            assert_eq!(out.detections()[0].rule_id, "TS_RSA_KEY_SIZE_LITERAL");
            assert!(
                known(&out)
                    .iter()
                    .any(|p| p["occurrence.library"] == "node:webcrypto"
                        && p["occurrence.operation"] == "generate_keypair"
                        && p["occurrence.purpose"] == "signature"),
                "{source}: {:?}",
                known(&out)
            );
        }
        for source in [
            format!("async function f() {{ return crypto.subtle.generateKey({object},false,['sign','verify']); }}"),
            format!("const {{webcrypto}}=require('node:crypto'); function f(webcrypto) {{ return webcrypto.subtle.generateKey({object},false,['sign','verify']); }}"),
            format!("const {{webcrypto}}=require('node:crypto'); webcrypto=other; webcrypto.subtle.generateKey({object},false,['sign','verify']);"),
            format!("const {{webcrypto}}=require('node:crypto'); webcrypto.subtle.generateKey({},false,['encrypt','decrypt']);", object.replace("RSA-PSS", "RSA-OAEP")),
            format!("const {{webcrypto}}=require('node:crypto'); webcrypto.subtle.generateKey({},false,['sign','verify']);", object.replace("name:'RSA-PSS'", r"name:'RSA-PSS',n\u0061me:'ECDSA'")),
            format!("const {{webcrypto}}=require('node:crypto'); webcrypto.subtle.generateKey({},false,['sign','verify']);", object.replace("name:'RSA-PSS'", r"name:'RSA-PSS','n\u0061me':'ECDSA'")),
        ] {
            assert!(!known(&inspect(&format!("app.{ext}"), &source, false)).iter().any(|p| p.get("occurrence.library").map(String::as_str) == Some("node:webcrypto")), "{source}");
        }
    }
}

#[test]
fn webcrypto_nested_mutation_and_algorithm_overrides_keep_existing_hits_but_not_known_context() {
    let object =
        "{name:'RSA-PSS',modulusLength:2048,publicExponent:new Uint8Array([1,0,1]),hash:'SHA-256'}";
    let prefix = "const {webcrypto}=require('node:crypto');";
    for mutate in [
        "webcrypto.subtle.generateKey=fake;",
        "webcrypto['subtle'].generateKey=fake;",
        "const s=webcrypto.subtle; s.generateKey=fake;",
        "const other=webcrypto; other.subtle.generateKey=fake;",
        "delete webcrypto.subtle.generateKey;",
    ] {
        let source = format!(
            "{prefix}{mutate} webcrypto.subtle.generateKey({object},false,['sign','verify']);"
        );
        let out = inspect("app.js", &source, false);
        assert!(!out.detections().is_empty(), "{source}");
        assert!(
            !known(&out)
                .iter()
                .any(|p| p.get("occurrence.library").map(String::as_str) == Some("node:webcrypto")),
            "{source}"
        );
    }
    for object in [
        "{modulusLength:2048,name:'RSA-PSS','name':'RSA-OAEP'}",
        "{modulusLength:2048,name:'RSA-PSS',[key]:'RSA-OAEP'}",
        "{modulusLength:2048,name:'RSA-PSS',...other}",
    ] {
        let source =
            format!("{prefix} webcrypto.subtle.generateKey({object},false,['sign','verify']);");
        let out = inspect("app.js", &source, false);
        assert!(!out.detections().is_empty(), "{source}");
        assert!(
            !known(&out)
                .iter()
                .any(|p| p.get("occurrence.library").map(String::as_str) == Some("node:webcrypto")),
            "{source}"
        );
    }
    let source=format!("{prefix} process.exitCode=0; webcrypto.subtle.generateKey({object},false,['sign','verify']);");
    assert!(known(&inspect("app.js", &source, false))
        .iter()
        .any(|p| p.get("occurrence.library").map(String::as_str) == Some("node:webcrypto")));
}

#[test]
fn php_native_locally_generated_rsa_signature_has_concrete_routing_identity() {
    let out = inspect("input.php", "<?php class Example { function sign() { $key = openssl_pkey_new(['private_key_bits'=>2048,'private_key_type'=>OPENSSL_KEYTYPE_RSA]); $data='example'; openssl_sign($data, $signature, $key, 'sha256'); } }", false);
    let facts = known(&out);
    assert!(
        facts.iter().any(
            |p| p.get("occurrence.api").map(String::as_str) == Some("openssl_sign")
                && p.get("occurrence.algorithm_ref").map(String::as_str) == Some("alg:rsa")
                && p.get("occurrence.purpose").map(String::as_str) == Some("signature")
        ),
        "{facts:?}"
    );
}

#[test]
fn php_native_recipe_requires_known_rsa_signature_and_preserves_unknown_cases() {
    use pqc_scan_core::{scan_repository_detailed, ScanConfig};
    use std::sync::Arc;
    let root =
        std::env::temp_dir().join(format!("pqc-php-native-selection-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let source="<?php $key=openssl_pkey_new(['private_key_type'=>OPENSSL_KEYTYPE_RSA]); openssl_sign('message',$sig,$key,OPENSSL_ALGO_SHA256);";
    for (text, expected) in [
        (source.to_string(), true),
        (
            "<?php openssl_sign('message',$sig,$unknown,OPENSSL_ALGO_SHA256);".into(),
            false,
        ),
        (
            source.replace("OPENSSL_KEYTYPE_RSA", "OPENSSL_KEYTYPE_EC"),
            false,
        ),
        (
            format!(
                "<?php function openssl_sign($a,$b,$c,$d) {{}} {}",
                source.strip_prefix("<?php ").unwrap()
            ),
            false,
        ),
        (
            source.replace(
                "openssl_sign('message',$sig,$key,OPENSSL_ALGO_SHA256)",
                "openssl_public_encrypt('message',$sig,$key)",
            ),
            false,
        ),
    ] {
        let file = root.join("app.php");
        std::fs::write(&file, text).unwrap();
        let detectors: Vec<Arc<dyn Detector>> = vec![Arc::new(TreeSitterDetector)];
        let doc = scan_repository_detailed(
            &ScanConfig {
                root: file,
                threads: 1,
                ..Default::default()
            },
            &rules(),
            &detectors,
        )
        .unwrap();
        let concrete = doc
            .legacy()
            .findings
            .iter()
            .flat_map(|f| &f.recommended_actions)
            .any(|a| a.action_id == "reference.php-openssl-mldsa" && !a.code_examples.is_empty());
        assert_eq!(
            concrete, expected,
            "known RSA sign is required; a digest name does not establish key type"
        );
    }
    std::fs::remove_dir_all(root).unwrap();
}
