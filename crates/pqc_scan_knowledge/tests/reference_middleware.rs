//! Exact-role source selection and future-target rejection for task099.
use pqc_scan_knowledge::{Body, GuidanceApplicability as State, KnowledgeSnapshot, Premises};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    std::env::var_os("PQC_TASK099_DRAFT")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../knowledge"))
}
fn kb() -> KnowledgeSnapshot {
    KnowledgeSnapshot::load(&root()).unwrap()
}
const CASES: [(&str, &str, &str, &str, &str, &str, &str); 8] = [
    (
        "nginx-tls",
        "nginx",
        "ssl_protocols",
        "tls_server",
        "1.28.1",
        "openssl",
        "3.5.4",
    ),
    (
        "openssh-client",
        "openssh",
        "KexAlgorithms",
        "client",
        "10.0p2",
        "openssl",
        "3.5.4",
    ),
    (
        "openssh-server",
        "openssh",
        "KexAlgorithms",
        "server",
        "10.0p2",
        "openssl",
        "3.5.4",
    ),
    (
        "apache-server",
        "apache",
        "SSLProtocol",
        "tls_server",
        "2.4.66",
        "openssl",
        "3.5.5",
    ),
    (
        "haproxy-frontend",
        "haproxy",
        "bind",
        "frontend",
        "3.2.6",
        "openssl",
        "3.5.1",
    ),
    (
        "haproxy-backend",
        "haproxy",
        "server",
        "backend",
        "3.2.6",
        "openssl",
        "3.5.1",
    ),
    (
        "envoy-downstream",
        "envoy",
        "tls_minimum_protocol_version",
        "downstream",
        "1.36.4",
        "boringssl",
        "0.20250514.0",
    ),
    (
        "envoy-upstream",
        "envoy",
        "tls_minimum_protocol_version",
        "upstream",
        "1.36.4",
        "boringssl",
        "0.20250514.0",
    ),
];

