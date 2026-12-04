use sha2::{Digest, Sha256};
use std::{env, fs, path::PathBuf};

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../knowledge");
    let manifest_path = root.join("manifest.json");
    println!("cargo:rerun-if-changed={}", manifest_path.display());
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(&manifest_path).expect("knowledge manifest")).unwrap();
    let mut entries = vec!["manifest.json".to_owned()];
    for file in manifest["files"].as_array().expect("manifest files") {
        let path = file["path"].as_str().expect("file path");
        assert!(path
            .split('/')
            .all(|c| !c.is_empty() && c != "." && c != ".."));
        assert!(!path.contains('\\'));
        entries.push(path.to_owned());
    }
    entries.sort();
    entries.dedup();
    let mut code = String::from("const BUNDLED_FILES: &[(&str, &[u8])] = &[\n");
    for relative in entries {
        let path = root.join(&relative).canonicalize().expect("knowledge file");
        assert!(path.starts_with(root.canonicalize().unwrap()));
        println!("cargo:rerun-if-changed={}", path.display());
        code.push_str(&format!(
            "({relative:?}, include_bytes!({:?})),\n",
            path.to_str().unwrap()
        ));
    }
    code.push_str("];\n");
    for (role, symbol) in [
        ("schema", "SUPPORTED_RECORD_SCHEMA"),
        ("upstream_schema", "SUPPORTED_UPSTREAM_SCHEMA"),
    ] {
        let paths: Vec<_> = manifest["files"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|file| file["role"] == role)
            .collect();
        assert_eq!(paths.len(), 1, "one supported schema per role");
        let path = root
            .join(paths[0]["path"].as_str().unwrap())
            .canonicalize()
            .unwrap();
        assert!(path.starts_with(root.canonicalize().unwrap()));
        code.push_str(&format!(
            "const {symbol}: &[u8] = include_bytes!({:?});\n",
            path.to_str().unwrap()
        ));
    }
    // Derived caches are invalid across engine, dependency, schema or target changes.
    let crate_root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let mut engine_files = vec![
        crate_root.join("build.rs"),
        crate_root.join("Cargo.toml"),
        crate_root.join("../../Cargo.toml"),
        crate_root.join("../../Cargo.lock"),
        crate_root.join("../../rust-toolchain.toml"),
    ];
    fn sources(dir: &std::path::Path, files: &mut Vec<PathBuf>) {
        for item in fs::read_dir(dir).unwrap() {
            let path = item.unwrap().path();
            if path.is_dir() {
                sources(&path, files);
            } else if path.extension().is_some_and(|e| e == "rs") {
                files.push(path);
            }
        }
    }
    for entry in fs::read_dir(crate_root.join("..")).unwrap() {
        let manifest = entry.unwrap().path().join("Cargo.toml");
        if manifest.is_file() {
            engine_files.push(manifest);
        }
    }
    sources(&crate_root.join("src"), &mut engine_files);
    for file in manifest["files"].as_array().unwrap() {
        if ["schema", "upstream_schema"].contains(&file["role"].as_str().unwrap()) {
            engine_files.push(root.join(file["path"].as_str().unwrap()));
        }
    }
    engine_files.sort();
    let mut engine = Sha256::new();
    engine.update(b"pqc-scan-private-kb-cache-v1");
    for file in engine_files {
        println!("cargo:rerun-if-changed={}", file.display());
        let bytes = fs::read(file).unwrap();
        engine.update((bytes.len() as u64).to_be_bytes());
        engine.update(bytes);
    }
    println!(
        "cargo:rerun-if-changed={}",
        crate_root.join("src").display()
    );
    let mut settings: Vec<_> = env::vars()
        .filter(|(k, _)| {
            k.starts_with("CARGO_CFG_")
                || k.starts_with("CARGO_FEATURE_")
                || [
                    "TARGET",
                    "PROFILE",
                    "OPT_LEVEL",
                    "DEBUG",
                    "RUSTFLAGS",
                    "CARGO_ENCODED_RUSTFLAGS",
                ]
                .contains(&k.as_str())
        })
        .collect();
    settings.sort();
    for (name, value) in settings {
        if name == "RUSTFLAGS" {
            println!("cargo:rerun-if-env-changed={name}");
        }
        engine.update((name.len() as u64).to_be_bytes());
        engine.update(name.as_bytes());
        engine.update((value.len() as u64).to_be_bytes());
        engine.update(value.as_bytes());
    }
    let rustc = std::process::Command::new(env::var_os("RUSTC").unwrap())
        .arg("-Vv")
        .output()
        .expect("rustc identity");
    assert!(rustc.status.success());
    engine.update(rustc.stdout);

    code.push_str(&format!(
        "const CACHE_ENGINE_ID: &str = {:?};\n",
        format!("{:x}", engine.finalize())
    ));
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("bundle.rs"),
        code,
    )
    .unwrap();
}
