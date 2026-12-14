use super::*;
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    process::{Child, Stdio},
    time::{Duration, Instant},
};

struct WebSession {
    child: Child,
    host: String,
    prefix: String,
    reports: PathBuf,
    _cache: Fixture,
}
impl Drop for WebSession {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.reports);
    }
}
impl WebSession {
    fn start(root: &Path, kb: &Path, rules: &Path) -> Self {
        let cache = Fixture::new();
        let cache_path = cache.0.join("cache");
        let mut child = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
            .args([
                "serve",
                "--migration",
                "--port",
                "0",
                "--no-open",
                "--threads",
                "1",
                "--root",
            ])
            .arg(root)
            .arg("--kb-dir")
            .arg(kb)
            .arg("--rules-dir")
            .arg(rules)
            .env_remove("PQC_SCAN_NO_KB_CACHE")
            .env("PQC_SCAN_KB_CACHE_DIR", &cache_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut reader = BufReader::new(child.stdout.take().unwrap());
        let mut lines = Vec::new();
        for _ in 0..4 {
            let mut line = String::new();
            assert!(
                reader.read_line(&mut line).unwrap() > 0,
                "server did not start"
            );
            lines.push(line.trim().to_owned());
        }
        assert_eq!(lines[3], "Stop with Ctrl+C. Keep the session URL private.");
        let url = lines[0]
            .strip_prefix("pqc-scan local web UI: http://")
            .unwrap();
        let (host, prefix) = url.split_once('/').unwrap();
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        assert!(
            std::fs::read_dir(&cache_path).unwrap().any(|entry| {
                entry
                    .unwrap()
                    .path()
                    .extension()
                    .is_some_and(|ext| ext == "bin")
            }),
            "server startup must publish a reusable KB cache entry"
        );
        Self {
            _cache: cache,
            child,
            host: host.into(),
            prefix: format!("/{prefix}"),
            reports: lines[2].strip_prefix("Session reports: ").unwrap().into(),
        }
    }
    fn exchange(&self, method: &str, route: &str, body: &str) -> (u16, String) {
        self.exchange_token(method, route, body, None)
    }
    fn exchange_token(
        &self,
        method: &str,
        route: &str,
        body: &str,
        token: Option<&str>,
    ) -> (u16, String) {
        let extra = token
            .map(|token| format!("X-Pqc-Migration-Token: {token}\r\n"))
            .unwrap_or_default();
        let mut socket = TcpStream::connect(&self.host).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(20)))
            .unwrap();
        write!(socket, "{method} {}{route} HTTP/1.1\r\nHost: {}\r\nOrigin: http://{}\r\nContent-Type: application/json\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{body}", self.prefix, self.host, self.host, body.len()).unwrap();
        socket.shutdown(std::net::Shutdown::Write).unwrap();
        let mut bytes = Vec::new();
        socket
            .take(16 * 1024 * 1024)
            .read_to_end(&mut bytes)
            .unwrap();
        let split = bytes.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        let headers = std::str::from_utf8(&bytes[..split]).unwrap();
        let code = headers.split_whitespace().nth(1).unwrap().parse().unwrap();
        let mut body = bytes[split + 4..].to_vec();
        if headers
            .to_ascii_lowercase()
            .contains("transfer-encoding: chunked")
        {
            let mut result = Vec::new();
            let mut offset = 0;
            loop {
                let end = offset
                    + body[offset..]
                        .windows(2)
                        .position(|w| w == b"\r\n")
                        .unwrap();
                let size =
                    usize::from_str_radix(std::str::from_utf8(&body[offset..end]).unwrap(), 16)
                        .unwrap();
                if size == 0 {
                    break;
                }
                offset = end + 2;
                result.extend_from_slice(&body[offset..offset + size]);
                offset += size + 2;
            }
            body = result;
        }
        (code, String::from_utf8(body).unwrap())
    }
    fn json(&self, method: &str, route: &str, body: Value, code: u16) -> Value {
        let payload = body.to_string();
        let (actual, text) =
            self.exchange(method, route, if method == "GET" { "" } else { &payload });
        assert_eq!(actual, code, "{text}");
        serde_json::from_str(&text).unwrap()
    }
}