#[test]
fn all_eight_roles_require_source_identity_and_separate_exact_target_premises() {
    let kb = kb();
    for (case, family, directive, role, version, backend, backend_version) in CASES {
        let recipe = kb
            .verified_at(&format!("guidance:reference-{case}"), "2026-12-07")
            .unwrap();
        let en = kb
            .verified_at(&format!("action:reference-{case}-en"), "2026-12-07")
            .unwrap();
        let ja = kb
            .verified_at(&format!("action:reference-{case}-ja"), "2026-12-07")
            .unwrap();
        let mut source: Premises = [
            ("binding", "known"),
            ("kind", "configuration_directive"),
            ("library", family),
            ("format", family),
            ("directive", directive),
            ("role", role),
            (
                "operation",
                if family == "openssh" {
                    "configure_ssh_kex"
                } else {
                    "configure_protocols"
                },
            ),
            (
                "purpose",
                if family == "openssh" {
                    "ssh_key_agreement"
                } else {
                    "tls_key_agreement"
                },
            ),
        ]
        .into_iter()
        .map(|(k, v)| (format!("occurrence.{k}"), v.into()))
        .collect();
        source.insert(
            "finding.rule_id".into(),
            match case {
                "nginx-tls" => "NGINX_SSL_PROTOCOLS_LEGACY",
                "openssh-client" | "openssh-server" => "SSH_DH_GROUP1",
                "apache-server" => "HTTPD_SSLPROTOCOL_LEGACY",
                "haproxy-frontend" => "HAPROXY_BIND_TLSV1",
                "haproxy-backend" => "TLS_VERSION_1_0",
                _ => "ENVOY_TLS_MIN_VERSION_LEGACY",
            }
            .into(),
        );
        let mut exact = source.clone();
        let mut target: Premises = [
            ("library.version", version),
            ("backend", backend),
            ("backend.version", backend_version),
            ("configuration.role", role),
            ("peer.hybrid_available", "true"),
            (
                if family == "openssh" {
                    "build.hybrid_kex_enabled"
                } else {
                    "build.tls_enabled"
                },
                "true",
            ),
            (
                if family == "openssh" {
                    "authentication.host_key_and_user"
                } else {
                    "authentication.chain_and_hostname"
                },
                "true",
            ),
        ]
        .into_iter()
        .map(|(k, v)| (format!("target.{k}"), v.into()))
        .collect();
        if family != "openssh" {
            target.insert("target.tls.version".into(), "1.3".into());
            target.insert("target.build.hybrid_group_enabled".into(), "true".into());
            target.insert(
                if family == "envoy" {
                    "target.build.fips"
                } else {
                    "target.provider"
                }
                .into(),
                if family == "envoy" {
                    "false"
                } else {
                    "default"
                }
                .into(),
            );
        }
        exact.extend(target.clone());
        {
            let message = en;
            for facts in [&source, &exact] {
                assert_eq!(
                    kb.select_recipe(recipe, message, facts, "2026-12-07")
                        .applicability,
                    State::Conditional,
                    "{case}"
                );
            }
            for key in source.keys() {
                for value in [None, Some("wrong"), Some("conflict")] {
                    let mut facts = exact.clone();
                    facts.remove(key);
                    if let Some(v) = value {
                        facts.insert(key.clone(), v.into());
                    }
                    assert_eq!(
                        kb.select_recipe(recipe, message, &facts, "2026-12-07")
                            .applicability,
                        State::Strategy,
                        "{case}/{key}/{value:?}"
                    );
                }
            }
            for (key, correct) in &target {
                for value in ["wrong", "false", "true", "conflict"] {
                    if value == correct {
                        continue;
                    }
                    let mut facts = exact.clone();
                    facts.insert(key.clone(), value.into());
                    assert_eq!(
                        kb.select_recipe(recipe, message, &facts, "2026-12-07")
                            .applicability,
                        State::Strategy,
                        "{case}/{key}/{value}"
                    );
                }
            }
            for v in ["0.0.1", "99.0.0", "10.0", "10.0p1", "10.0p3"] {
                let mut facts = exact.clone();
                facts.insert("target.library.version".into(), v.into());
                assert_eq!(
                    kb.select_recipe(recipe, message, &facts, "2026-12-07")
                        .applicability,
                    State::Strategy,
                    "{case}/edition/{v}"
                );
            }
            for kind in [
                "missing",
                "constraint_or_unresolved",
                "exact_declaration",
                "conflict",
            ] {
                let mut facts = exact.clone();
                facts.insert(format!("project.library.{family}.kind"), kind.into());
                facts.insert(
                    format!("project.library.{family}.declared_version"),
                    "1.0.0".into(),
                );
                assert_eq!(
                    kb.select_recipe(recipe, message, &facts, "2026-12-07")
                        .applicability,
                    if kind == "conflict" {
                        State::Strategy
                    } else {
                        State::Conditional
                    }
                );
            }
        }
        assert_eq!(
            pqc_scan_knowledge::recipe_digest(en),
            pqc_scan_knowledge::recipe_digest(ja)
        );
        let Body::Message { fields, .. } = &en.body else {
            panic!()
        };
        assert_eq!(fields["remediation.kind"], "configuration");
        assert_eq!(fields["remediation.migration.tested_version"], version);
        assert!(!fields["example.after"].contains("verify none"));
        assert!(!fields["example.after"].contains("StrictHostKeyChecking no"));
        assert!(!fields["example.after"].contains("ACCEPT_UNTRUSTED"));
        assert!(fields["example.after"].contains(if family == "openssh" {
            "mlkem768x25519-sha256"
        } else {
            "X25519MLKEM768"
        }));
    }
}

#[test]
fn portable_openssh_editions_are_never_collapsed_to_numeric_versions() {
    let kb = kb();
    let message = kb
        .verified_at("action:reference-openssh-client-en", "2026-12-07")
        .unwrap();
    for declared in ["10.0", "10.0p1", "10.0p2", "10.0p3", "9.9p1", "invalid"] {
        let facts = Premises::from([
            (
                "project.library.openssh.kind".into(),
                "exact_declaration".into(),
            ),
            (
                "project.library.openssh.declared_version".into(),
                declared.into(),
            ),
        ]);
        let plan = pqc_scan_knowledge::migration_plan(message, &facts).unwrap();
        assert_eq!(plan.minimum_version, "10.0p2");
        assert_eq!(plan.tested_version, "10.0p2");
        assert!(if declared == "10.0p2" {
            matches!(
                plan.declared_version,
                pqc_scan_knowledge::DeclaredVersion::AtOrAbove(_)
            )
        } else {
            plan.declared_version == pqc_scan_knowledge::DeclaredVersion::Unresolved
        });
    }
}

#[test]
fn middleware_gate_is_required_and_unsupported_engines_cannot_load_the_package() {
    let root = root();
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("manifest.json")).unwrap()).unwrap();
    let mut files: std::collections::BTreeMap<String, Vec<u8>> = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            let name = r["path"].as_str().unwrap();
            (name.into(), std::fs::read(root.join(name)).unwrap())
        })
        .collect();
    manifest["required_capabilities"]
        .as_array_mut()
        .unwrap()
        .retain(|v| v != "middleware-reference-context.v1");
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    assert!(matches!(
        KnowledgeSnapshot::from_files(files),
        Err(pqc_scan_knowledge::Error::UnsupportedCapability)
    ));
}

