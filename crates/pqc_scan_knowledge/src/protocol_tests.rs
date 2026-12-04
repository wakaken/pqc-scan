use super::{fixture, package, record};
use crate::{Error, KnowledgeSnapshot};
use serde_json::{json, Value};

fn rows() -> Vec<Value> {
    let mut rows = fixture();
    rows[1]["body"]["name"] = json!("fixture-key");
    rows[1]["body"]["upstream"] = Value::Null;
    rows[1]["body"]["unmapped_reason"] = json!("Synthetic fixture, not production knowledge.");
    rows[1]["body"]["legacy"]["identifier"] = json!("fixture-key");
    rows.push(record("claim:fixture-construction", json!({"kind":"assessment","subject_ref":"alg:test","property":"construction","value":{"type":"text","value":"hybrid"},"when":[]}),false));
    for (id, adapter, key, channel, target, values) in [
        (
            "det:fixture-kex",
            "saved-protocol.v1",
            "ssh.kex:fixture-kex",
            "protocol_identifier",
            Some("alg:test"),
            json!({}),
        ),
        (
            "det:fixture-origin",
            "lookup.v1",
            "probe.identity:ssh.kex:fixture-kex",
            "protocol_identifier",
            None,
            json!({"provenance":"rfc_defined","reference":"https://example.invalid/fixture"}),
        ),
        (
            "det:fixture-tls",
            "saved-protocol.v1",
            "tls.group:60999",
            "protocol_identifier",
            Some("alg:test"),
            json!({"registry_name":"FIXTUREGROUP","classification":"hybrid"}),
        ),
        (
            "det:fixture-source",
            "lookup.v1",
            "provenance.source:FTEST",
            "source_reference",
            None,
            json!({"edition":"test edition A","clause":"1","uri":"https://example.invalid/fixture","scope_limit":"Synthetic source projection, not formal source admission."}),
        ),
        (
            "det:fixture-old-source",
            "lookup.v1",
            "provenance.legacy_source:FTEST",
            "source_reference",
            None,
            json!({"edition":"frozen old edition","clause":"0","uri":"https://example.invalid/old","scope_limit":"Historical API bytes only."}),
        ),
    ] {
        rows.push(record(id,json!({"kind":"detection","adapter":adapter,"channel":channel,"language":null,"key":key,"target_ref":target,"values":values,"rule":null,"message_ref":null}),false));
    }
    rows
}

#[test]
fn protocol_projection_uses_shared_facts_and_data_only_editions() {
    let mut rows = rows();
    let a = KnowledgeSnapshot::from_files(package(rows.clone())).unwrap();
    let projected = a
        .protocol_identity("ssh.kex", "fixture-kex", None, "2026-12-03")
        .unwrap();
    assert_eq!(
        (projected.classification, projected.provenance),
        ("hybrid", "rfc_defined")
    );
    assert!(projected
        .consulted
        .iter()
        .any(|r| r.id == "claim:fixture-construction"));
    assert_eq!(
        a.protocol_identity("tls.group", "60999", Some("FIXTUREGROUP"), "2026-12-03")
            .unwrap()
            .classification,
        "hybrid"
    );
    assert!(a
        .protocol_identity("tls.group", "60999", Some("X25519"), "2026-12-03")
        .is_none());
    assert!(a
        .protocol_identity("tls.group", "4588", Some("X25519MLKEM768"), "2026-12-03")
        .is_none());
    assert!(a
        .protocol_identity("ssh.kex", "unregistered", None, "2026-12-03")
        .is_none());
    rows.iter_mut()
        .find(|r| r["id"] == "claim:fixture-construction")
        .unwrap()["body"]["value"]["value"] = json!("classical_public_key");
    rows.iter_mut()
        .find(|r| r["id"] == "det:fixture-source")
        .unwrap()["body"]["values"]["edition"] = json!("test edition B");
    let b = KnowledgeSnapshot::from_files(package(rows)).unwrap();
    assert_eq!(
        b.protocol_identity("ssh.kex", "fixture-kex", None, "2026-12-03")
            .unwrap()
            .classification,
        "classical"
    );
    assert_eq!(
        b.source_projection("FTEST", "2026-12-03").unwrap().edition,
        "test edition B"
    );
    assert_eq!(
        a.source_projection("FTEST", "2026-12-03").unwrap().edition,
        "test edition A"
    );
    assert_eq!(
        b.legacy_source_projection("FTEST", "2026-12-03")
            .unwrap()
            .edition,
        "frozen old edition"
    );
}

#[test]
fn missing_draft_expired_and_conditional_descriptions_do_not_restore_bundled_facts() {
    let mut r = rows();
    r.iter_mut()
        .find(|x| x["id"] == "claim:fixture-construction")
        .unwrap()["body"]["when"] =
        json!([{"operator":"equal","field":"provider","value":"fixture"}]);
    r.iter_mut()
        .find(|x| x["id"] == "det:fixture-origin")
        .unwrap()["valid_until"] = json!("2026-12-02");
    r.iter_mut()
        .find(|x| x["id"] == "det:fixture-source")
        .unwrap()["verification"] = json!("draft");
    let kb = KnowledgeSnapshot::from_files(package(r)).unwrap();
    let m = kb
        .protocol_identity("ssh.kex", "fixture-kex", None, "2026-12-03")
        .unwrap();
    assert_eq!(
        (m.classification, m.provenance, m.reference),
        ("unknown", "unknown", None)
    );
    assert!(kb.source_projection("FTEST", "2026-12-03").is_none());
    assert!(kb.source_projection("F07", "2026-12-03").is_none());
    assert!(kb.source_projection("F14", "2026-12-03").is_none());
}

