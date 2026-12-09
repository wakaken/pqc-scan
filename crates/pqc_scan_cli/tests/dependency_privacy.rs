use std::{path::Path, process::Command};
#[test]
fn dependency_locator_credentials_are_omitted_from_all_outputs_and_stderr() {
    let root = std::env::temp_dir().join(format!("pqc027-private-{}", std::process::id()));
    std::fs::create_dir_all(root.join("input")).unwrap();
    std::fs::write(root.join("input/Cargo.toml"),"[dependencies]\nopenssl = { git = \"https://TOKEN_CANARY@credentials.invalid/private\", version = \"1.2\" }\nring = { path = \"../PUBLIC_LOCAL_PATH\", version = \"0.17\" }\n").unwrap();
    std::fs::write(root.join("input/package.json"),
        r#"{"dependencies":{"openssl":"1.2.3"},"publishConfig":{"registry":"https:\u002f\u002fTOKEN_CANARY@credentials.invalid"}}"#).unwrap();
    std::fs::write(root.join("input/pom.xml"), r#"<project><dependencies><dependency><groupId>org.bouncycastle</groupId><artifactId>bcprov-jdk18on</artifactId><version>1.78.1</version></dependency></dependencies><properties><password><![CDATA[TOKEN_CANARY]]></password></properties></project>"#).unwrap();
    std::fs::write(root.join("input/composer.json"),r#"{"require":{"ext-openssl":"1.2.3"},"config":{"github-oauth":{"github.com":"TOKEN_CANARY"}}}"#).unwrap();
    std::fs::write(
        root.join("input/Gemfile"),
        "source 'https://user:TOKEN_CANARY@gems.example.invalid'\ngem 'openssl', '=4.0.0'\n",
    )
    .unwrap();
    std::fs::write(root.join("input/pnpm-lock.yaml"),"credentials:\n  arbitrary: TOKEN_CANARY\nlockfileVersion: '9.0'\ndependencies:\n  openssl:\n    specifier: 1.2.3\n    version: 1.2.3\n").unwrap();
    let rules = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules");
    let output = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .arg("scan")
        .arg(root.join("input"))
        .args([
            "--format",
            "all",
            "--inventory-json",
            "--policy-profile",
            "migration-review-v2",
            "--diagnostics",
            "--rules-dir",
        ])
        .arg(rules)
        .arg("--out-dir")
        .arg(root.join("out"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!String::from_utf8_lossy(&output.stderr).contains("CANARY"));
    assert!(!String::from_utf8_lossy(&output.stdout).contains("CANARY"));
    for entry in std::fs::read_dir(root.join("out")).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains("TOKEN_CANARY"), "{}", path.display());
        if path.file_name().unwrap() == "dependency-sbom.json" {
            // Locator metadata remains intentionally omitted. Only the protected
            // source snapshot now retains normal paths/hosts for investigation.
            assert!(!text.contains("credentials.invalid"));
            assert!(!text.contains("PUBLIC_LOCAL_PATH"));
        }
    }
    let report: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("out/report.json")).unwrap()).unwrap();
    let source = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|f| f.get("source_snippet"))
        .map(|s| s.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        source.contains("PUBLIC_LOCAL_PATH")
            && source.contains("openssl")
            && source.contains("1.2.3")
    );
    assert!(!source.contains("masked-sensitive-file-content"));
    assert!(
        source.contains("org.bouncycastle")
            && source.contains("1.78.1")
            && source.contains("4.0.0")
    );
    for name in [
        "Cargo.toml",
        "package.json",
        "pom.xml",
        "composer.json",
        "Gemfile",
        "pnpm-lock.yaml",
    ] {
        assert!(
            report["findings"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["location"]["file"].as_str() == Some(name)
                    && f["source_snippet"].is_object()),
            "missing actual dependency source: {name}"
        );
    }

    let _ = std::fs::remove_dir_all(root);
}
