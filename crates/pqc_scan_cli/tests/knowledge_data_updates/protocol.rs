use super::*;
#[path = "../../../pqc_scan_core/tests/support/migration/mod.rs"]
#[allow(dead_code)]
mod runtime_fixture;

fn validate_receipt(out: &Path) -> Value {
    let trace: Value =
        serde_json::from_slice(&std::fs::read(out.join("scan.knowledge.v1.json")).unwrap())
            .unwrap();
    let schema: Value =
        serde_json::from_str(include_str!("../../../../schemas/knowledge-v1.schema.json")).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    assert!(
        validator.is_valid(&trace),
        "{:?}",
        validator.iter_errors(&trace).collect::<Vec<_>>()
    );
    let mut invalid_coverage = trace.clone();
    invalid_coverage["trace"]["coverage"] = json!("unregistered_probe_coverage");
    assert!(!validator.is_valid(&invalid_coverage));
    for (name, entry) in trace["artifacts"]["files"].as_object().unwrap() {
        let bytes = std::fs::read(out.join(name)).unwrap();
        assert_eq!(entry["bytes"], bytes.len());
        assert_eq!(entry["sha256"], pqc_scan_knowledge::sha256(&bytes));
    }
    trace
}

#[test]
fn same_executable_projects_selected_source_editions_without_legacy_fallback() {
    let f = Fixture::new();
    let root = &f.0;
    let input = root.join("offers.json");
    let bytes = serde_json::to_vec(&runtime_fixture::offers()).unwrap();
    std::fs::write(&input, &bytes).unwrap();
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let hash = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    let mut outputs = vec![];
    for (name, edition, verified) in [
        ("absent", None, true),
        ("a", Some("Synthetic edition A"), true),
        ("b", Some("Synthetic edition B"), true),
        ("draft", Some("Must not supply formal provenance"), false),
    ] {
        let mut rows = records();
        if let Some(edition) = edition {
            let mut r = record(
                "det:test-protocol-source",
                json!({"kind":"detection","channel":"source_reference","adapter":"lookup.v1","language":null,"key":"provenance.source:F09","target_ref":null,"values":{"edition":edition,"clause":"synthetic fixture1","uri":"https://example.invalid/source","scope_limit":"Synthetic projection, not production fact admission."},"rule":null,"message_ref":null}),
                false,
            );
            if !verified {
                r["verification"] = json!("draft");
            }
            rows.push(r);
        }
        let kb = root.join(format!("kb-{name}"));
        package(&kb, rows);
        let out = root.join(format!("out-{name}"));
        let p = Command::new(binary)
            .args(["assess"])
            .arg(&input)
            .args([
                "--input-format",
                "ssh-offers-v1",
                "--as-of",
                "2026-12-03T00:00:00Z",
                "--kb-dir",
            ])
            .arg(&kb)
            .arg("--out-dir")
            .arg(&out)
            .env("PQC_SCAN_NO_KB_CACHE", "1")
            .output()
            .unwrap();
        assert!(p.status.success(), "{}", String::from_utf8_lossy(&p.stderr));
        let v: Value = serde_json::from_slice(
            &std::fs::read(out.join("migration.assessment.v2.json")).unwrap(),
        )
        .unwrap();
        let trace = validate_receipt(&out);
        let source = v["sources"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == "F09");
        if let Some(edition) = edition.filter(|_| verified) {
            assert_eq!(source.unwrap()["edition"], edition);
            assert!(trace["trace"]["records"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["id"] == "det:test-protocol-source"));
        } else {
            assert!(
                source.is_none(),
                "missing/draft selected source must not borrow legacy RFC4253 text"
            );
        }
        assert_eq!(
            v["knowledge"]["sha256"],
            pqc_scan_knowledge::KnowledgeSnapshot::load(&kb)
                .unwrap()
                .digest()
        );
        outputs.push(v);
    }
    for v in &outputs[1..] {
        assert_eq!(outputs[0]["input"], v["input"]);
        assert_eq!(
            outputs[0]["targets"]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| t["id"].clone())
                .collect::<Vec<_>>(),
            v["targets"]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| t["id"].clone())
                .collect::<Vec<_>>()
        );
    }
    assert_eq!(
        hash,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
    assert_eq!(bytes, std::fs::read(&input).unwrap());
}