#[test]
fn protocol_authoring_rejects_conflicts_unknown_fields_and_missing_capabilities() {
    let r = rows();
    let mut conflict = r.clone();
    let mut c = conflict
        .iter()
        .find(|x| x["id"] == "claim:fixture-construction")
        .unwrap()
        .clone();
    c["id"] = json!("claim:contradiction");
    c["body"]["value"]["value"] = json!("classical_public_key");
    conflict.push(c);
    assert_eq!(
        KnowledgeSnapshot::from_files(package(conflict)).unwrap_err(),
        Error::Conflict
    );
    let mut invalid = r.clone();
    invalid
        .iter_mut()
        .find(|x| x["id"] == "det:fixture-source")
        .unwrap()["body"]["values"]["execute"] = json!("forbidden");
    assert_eq!(
        KnowledgeSnapshot::from_files(package(invalid)).unwrap_err(),
        Error::InvalidData
    );
    let mut f = package(r);
    let mut m: Value = serde_json::from_slice(&f["manifest.json"]).unwrap();
    m["required_capabilities"]
        .as_array_mut()
        .unwrap()
        .retain(|v| v != "probe-identity.v1");
    f.insert("manifest.json".into(), serde_json::to_vec(&m).unwrap());
    assert_eq!(
        KnowledgeSnapshot::from_files(f).unwrap_err(),
        Error::UnsupportedCapability
    );
}

#[test]
fn source_descriptors_cannot_override_local_model_ids_and_have_a_bounded_population() {
    for id in ["LOCAL026", "F12", "F13", "F14"] {
        let mut r = rows();
        r.iter_mut()
            .find(|x| x["id"] == "det:fixture-source")
            .unwrap()["body"]["key"] = json!(format!("provenance.source:{id}"));
        assert_eq!(
            KnowledgeSnapshot::from_files(package(r)).unwrap_err(),
            Error::UnsupportedCapability
        );
    }
    let mut r = rows();
    let template = r
        .iter()
        .find(|x| x["id"] == "det:fixture-source")
        .unwrap()
        .clone();
    for n in 1..128 {
        let mut row = template.clone();
        row["id"] = json!(format!("det:source-budget-{n}"));
        row["body"]["key"] = json!(format!("provenance.source:FTEST{n}"));
        r.push(row);
    }
    let accepted = KnowledgeSnapshot::from_files(package(r.clone())).unwrap();
    assert!(accepted
        .source_projection("FTEST127", "2026-12-03")
        .is_some());
    let mut overflow = template;
    overflow["id"] = json!("det:source-budget-overflow");
    overflow["body"]["key"] = json!("provenance.source:FOVERFLOW");
    r.push(overflow);
    assert_eq!(
        KnowledgeSnapshot::from_files(package(r)).unwrap_err(),
        Error::ResourceLimit
    );
}

#[test]
fn current_provenance_cannot_promote_implementation_or_policy_transcriptions() {
    fn descriptors_with_authority(authority: &str) -> Vec<Value> {
        let mut r = rows();
        let mut source = r[0].clone();
        source["id"] = json!("src:transcription-test");
        source["body"]["authority"] = json!(authority);
        for row in &mut r {
            let key = row["body"]["key"].as_str().unwrap_or("");
            if key.starts_with("probe.identity:") || key.starts_with("provenance.") {
                row["evidence"][0]["source_ref"] = json!("src:transcription-test");
            }
        }
        r.push(source);
        r
    }
    for authority in ["implementation_evidence", "local_policy"] {
        for key in [
            "probe.identity:ssh.kex:fixture-kex",
            "provenance.source:FTEST",
        ] {
            let mut r = descriptors_with_authority(authority);
            r.retain(|row| {
                let candidate = row["body"]["key"].as_str().unwrap_or("");
                !(candidate.starts_with("probe.identity:")
                    || candidate.starts_with("provenance.source:"))
                    || candidate == key
            });
            assert_eq!(
                KnowledgeSnapshot::from_files(package(r)).unwrap_err(),
                Error::InvalidReference,
                "{authority} must not authorize {key}"
            );
        }
        let mut historical = descriptors_with_authority(authority);
        historical.retain(|row| {
            let key = row["body"]["key"].as_str().unwrap_or("");
            !key.starts_with("probe.identity:") && !key.starts_with("provenance.source:")
        });
        let kb = KnowledgeSnapshot::from_files(package(historical)).unwrap();
        assert_eq!(
            kb.legacy_source_projection("FTEST", "2026-12-03")
                .unwrap()
                .edition,
            "frozen old edition"
        );
        assert!(kb.source_projection("FTEST", "2026-12-03").is_none());
    }
}