#[test]
fn web_session_freezes_selected_kb_and_emits_v2_from_v1_inventory() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(input.join("Example.java"), r#"import java.security.Signature; class Example { void f() throws Exception { Signature.getInstance("Ed448"); } }"#).unwrap();
    let kb = root.join("kb");
    let mut data = records();
    for (id, name, family) in [
        ("family:web-sign", "ML-DSA", None),
        ("family:web-other-sign", "SLH-DSA", None),
        ("family:web-kem", "ML-KEM", None),
        (
            "alg:web-generic-reference",
            "ML-DSA",
            Some("family:web-sign"),
        ),
        (
            "alg:web-sign-parameter",
            "ML-DSA-TEST-PARAMETER-A",
            Some("family:web-sign"),
        ),
    ] {
        data.push(record(id, json!({"kind":"algorithm","name":name,"family_ref":family,"upstream":null,"unmapped_reason":"Synthetic authoring catalog; not production knowledge.","legacy":{"namespace":if family.is_some() {"named"} else {"family"},"identifier":name,"purpose":"reference","parameters":{}},"components":[]}), false));
    }
    for (id, usage, candidates, when) in [
        (
            "migration:web-sign",
            "signature",
            json!(["family:web-sign", "family:web-other-sign"]),
            json!([]),
        ),
        (
            "migration:web-kem-unknown",
            "key_establishment",
            json!(["family:web-kem"]),
            json!([{"operator":"equal","field":"environment","value":"known"}]),
        ),
    ] {
        data.push(record(id, json!({"kind":"migration","from_ref":"alg:synthetic-ed448","use_case":usage,"candidate_refs":candidates,"requirements":[],"constraints":[],"action_ref":"action:synthetic-java-en","when":when}), false));
    }
    data.push(record("claim:web-standard", json!({"kind":"assessment","subject_ref":"alg:synthetic-ed448","property":"standards_restrictions","value":{"type":"texts","value":["synthetic_standards_note"]},"when":[]}), false));
    for (locale, description) in [
        ("en", "Frozen standards note from selected KB"),
        ("ja", "選択済みKBの標準上の確認事項"),
    ] {
        data.push(record(&format!("action:web-standard-{locale}"), json!({"kind":"message","action_id":"status.synthetic_standards_note","language":locale,"fields":{"description":description},"steps":[],"references":[]}), false));
    }
    package(&kb, data.clone());
    let rule_dir = root.join("rules");
    rules(&rule_dir, true);
    let initial = pqc_scan_knowledge::KnowledgeSnapshot::load(&kb)
        .unwrap()
        .digest()
        .to_owned();
    let frozen = root.join("frozen-trace-kb");
    package(&frozen, data.clone());
    assert_eq!(
        pqc_scan_knowledge::KnowledgeSnapshot::load(&frozen)
            .unwrap()
            .digest(),
        initial
    );
    let session = WebSession::start(root, &kb, &rule_dir);
    for record in &mut data {
        if record["id"] == "alg:web-sign-parameter" {
            record["body"]["name"] = json!("ML-DSA-TEST-PARAMETER-B");
            record["body"]["legacy"]["identifier"] = json!("ML-DSA-TEST-PARAMETER-B");
        }
        if record["id"]
            .as_str()
            .is_some_and(|id| id.starts_with("action:web-standard-"))
        {
            record["body"]["fields"]["description"] = json!("Later on-disk copy must not be read");
        }
    }
    package_edition(&kb, data, Some("3.4.5"));
    let replaced = pqc_scan_knowledge::KnowledgeSnapshot::load(&kb)
        .unwrap()
        .digest()
        .to_owned();
    assert_ne!(initial, replaced);
    let job = session.json("POST", "api/scan?path=input", Value::Null, 202);
    let id = job["id"].as_u64().unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let jobs = session.json("GET", "api/jobs", Value::Null, 200);
        let job = jobs["jobs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|j| j["id"] == id)
            .unwrap();
        if job["status"] != "running" {
            assert_eq!(job["status"], "ready", "{job}");
            break;
        }
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(20));
    }
    let receipt = session.json(
        "GET",
        &format!("reports/{id}/scan.knowledge.v2.json"),
        Value::Null,
        200,
    );
    assert_eq!(receipt["knowledge"]["sha256"], initial);
    let targets = session.json(
        "GET",
        &format!("api/migration/targets?job={id}&page=0"),
        Value::Null,
        200,
    );
    assert_eq!(
        targets["context_choices"]["candidates"]["signature"],
        json!(["ML-DSA"])
    );
    assert!(targets["context_choices"]["candidates"]
        .get("key_establishment")
        .is_none());
    assert_eq!(
        targets["context_choices"]["parameters"]["ML-DSA"],
        json!(["ML-DSA-TEST-PARAMETER-A"])
    );
    assert!(targets["context_choices"]["parameters"]
        .get("SLH-DSA")
        .is_none());
    let source_report: pqc_scan_core::model::ScanResult = serde_json::from_value(session.json(
        "GET",
        &format!("reports/{id}/report.json"),
        Value::Null,
        200,
    ))
    .unwrap();
    let as_of = (source_report.generated_at + Duration::from_secs(1))
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string();
    let preview = session.json(
        "POST",
        &format!("api/migration/preview?job={id}"),
        json!({"mode":"without_context","input_sha256":targets["input"]["sha256"],"as_of":as_of}),
        200,
    );
    let token = preview["token"].as_str().unwrap();
    session.json(
        "POST",
        &format!("api/migration/start?job={id}"),
        json!({"token":token,"language":"ja"}),
        200,
    );
    let deadline = Instant::now() + Duration::from_secs(30);
    let result = loop {
        let (code, body) = session.exchange_token(
            "GET",
            &format!("api/migration/progress?job={id}"),
            "",
            Some(token),
        );
        assert_eq!(code, 200, "{body}");
        let status: Value = serde_json::from_str(&body).unwrap();
        if status["status"] != "running" {
            assert_eq!(status["status"], "ready", "{status}");
            break status["result"].clone();
        }
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(result["json"]
        .as_str()
        .unwrap()
        .ends_with("migration.assessment.v2.json"));
    let assessment = session.json("GET", result["json"].as_str().unwrap(), Value::Null, 200);
    assert_eq!(assessment["version"], 2);
    assert_eq!(assessment["catalog"]["version"], "2.0.0");
    assert!(assessment["targets"]
        .as_array()
        .unwrap()
        .iter()
        .any(|target| target["technical"]["standards_restrictions"]
            .as_array()
            .is_some_and(|codes| codes.contains(&json!("synthetic_standards_note")))));
    assert!(assessment["targets"]
        .as_array()
        .unwrap()
        .iter()
        .all(|target| !target["technical"]["classical_concerns"]
            .as_array()
            .is_some_and(|codes| codes.contains(&json!("synthetic_standards_note")))));
    assert!(assessment.get("knowledge_words").is_none());
    assert_eq!(
        session
            .exchange(
                "GET",
                &format!("reports/{id}/migration.assessment.v1.json"),
                ""
            )
            .0,
        404
    );
    assert!(result["knowledge"]
        .as_str()
        .unwrap()
        .ends_with("migration.knowledge.v2.json"));
    assert_eq!(
        session
            .exchange(
                "GET",
                &format!("reports/{id}/migration.knowledge.v1.json"),
                ""
            )
            .0,
        404
    );
    let receipt = session.json(
        "GET",
        result["knowledge"].as_str().unwrap(),
        Value::Null,
        200,
    );
    assert_eq!(receipt["knowledge"]["sha256"], initial);
    assert_ne!(receipt["knowledge"]["sha256"], replaced);
    assert!(receipt["artifacts"]["files"]
        .as_object()
        .unwrap()
        .contains_key("migration.assessment.v2.json"));
    for record in ["action:web-standard-en", "action:web-standard-ja"] {
        assert!(trace_records(&receipt, root)
            .iter()
            .any(|r| r["id"] == record));
    }
    let html = session
        .exchange("GET", result["report"].as_str().unwrap(), "")
        .1;
    assert!(html.contains("migration-shared-data"));
    assert!(html.contains("Frozen standards note from selected KB"));
    assert!(html.contains("選択済みKBの標準上の確認事項"));
    assert!(!html.contains("Later on-disk copy must not be read"));
    let (status, markdown) =
        session.exchange("GET", &format!("reports/{id}/migration.assessment.md"), "");
    assert_eq!(status, 200);
    assert!(markdown.contains("選択済みKBの標準上の確認事項"));
    assert!(!markdown.contains("src:synthetic-ed448"));
    assert!(!markdown.contains("照合用ID"));
}