fn mutated(
    name: &str,
    change: impl FnOnce(&mut serde_json::Value),
) -> pqc_scan_knowledge::Result<KnowledgeSnapshot> {
    let root = root();
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("manifest.json")).unwrap()).unwrap();
    let mut files: std::collections::BTreeMap<String, Vec<u8>> = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            let p = r["path"].as_str().unwrap();
            (p.into(), std::fs::read(root.join(p)).unwrap())
        })
        .collect();
    let mut records: serde_json::Value = serde_json::from_slice(&files[name]).unwrap();
    change(&mut records);
    let bytes = serde_json::to_vec(&records).unwrap();
    let digest = pqc_scan_knowledge::sha256(&bytes);
    for entry in manifest["files"].as_array_mut().unwrap() {
        if entry["path"] == name {
            entry["sha256"] = digest.clone().into();
        }
    }
    files.insert(name.into(), bytes);
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    KnowledgeSnapshot::from_files(files)
}

#[test]
fn positive_source_equalities_cannot_be_replaced_by_presence_or_negative_predicates() {
    let facts: Premises = [
        ("finding.rule_id", "NGINX_SSL_PROTOCOLS_LEGACY"),
        ("occurrence.binding", "known"),
        ("occurrence.kind", "configuration_directive"),
        ("occurrence.library", "nginx"),
        ("occurrence.format", "nginx"),
        ("occurrence.directive", "ssl_protocols"),
        ("occurrence.role", "tls_server"),
        ("occurrence.operation", "configure_protocols"),
        ("occurrence.purpose", "tls_key_agreement"),
    ]
    .into_iter()
    .map(|(k, v)| (k.into(), v.into()))
    .collect();
    for missing in facts.keys() {
        for negative_only in [false, true] {
            let changed = mutated("curated/migration/reference-middleware.yml", |rows| {
                let r = rows
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|r| r["id"] == "guidance:reference-nginx-tls")
                    .unwrap();
                r["body"]["when"]
                    .as_array_mut()
                    .unwrap()
                    .retain(|c| c["field"] != missing.as_str());
                if negative_only {
                    r["body"]["when"].as_array_mut().unwrap().push(
                        serde_json::json!({"operator":"not_equal","field":missing,"value":"wrong"}),
                    );
                }
            });
            let changed = changed.unwrap();
            let recipe = changed.record("guidance:reference-nginx-tls").unwrap();
            let message = changed.record("action:reference-nginx-tls-en").unwrap();
            assert_eq!(
                changed
                    .select_recipe(recipe, message, &facts, "2026-12-07")
                    .applicability,
                State::Strategy,
                "{missing}/{negative_only}"
            );
        }
    }
}

#[test]
fn portable_edition_metadata_cannot_express_ranges_or_another_library() {
    for (field, value) in [
        ("tested_version", "10.0"),
        ("tested_version", "10.0p3"),
        ("minimum_version", "10.0p1"),
        ("minimum_version", "10.0p0"),
        ("version_field", "project.library.nginx"),
    ] {
        assert!(
            mutated("curated/messages/reference-middleware.yml", |rows| {
                for row in rows
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .filter(|r| r["body"]["action_id"] == "advice.reference.openssh-client")
                {
                    row["body"]["fields"][format!("remediation.migration.{field}")] = value.into();
                }
            })
            .is_err(),
            "{field}/{value}"
        );
    }
}

#[test]
fn portable_capabilities_cannot_drop_or_weaken_the_exact_edition_constraint() {
    for mode in ["missing", "not_equal", "other_edition", "range"] {
        let result = mutated("curated/capabilities/reference-middleware.yml", |rows| {
            let cap = rows
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|r| r["id"] == "cap:task099-openssh-client-configure_ssh_kex")
                .unwrap();
            let conditions = cap["body"]["when"].as_array_mut().unwrap();
            conditions.retain(|c| c["field"] != "library.version");
            match mode {
                "not_equal"=>conditions.push(serde_json::json!({"operator":"not_equal","field":"library.version","value":"10.0p3"})),
                "other_edition"=>conditions.push(serde_json::json!({"operator":"equal","field":"library.version","value":"10.0p3"})),
                "range"=>conditions.push(serde_json::json!({"operator":"version_range","field":"library.version","min":"10.0","max_exclusive":"11.0"})),
                _=>(),
            }
        });
        assert!(
            matches!(
                result,
                Err(pqc_scan_knowledge::Error::InvalidData | pqc_scan_knowledge::Error::Conflict)
            ),
            "{mode}: {result:?}"
        );
    }
}