#[cfg(feature = "probe-ssh")]
#[test]
fn same_executable_adds_an_unauthenticated_ssh_offer_identity_and_receipt() {
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
        time::{Duration, Instant},
    };
    let f = Fixture::new();
    let root = &f.0;
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let hash = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    listener.set_nonblocking(true).unwrap();
    let server = thread::spawn(move || {
        for _ in 0..2 {
            let deadline = Instant::now() + Duration::from_secs(20);
            let mut stream = loop {
                match listener.accept() {
                    Ok((s, _)) => break s,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(Instant::now() < deadline);
                        thread::sleep(Duration::from_millis(2));
                    }
                    Err(e) => panic!("{e}"),
                }
            };
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            stream
                .set_write_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            stream.write_all(b"SSH-2.0-fixture_closure\r\n").unwrap();
            for n in 0..256 {
                let mut b = [0];
                stream.read_exact(&mut b).unwrap();
                if b[0] == b'\n' {
                    break;
                }
                assert!(n < 255);
            }
            let mut length = [0; 4];
            stream.read_exact(&mut length).unwrap();
            let length = u32::from_be_bytes(length) as usize;
            assert!(length <= pqc_scan_probe_ssh::MAX_FRAME_BYTES);
            let mut client = vec![0; length];
            stream.read_exact(&mut client).unwrap();
            assert_eq!(client[1], 20);
            let p = pqc_scan_probe_ssh::encode_kexinit([0; 16]);
            let n = u32::from_be_bytes(p[17..21].try_into().unwrap()) as usize;
            let name = b"fixture-kex-closure-v1";
            let mut payload = p[..17].to_vec();
            payload.extend_from_slice(&(name.len() as u32).to_be_bytes());
            payload.extend_from_slice(name);
            payload.extend_from_slice(&p[21 + n..]);
            let mut padding = 8 - ((5 + payload.len()) % 8);
            if padding < 4 {
                padding += 8;
            }
            stream
                .write_all(&pqc_scan_probe_ssh::encode_packet(&payload, &vec![0; padding]).unwrap())
                .unwrap();
            let mut byte = [0];
            match stream.read(&mut byte) {
                Ok(0) => {}
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted
                    ) => {}
                other => panic!("unexpected client message after offer: {other:?}"),
            }
        }
    });
    for registered in [false, true] {
        let mut rows = records();
        if registered {
            rows.push(record("alg:test-kex",json!({"kind":"algorithm","name":"Fixture key exchange","family_ref":null,"upstream":null,"unmapped_reason":"Opaque synthetic test-only identity, not actual protocol support.","legacy":{"namespace":"named","identifier":"fixture-kex","purpose":"reference","parameters":{}},"components":[]}),false));
            rows.push(record("claim:test-kex-construction",json!({"kind":"assessment","subject_ref":"alg:test-kex","property":"construction","value":{"type":"text","value":"hybrid"},"when":[]}),false));
            rows.push(record("det:test-kex-binding",json!({"kind":"detection","channel":"protocol_identifier","adapter":"saved-protocol.v1","language":null,"key":"ssh.kex:fixture-kex-closure-v1","target_ref":"alg:test-kex","values":{},"rule":null,"message_ref":null}),false));
            rows.push(record("det:test-kex-origin",json!({"kind":"detection","channel":"protocol_identifier","adapter":"lookup.v1","language":null,"key":"probe.identity:ssh.kex:fixture-kex-closure-v1","target_ref":null,"values":{"provenance":"vendor_defined","reference":"https://example.invalid/fixture"},"rule":null,"message_ref":null}),false));
        }
        let kb = root.join(if registered { "kb-b" } else { "kb-a" });
        package(&kb, rows);
        let out = root.join(if registered { "out-b" } else { "out-a" });
        let p = Command::new(binary)
            .args(["probe", "ssh", "127.0.0.1", "--port"])
            .arg(port.to_string())
            .args(["--allow-cidr", "127.0.0.1/32", "--kb-dir"])
            .arg(&kb)
            .arg("--out-dir")
            .arg(&out)
            .env("PQC_SCAN_NO_KB_CACHE", "1")
            .output()
            .unwrap();
        assert!(p.status.success(), "{}", String::from_utf8_lossy(&p.stderr));
        let v: Value =
            serde_json::from_slice(&std::fs::read(out.join("probe.ssh-offers.v1.json")).unwrap())
                .unwrap();
        let candidate = &v["details"]["kex_candidates"][0];
        assert_eq!(candidate["name"], "fixture-kex-closure-v1");
        assert_eq!(
            candidate["construction"],
            if registered { "hybrid" } else { "unknown" }
        );
        assert_eq!(
            candidate["provenance"],
            if registered {
                "vendor_defined"
            } else {
                "unknown"
            }
        );
        assert_eq!(v["details"]["assurance"], "unauthenticated_advertisement");
        assert_eq!(v["outcome"], "completed");
        let receipt = validate_receipt(&out);
        assert_eq!(
            receipt["knowledge"]["sha256"],
            pqc_scan_knowledge::KnowledgeSnapshot::load(&kb)
                .unwrap()
                .digest()
        );
        if registered {
            assert!(receipt["trace"]["records"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["id"] == "claim:test-kex-construction"));
        }
    }
    server.join().unwrap();
    assert_eq!(
        hash,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
}
