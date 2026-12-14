//! Reuse parsed dependency assertions; extract runtime declarations once per file.
use super::{decode, parse::Parsed};
use pqc_scan_core::{recommendation::project::ProjectManifest, ScannableFile};

pub(super) fn capture(file: &ScannableFile, parsed: &Parsed) -> Option<ProjectManifest> {
    let mut manifest = ProjectManifest::new(&file.path, parsed.status)?;
    for item in &parsed.items {
        manifest.library(
            &item.name,
            item.declared.as_deref(),
            item.parsed && item.context.is_none() && item.language_context.is_none(),
            item.origin,
        );
    }
    let text = file.text.as_deref()?;
    if text.len() > 512 * 1024 {
        manifest.runtime_unavailable();
        return Some(manifest);
    }
    match file.file_name()? {
        "package.json" => {
            if let Ok(value) = decode::decode_limited(text, decode::Format::Json, 50000) {
                if let Some(node) = value.pointer("/engines/node") {
                    manifest.runtime("node", node.as_str().unwrap_or(""), node.is_string());
                }
            } else {
                manifest.runtime_unavailable();
            }
        }
        "Cargo.toml" | "pyproject.toml" => {
            if let Ok(value) = decode::decode_limited(text, decode::Format::Toml, 50000) {
                if let Some(version) = value
                    .pointer("/package/rust-version")
                    .and_then(|v| v.as_str())
                {
                    manifest.runtime("rust", version, false);
                } else if value.pointer("/package/rust-version").is_some() {
                    manifest.runtime("rust", "", false);
                }
                if let Some(version) = value.pointer("/project/requires-python") {
                    manifest.runtime("python", version.as_str().unwrap_or(""), false);
                }
            } else {
                manifest.runtime_unavailable();
            }
        }
        "go.mod" => {
            for line in text.lines().take(50000) {
                let fields: Vec<_> = line
                    .split_once("//")
                    .map_or(line, |(s, _)| s)
                    .split_whitespace()
                    .take(3)
                    .collect();
                if let ["go", version] = fields.as_slice() {
                    manifest.runtime("go", version, false);
                }
            }
        }
        "pom.xml" => {
            if let Ok(doc) = roxmltree::Document::parse_with_options(
                text,
                roxmltree::ParsingOptions {
                    allow_dtd: false,
                    nodes_limit: 50000,
                },
            ) {
                let root = doc.root_element();
                for properties in root.children().filter(|n| n.has_tag_name("properties")) {
                    for child in properties.children().filter(|n| n.is_element()) {
                        if [
                            "maven.compiler.release",
                            "maven.compiler.source",
                            "java.version",
                        ]
                        .contains(&child.tag_name().name())
                        {
                            if child.tag_name().name() != "java.version" {
                                let value = child.text().unwrap_or("");
                                manifest.build_target(
                                    "java",
                                    if child.tag_name().name() == "maven.compiler.release"
                                        && value.contains('.')
                                    {
                                        ""
                                    } else {
                                        value
                                    },
                                );
                            }
                            manifest.runtime("java", child.text().unwrap_or(""), false);
                        }
                    }
                }
            } else {
                manifest.runtime_unavailable();
            }
        }
        _ => {}
    }
    Some(manifest)
}
