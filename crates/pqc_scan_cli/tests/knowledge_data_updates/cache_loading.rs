use super::*;

#[test]
fn bundled_cache_requires_explicit_opt_in() {
    let fixture = Fixture::new();
    let input = fixture.0.join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(input.join("use.rb"), "puts 'example'\n").unwrap();
    let cache_home = fixture.0.join("cache-home");
    for enabled in [false, true] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_pqc-scan"));
        cmd.arg("scan")
            .arg(&input)
            .arg("--rules-dir")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules"))
            .args(["--format", "json", "--out-dir"])
            .arg(fixture.0.join(if enabled { "enabled" } else { "default" }))
            .env_remove("PQC_SCAN_NO_KB_CACHE")
            .env_remove("PQC_SCAN_KB_CACHE_DIR")
            .env("XDG_CACHE_HOME", &cache_home);
        if enabled {
            cmd.env("PQC_SCAN_KB_CACHE_DIR", &cache_home);
        }
        let output = cmd.output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        if enabled {
            assert_eq!(cache_entries(&cache_home).len(), 1);
        } else {
            assert!(!cache_home.exists());
        }
    }
}

fn invoke(
    input: &Path,
    kb: &Path,
    cache: &Path,
    out: &Path,
    enabled: bool,
) -> std::process::Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_pqc-scan"));
    cmd.args(["scan"])
        .arg(input)
        .args(["--format", "all", "--diagnostics", "--inventory-json"])
        .arg("--kb-dir")
        .arg(kb)
        .arg("--rules-dir")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules"))
        .arg("--out-dir")
        .arg(out)
        .env("PQC_SCAN_KB_CACHE_DIR", cache);
    if enabled {
        cmd.env_remove("PQC_SCAN_NO_KB_CACHE");
    } else {
        cmd.env("PQC_SCAN_NO_KB_CACHE", "1");
    }
    cmd.output().unwrap()
}
fn findings(out: &Path) -> Value {
    serde_json::from_slice::<Value>(&std::fs::read(out.join("report.json")).unwrap()).unwrap()
        ["findings"]
        .clone()
}
fn cache_entries(cache: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(cache)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "bin"))
        .collect()
}
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn cli_cache_survives_process_exit_and_never_hides_changed_source_bytes() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(
        input.join("Use.java"),
        "String label = \"ML-DSA-65\"; Signature.getInstance(\"Ed448\");\n",
    )
    .unwrap();
    let kb = root.join("kb");
    package(&kb, records());
    let cache = root.join("cache");
    let cold = root.join("cold");
    let warm = root.join("warm");
    let uncached = root.join("uncached");
    for (out, enabled) in [(&cold, true), (&warm, true), (&uncached, false)] {
        let p = invoke(&input, &kb, &cache, out, enabled);
        assert!(p.status.success(), "{}", String::from_utf8_lossy(&p.stderr));
    }
    assert!(!findings(&cold).as_array().unwrap().is_empty());
    assert_eq!(findings(&cold), findings(&warm));
    assert_eq!(findings(&cold), findings(&uncached));
    assert_eq!(
        cache_entries(&cache).len(),
        1,
        "only the selected external snapshot may be cached"
    );
    let entry = cache_entries(&cache).pop().unwrap();
    let modified = std::fs::metadata(&entry).unwrap().modified().unwrap();
    let out = root.join("hit");
    assert!(invoke(&input, &kb, &cache, &out, true).status.success());
    assert_eq!(
        modified,
        std::fs::metadata(&entry).unwrap().modified().unwrap(),
        "a hit must reuse rather than republish"
    );
    let manifest: Value =
        serde_json::from_slice(&std::fs::read(kb.join("manifest.json")).unwrap()).unwrap();
    let path = kb.join(
        manifest["files"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["role"] == "curated")
            .unwrap()["path"]
            .as_str()
            .unwrap(),
    );
    let metadata = std::fs::metadata(&path).unwrap();
    let mut bytes = std::fs::read(&path).unwrap();
    let pos = bytes.iter().position(|b| *b == b'[').unwrap();
    bytes[pos] = b'{';
    std::fs::write(&path, bytes).unwrap();
    std::fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_times(std::fs::FileTimes::new().set_modified(metadata.modified().unwrap()))
        .unwrap();
    let p = invoke(&input, &kb, &cache, &root.join("changed"), true);
    assert!(!p.status.success());
    assert!(String::from_utf8_lossy(&p.stderr).contains("knowledge_digest_mismatch"));
    std::fs::remove_file(&path).unwrap();
    assert!(!invoke(&input, &kb, &cache, &root.join("missing"), true)
        .status
        .success());
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn concurrent_cli_cache_misses_and_corrupt_entries_preserve_outputs() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(
        input.join("Use.java"),
        "String label = \"ML-DSA-65\"; Signature.getInstance(\"Ed448\");\n",
    )
    .unwrap();
    let kb = root.join("kb");
    package(&kb, records());
    let cache = root.join("cache");
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..4)
            .map(|i| {
                let input = &input;
                let kb = &kb;
                let cache = &cache;
                scope.spawn(move || {
                    let out = root.join(format!("parallel-{i}"));
                    let p = invoke(input, kb, cache, &out, true);
                    assert!(p.status.success(), "{}", String::from_utf8_lossy(&p.stderr));
                    findings(&out)
                })
            })
            .collect();
        let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        assert!(results.windows(2).all(|w| w[0] == w[1]));
    });
    assert_eq!(cache_entries(&cache).len(), 1);
    std::fs::write(
        cache_entries(&cache).pop().unwrap(),
        b"unfinished publication",
    )
    .unwrap();
    let repaired = root.join("repaired");
    assert!(invoke(&input, &kb, &cache, &repaired, true)
        .status
        .success());
    assert_eq!(findings(&repaired), findings(&root.join("parallel-0")));
}

#[test]
fn cli_does_not_trust_a_cache_inside_knowledge_or_scanned_input() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(input.join("Use.java"), "String label = \"ML-DSA-65\";\n").unwrap();
    let kb = root.join("kb");
    package(&kb, records());
    for (i, cache) in [input.join("cache"), kb.join("cache")]
        .into_iter()
        .enumerate()
    {
        let result = invoke(&input, &kb, &cache, &root.join(format!("inside-{i}")), true);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(
            !cache.exists(),
            "untrusted input must not become cache authority"
        );
    }
}
