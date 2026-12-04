//! v0.6 data minimization acceptance using synthetic material and public fixtures.
use serde_json::Value;
use std::{fs, path::Path, process::Command};

#[test]
fn secret_files_are_excluded_and_public_crypto_survives_in_every_export() {
    let root = std::env::temp_dir().join(format!("pqc-private-retirement-{}", std::process::id()));
    let input = root.join("input");
    fs::create_dir_all(&input).unwrap();
    let excluded = [
        "id_rsa",
        "id_ed25519",
        "ssh_host_rsa_key",
        "privkey.pem",
        "private-key.der",
        "server.KEY",
        "key.pkcs8",
        "putty.ppk",
        "bundle.p12",
        "bundle.PFX",
        "store.pkcs12",
        "store.jks",
        "store.jceks",
        "store.bcfks",
        "store.keystore",
        "server.keytab",
        "store.bks",
        "key.pvk",
        "key.snk",
        "private.asc",
        "secring.gpg",
    ];
    for name in excluded {
        fs::write(input.join(name), "-----BEGIN PRIVATE KEY-----\nRETIREMENT_SECRET_CANARY RS256\n-----END PRIVATE KEY-----\n").unwrap();
    }
    // Unknown/mixed names may be read; keep their source excerpts protected.
    fs::write(input.join("embedded.txt"), "RS256\n-----BEGIN EC PRIVATE KEY-----\nRETIREMENT_EMBEDDED_CANARY\n-----END EC PRIVATE KEY-----\n").unwrap();
    fs::write(input.join("api.py"), "from cryptography.hazmat.primitives.asymmetric import rsa\nkey = rsa.generate_private_key(public_exponent=65537, key_size=2048)\n").unwrap();
    fs::write(
        input.join("sshd_config"),
        "HostKey /etc/ssh/ssh_host_rsa_key\n",
    )
    .unwrap();
    fs::write(
        input.join("id_rsa.pub"),
        "ssh-rsa SYNTHETIC_PUBLIC_KEY_REFERENCE\n",
    )
    .unwrap();
    fs::write(
        input.join("credential.conf"),
        "RS256\npassword = 'RETIREMENT_CREDENTIAL_CANARY'\n",
    )
    .unwrap();
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    fs::copy(
        workspace.join("crates/pqc_scan_detectors/tests/fixtures/certificates/rsa2048.der"),
        input.join("public.der"),
    )
    .unwrap();
    for lang in ["en", "ja"] {
        for expand in [false, true] {
            let out = root.join(format!("{lang}-{expand}"));
            let mut command = Command::new(env!("CARGO_BIN_EXE_pqc-scan"));
            command
                .arg("scan")
                .arg(&input)
                .args([
                    "--format",
                    "all",
                    "--diagnostics",
                    "--inventory-json",
                    "--repository-scope",
                    "synthetic/retirement",
                    "--policy-profile",
                    "migration-review-v2",
                    "--cyclonedx-17",
                    "--lang",
                    lang,
                    "--out-dir",
                ])
                .arg(&out);
            command.arg("--rules-dir").arg(workspace.join("rules"));
            if expand {
                command.arg("--include-non-scannable");
            }
            let result = command.output().unwrap();
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            for bytes in [&result.stdout, &result.stderr] {
                assert!(!String::from_utf8_lossy(bytes).contains("CANARY"));
            }
            for entry in fs::read_dir(&out).unwrap() {
                let path = entry.unwrap().path();
                let text = fs::read_to_string(&path).unwrap();
                for forbidden in [
                    "CANARY",
                    "PRIVATE_KEY_RSA_HEADER",
                    "PRIVATE_KEY_PKCS8_HEADER",
                    "PRIVATE_KEY_OPENSSH_HEADER",
                    "CERT_P12_CONTAINER",
                    "incident.private-key-rotation",
                    "private_key_marker",
                ] {
                    assert!(!text.contains(forbidden), "{}: {forbidden}", path.display());
                }
            }
            let html = fs::read_to_string(out.join("report.html")).unwrap();
            assert!(html.contains(if lang == "ja" {
                "既知の秘密鍵ファイル・鍵ストア（常に読み込み前に除外）"
            } else {
                "known secret-key files and keystores (always excluded before reading)"
            }));
            let read_json = |name| -> Value {
                serde_json::from_slice(&fs::read(out.join(name)).unwrap()).unwrap()
            };
            let report = read_json("report.json");
            let findings = report["findings"].as_array().unwrap();
            for (file, rule) in [
                ("api.py", "TS_PY_RSA_USAGE"),
                ("sshd_config", "SSH_CONFIG_HOSTKEY_RSA"),
                ("id_rsa.pub", "SSH_AUTHORIZED_KEYS_RSA"),
                ("public.der", "CERT_RSA_2048"),
            ] {
                assert!(
                    findings
                        .iter()
                        .any(|f| f["location"]["file"] == file && f["rule_id"] == rule),
                    "{file}: {rule}"
                );
            }
            assert!(findings
                .iter()
                .all(|f| f["evidence"]["type"] != "private_key"));
            let diagnostics = read_json("diagnostics.json");
            for name in excluded {
                assert!(
                    diagnostics["diagnostics"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|d| d["file"] == name && d["code"] == "excluded_path"),
                    "{name}"
                );
                assert!(!findings.iter().any(|f| f["location"]["file"] == name));
            }
            assert_eq!(diagnostics["coverage"]["selected_files"], 6);
            assert_eq!(
                diagnostics["coverage"]["excluded_enumerated_files"],
                excluded.len()
            );
            let native = read_json("scan.inventory.v1.json");
            assert!(native["assets"]
                .as_array()
                .unwrap()
                .iter()
                .any(|a| a["kind"] == "certificate"));
            assert!(native["assets"]
                .as_array()
                .unwrap()
                .iter()
                .any(|a| a["kind"] == "public_key"));
        }
    }
    fs::remove_dir_all(root).unwrap();
}
