use super::*;

#[test]
fn same_executable_registers_ruby_calls_without_printing_names_or_exposing_other_arguments() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let rules = root.join("rules");
    std::fs::create_dir(&input).unwrap();
    std::fs::create_dir(&rules).unwrap();
    for (file, source) in [
        (
            "use.rb",
            "payload = 'KB_REMEDIATION_SECRET_CANARY'\nFixture::PKey.make('Ed448', payload)\n",
        ),
        ("display.rb", "puts 'Ed448'\n"),
        ("quoted.rb", "puts \"Fixture::PKey.make('Ed448')\"\n"),
        (
            "shadow.rb",
            "Other, Fixture = values\nFixture::PKey.make('Ed448')\n",
        ),
    ] {
        std::fs::write(input.join(file), source).unwrap();
    }
    let pattern = "'Ed448'";
    std::fs::write(rules.join("test.yml"),serde_json::to_vec(&json!([{"id":"PQC_RUBY_API","kind":"tree_sitter","scope":"ruby","pattern":pattern,"category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":0.5,"migration_hint":"Review the API reference."}])).unwrap()).unwrap();
    let mut rows = records();
    rows.push(record("det:synthetic-ruby-handler",json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"PQC_RUBY_API","target_ref":null,"values":{"file":"ruby.yml","handler":"RubyPqc"},"message_ref":"action:synthetic-java-en","rule":{"id":"PQC_RUBY_API","kind":"tree_sitter","scope":"ruby","pattern":pattern}}),false));
    package(&root.join("a-kb"), rows.clone());
    rows.push(record("det:synthetic-ruby-call",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"ruby","key":"source.ruby.pqc_call:Fixture::PKey.make","target_ref":null,"values":{},"rule":null}),false));
    package(&root.join("b-kb"), rows);
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let hash = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    for variant in ["a", "b"] {
        let out = root.join(format!("{variant}-out"));
        scan(&input, &root.join(format!("{variant}-kb")), &rules, &out);
        let report: Value =
            serde_json::from_slice(&std::fs::read(out.join("report.json")).unwrap()).unwrap();
        assert_eq!(
            report["findings"].as_array().unwrap().len(),
            usize::from(variant == "b")
        );
        if variant == "b" {
            assert_eq!(report["findings"][0]["location"]["file"], "use.rb");
            assert_eq!(report["findings"][0]["evidence"]["match"], "'Ed448'");
            for path in std::fs::read_dir(&out)
                .unwrap()
                .map(|e| e.unwrap().path())
                .filter(|p| p.is_file())
            {
                assert!(
                    !String::from_utf8_lossy(&std::fs::read(&path).unwrap())
                        .contains("KB_REMEDIATION_SECRET_CANARY"),
                    "leak: {}",
                    path.display()
                );
            }
        }
    }
    assert_eq!(
        hash,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
}

#[test]
fn ruby_material_is_protected_even_when_algorithm_or_namespace_is_unresolved() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    std::fs::create_dir(&input).unwrap();
    for (file, source) in [
        ("dynamic.rb", "name = 'ML-DSA-65'\nOpenSSL::PKey.new_raw_private_key(name, 'KB_DYNAMIC_MATERIAL_CANARY')\n"),
        ("shadow.rb", "OpenSSL = Other\nOpenSSL::PKey.new_raw_private_key('ML-DSA-65', 'KB_SHADOW_MATERIAL_CANARY')\n"),
        ("alias.rb", "payload = 'KB_ALIAS_MATERIAL_CANARY'\nname = 'ML-DSA-65'\nOpenSSL::PKey.new_raw_private_key(name, payload)\n"),
        ("hash.rb", "payload = 'KB_HASH_MATERIAL_CANARY'\nname = 'ML-DSA-65'\nOpenSSL::PKey.new_raw_private_key(name, {material: payload})\n"),
    ] {std::fs::write(input.join(file), source).unwrap();}
    // The privacy pass must fail closed on resource boundaries too, following
    // aliases back to their initializer rather than masking only the call site.
    for (file, callee, extra_args, canary) in [
        (
            "many-args.rb",
            "OpenSSL::PKey.new_raw_private_key".to_owned(),
            "nil, ".repeat(256),
            "KB_MANY_ARGS_CANARY",
        ),
        (
            "long-receiver.rb",
            format!("{}::PKey.make", "A".repeat(4100)),
            String::new(),
            "KB_LONG_RECEIVER_CANARY",
        ),
        (
            "long-method.rb",
            format!("OpenSSL::PKey.{}", "m".repeat(129)),
            String::new(),
            "KB_LONG_METHOD_CANARY",
        ),
        (
            "long-key.rb",
            format!("{}::PKey.make", "A".repeat(520)),
            String::new(),
            "KB_LONG_KEY_CANARY",
        ),
    ] {
        std::fs::write(
            input.join(file),
            format!(
                "payload = '{canary}'\nname = 'ML-DSA-65'\n{callee}(name, {extra_args}payload)\n"
            ),
        )
        .unwrap();
    }
    let custom = root.join("regex-rules");
    std::fs::create_dir(&custom).unwrap();
    std::fs::write(custom.join("test.yml"), serde_json::to_vec(&json!([{"id":"STATIC_REFERENCE","kind":"regex","scope":"code","pattern":"ML-DSA-65","category":"CryptoAPI","severity":"info","risk":"quantum-uncertain","confidence":0.5,"migration_hint":"Review the static reference."}])).unwrap()).unwrap();
    for (variant, rules) in [
        (
            "default",
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../rules"),
        ),
        ("regex-only", custom),
    ] {
        let out = root.join(variant);
        let output = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
            .arg("scan")
            .arg(&input)
            .args(["--format", "all", "--inventory-json"])
            .arg("--rules-dir")
            .arg(&rules)
            .arg("--out-dir")
            .arg(&out)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let report: Value =
            serde_json::from_slice(&std::fs::read(out.join("report.json")).unwrap()).unwrap();
        let findings = report["findings"].as_array().unwrap();
        assert!(findings.iter().any(|f| f["rule_id"]
            == if variant == "default" {
                "PQC_STANDARD_REFERENCE"
            } else {
                "STATIC_REFERENCE"
            }));
        assert!(!findings.iter().any(|f| f["rule_id"] == "PQC_RUBY_API"));
        for path in std::fs::read_dir(&out)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.is_file())
        {
            let bytes = std::fs::read(&path).unwrap();
            for canary in [
                "KB_DYNAMIC_MATERIAL_CANARY",
                "KB_SHADOW_MATERIAL_CANARY",
                "KB_ALIAS_MATERIAL_CANARY",
                "KB_HASH_MATERIAL_CANARY",
                "KB_MANY_ARGS_CANARY",
                "KB_LONG_RECEIVER_CANARY",
                "KB_LONG_METHOD_CANARY",
                "KB_LONG_KEY_CANARY",
            ] {
                assert!(
                    !String::from_utf8_lossy(&bytes).contains(canary),
                    "{canary} material leaked in {}",
                    path.display()
                );
            }
        }
    }
}
