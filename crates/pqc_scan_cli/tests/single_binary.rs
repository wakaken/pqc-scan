use serde_json::{json, Value};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "pqc-single-binary-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        for name in ["only", "work", "projects", "projects/project"] {
            fs::create_dir(root.join(name)).unwrap();
        }
        fs::copy(
            env!("CARGO_BIN_EXE_pqc-scan"),
            root.join("only").join(Self::name()),
        )
        .unwrap();
        fs::write(
            root.join("projects/project/main.rs"),
            "const ALG: &str = \"RS256\";\n",
        )
        .unwrap();
        fs::write(root.join("projects/project/plain.rs"), "fn main() {}\n").unwrap();
        // Ambient rules must not silently override the embedded default.
        fs::create_dir(root.join("work/rules")).unwrap();
        fs::write(root.join("work/rules/broken.yml"), "not: [valid").unwrap();
        Self(root)
    }
    fn name() -> String {
        format!("pqc-scan{}", std::env::consts::EXE_SUFFIX)
    }
    fn command(&self) -> Command {
        let mut command = Command::new(self.0.join("only").join(Self::name()));
        command.current_dir(self.0.join("work"));
        command.env("PQC_SCAN_NO_KB_CACHE", "1");
        command.env_remove("PQC_SCAN_KB_CACHE_DIR");
        command
    }
    fn success(&self, args: &[&str]) -> Output {
        let output = self.command().args(args).output().unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        output
    }
    fn scan(&self, name: &str, extra: &[&str]) -> Value {
        let output = self
            .command()
            .args(["scan"])
            .arg(self.0.join("projects/project"))
            .args([
                "--format",
                "all",
                "--inventory-json",
                "--repository-scope",
                "single-binary",
                "--out-dir",
            ])
            .arg(self.0.join(name))
            .args(extra)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&fs::read(self.0.join(name).join("report.json")).unwrap()).unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

#[test]
fn copied_executable_uses_embedded_data_and_matches_explicit_shipped_rules() {
    let f = Fixture::new();
    assert_eq!(fs::read_dir(f.0.join("only")).unwrap().count(), 1);
    let info: Value = serde_json::from_slice(&f.success(&["kb", "info"]).stdout).unwrap();
    assert_eq!(info["publication_admission"], "verified");
    let rules = repository().join("rules/default");
    let rules = rules.to_str().unwrap();
    assert_eq!(
        f.success(&["rules", "list"]).stdout,
        f.success(&["rules", "list", "--rules-dir", rules]).stdout
    );
    assert_eq!(
        f.success(&["rules", "show", "JWT_RS256"]).stdout,
        f.success(&["rules", "show", "JWT_RS256", "--rules-dir", rules])
            .stdout
    );
    let embedded = f.scan("embedded", &[]);
    let explicit = f.scan("explicit", &["--rules-dir", rules]);
    assert_eq!(embedded["findings"], explicit["findings"]);
    let findings = embedded["findings"].as_array().unwrap();
    assert!(!findings.is_empty());
    assert!(findings.iter().all(|r| r["location"]["file"] == "main.rs"));
    for file in [
        "report.html",
        "report.md",
        "report.sarif",
        "cbom.json",
        "scan.inventory.v1.json",
        "scan.knowledge.v2.json",
    ] {
        assert!(f.0.join("embedded").join(file).is_file(), "{file}");
    }
    let knowledge = repository().join("knowledge");
    let kb = knowledge.to_str().unwrap();
    let selected = f.scan("selected", &["--kb-dir", kb]);
    assert_eq!(selected["findings"], embedded["findings"]);
    assert_eq!(
        f.success(&["rules", "list", "--kb-dir", kb]).stdout,
        f.success(&["rules", "list"]).stdout
    );
    assert_eq!(
        f.success(&["rules", "show", "JWT_RS256", "--kb-dir", kb])
            .stdout,
        f.success(&["rules", "show", "JWT_RS256"]).stdout
    );
}

