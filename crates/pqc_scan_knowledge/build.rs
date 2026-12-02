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
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("bundle.rs"),
        code,
    )
    .unwrap();
}