#[test]
fn explicit_overrides_are_used_and_invalid_data_never_falls_back() {
    let f = Fixture::new();
    let custom = f.0.join("custom");
    fs::create_dir(&custom).unwrap();
    fs::copy(
        repository().join("rules/default/jwt.yml"),
        custom.join("jwt.yml"),
    )
    .unwrap();
    let custom = custom.to_str().unwrap();
    let selected = f.success(&["rules", "list", "--rules-dir", custom]);
    assert_ne!(selected.stdout, f.success(&["rules", "list"]).stdout);
    assert!(String::from_utf8(selected.stdout)
        .unwrap()
        .contains("JWT_RS256"));
    for name in ["missing", "empty", "invalid"] {
        let path = f.0.join(name);
        if name != "missing" {
            fs::create_dir(&path).unwrap();
        }
        if name == "invalid" {
            fs::write(path.join("bad.yml"), "not: [valid").unwrap();
        }
        for args in [
            vec!["rules", "list"],
            vec!["rules", "show", "JWT_RS256"],
            vec!["scan", "../projects/project"],
            vec!["serve", "--port", "0", "--no-open", "--root", "../projects"],
        ] {
            if name == "empty" && args == ["rules", "list"] {
                let output = f.success(&["rules", "list", "--rules-dir", path.to_str().unwrap()]);
                assert!(String::from_utf8(output.stdout)
                    .unwrap()
                    .contains("rules loaded: 0"));
                continue;
            }
            let output = f
                .command()
                .args(args)
                .arg("--rules-dir")
                .arg(&path)
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(1));
            assert!(!output.stderr.is_empty());
        }
    }
    for args in [
        vec!["rules", "list"],
        vec!["rules", "show", "JWT_RS256"],
        vec!["scan", "../projects/project"],
        vec!["serve", "--port", "0", "--no-open", "--root", "../projects"],
    ] {
        let output = f
            .command()
            .args(args)
            .arg("--kb-dir")
            .arg(f.0.join("missing-kb"))
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(!output.stderr.is_empty());
    }
    assert!(!f.0.join("work/pqc-report").exists());
}

struct Server {
    child: Child,
    reports: Option<PathBuf>,
}
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(path) = &self.reports {
            let _ = fs::remove_dir_all(path);
        }
    }
}
fn request(host: &str, prefix: &str, method: &str, route: &str) -> (u16, String) {
    let mut stream = TcpStream::connect(host).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    write!(stream, "{method} {prefix}{route} HTTP/1.1\r\nHost: {host}\r\nOrigin: http://{host}\r\nConnection: close\r\nContent-Length: 0\r\n\r\n").unwrap();
    let mut data = String::new();
    stream.read_to_string(&mut data).unwrap();
    let (headers, body) = data.split_once("\r\n\r\n").unwrap();
    (
        headers.split_whitespace().nth(1).unwrap().parse().unwrap(),
        body.to_owned(),
    )
}
#[test]
fn copied_executable_serves_and_scans_without_resource_directories() {
    let f = Fixture::new();
    let child = f
        .command()
        .args(["serve", "--migration", "--port", "0", "--no-open", "--root"])
        .arg(f.0.join("projects"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut server = Server {
        child,
        reports: None,
    };
    let mut reader = BufReader::new(server.child.stdout.take().unwrap());
    let mut lines = Vec::new();
    for _ in 0..4 {
        let mut line = String::new();
        assert!(reader.read_line(&mut line).unwrap() > 0);
        lines.push(line.trim().to_owned());
    }
    server.reports = Some(PathBuf::from(
        lines[2].strip_prefix("Session reports: ").unwrap(),
    ));
    let (host, rest) = lines[0]
        .strip_prefix("pqc-scan local web UI: http://")
        .unwrap()
        .split_once('/')
        .unwrap();
    let prefix = format!("/{rest}");
    assert_eq!(request(host, &prefix, "GET", "").0, 200);
    assert_eq!(
        request(host, &prefix, "POST", "api/scan?path=project").0,
        202
    );
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let (code, body) = request(host, &prefix, "GET", "api/jobs");
        assert_eq!(code, 200);
        let jobs: Value = serde_json::from_str(&body).unwrap();
        let job = &jobs["jobs"][0];
        if job["status"] != "running" {
            assert_eq!(job["status"], json!("ready"), "{jobs}");
            break;
        }
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(20));
    }
    let report: Value = serde_json::from_slice(
        &fs::read(server.reports.as_ref().unwrap().join("1/report.json")).unwrap(),
    )
    .unwrap();
    assert!(!report["findings"].as_array().unwrap().is_empty());
    assert_eq!(
        request(host, &prefix, "GET", "reports/1/report.html").0,
        200
    );
    assert!(server
        .reports
        .as_ref()
        .unwrap()
        .join("1/scan.inventory.v1.json")
        .is_file());
}
