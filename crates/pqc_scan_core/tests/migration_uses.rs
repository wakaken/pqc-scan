#[allow(dead_code)]
#[path = "support/migration/mod.rs"]
mod fixture;
use pqc_scan_core::migration::{
    self,
    uses::{self, UseInputs},
    InputFormat, SavedEvidence,
};
use serde_json::{json, Value};
const NOW: &str = "2027-12-31T00:00:00Z";
fn evidence(date: &str) -> SavedEvidence {
    let bytes = serde_json::to_vec(&fixture::inventory("RSA")).unwrap();
    SavedEvidence::from_bytes_with_knowledge(
        &bytes,
        InputFormat::InventoryV1,
        pqc_scan_knowledge::bundled_shared(),
        date,
    )
    .unwrap()
}
fn assertion(id: &str, mut v: Value) -> Value {
    v.as_object_mut().unwrap().extend(json!({"id":id,"use":"a","actor":"alice","reference":"ref","source":"owner","asserted_at":"2027-01-01T00:00:00Z","valid_until":"2040-01-01T00:00:00Z"}).as_object().unwrap().clone());
    v
}
fn input() -> Value {
    let e = evidence(NOW);
    let list = uses::list(&e, 0, 1).unwrap();
    json!({"format":"pqc-scan.migration-uses","version":2,"input":list["input"],
 "scopes":[{"id":"prod","environment":"prod","party":"org","configuration":"c","system":"app"},{"id":"test","environment":"test","party":"org","configuration":"d","system":"app"}],
 "uses":[{"id":"a","scope":"prod","operation":"send","role":"sign"},{"id":"b","scope":"prod","operation":"retry","role":"sign"}],
 "locations":[{"id":"l","path":"sign.rs","line":10}],
 "links":[{"use":"a","site":"l","evidence":["e","e"]},{"use":"b","site":"l","evidence":["e"]}],
 "evidence":[{"id":"e","observation":list["observations"][0]["observation"]}],
 "records":[assertion("r",json!({"kind":"usage","value":"active"}))]})
}
fn run(v: &Value, date: &str, old: Option<&Value>) -> migration::Result<Value> {
    let e = evidence(date);
    let base = migration::evaluate_with_knowledge(&e, None, date)?;
    let raw = old.map(Value::to_string);
    uses::assess(
        &e,
        &base,
        UseInputs {
            context: v.to_string().as_bytes(),
            previous: raw.as_deref().map(str::as_bytes),
            previous_inventory: None,
        },
    )
}
fn assess(v: &Value) -> Value {
    run(v, NOW, None).unwrap()
}
#[test]
fn shared_site_and_coverage_are_independent_of_confirmation() {
    let mut v = input();
    v["version"] = json!(1);
    let a = assess(&v);
    let s = &a["scopes"][0];
    assert_eq!(s["registered"], 2);
    assert_eq!(s["confirmed"], 1);
    assert_eq!(s["sites"], 1);
    assert_eq!(s["findings"], 0);
    assert_eq!(a["uses"][0]["inference"], "caller_unknown");
    assert_eq!(a["uses"][1]["confirmation"], "unknown");
    v["uses"].as_array_mut().unwrap().reverse();
    v["links"] = json!([v["links"][1], v["links"][0], v["links"][1]]);
    assert_eq!(
        run(&v, NOW, Some(&a)).unwrap()["comparison"]["replay"],
        "matched"
    );
    v["links"] = json!([]);
    assert_eq!(assess(&v)["unattributed"][0]["evidence"][0], "e");
    v["records"][0]["valid_until"] = json!(NOW);
    assert_eq!(assess(&v)["scopes"][0]["confirmed"], 0);
    v["records"][0]["valid_until"] = json!("2030-01-01T00:00:00Z");
    v["records"][0]["source"] = json!("supplier");
    assert_eq!(assess(&v)["scopes"][0]["confirmed"], 0);
    v["records"][0]["source"] = json!("owner");
    v["records"]
        .as_array_mut()
        .unwrap()
        .push(assertion("r2", json!({"kind":"usage","value":"unused"})));
    assert_eq!(assess(&v)["scopes"][0]["conflict"], 1);
}
fn policy() -> Value {
    assertion(
        "p",
        json!({"edition":"v1","clause":"c","algorithm":"RSA","parameters":"2048","role":"sign","effective":"2027-01-01","requirement":"required","standard":"table2","deadline":"2028-06-30"}),
    )
}
#[test]
fn year_boundaries_and_policy_only_reassessment() {
    let mut v = input();
    v["timing"] = json!([assertion(
        "t",
        json!({"enterprise_months":9,"preference":"2028-01"})
    )]);
    let old = assess(&v);
    v["policies"] = json!([policy()]);
    let a = run(&v, NOW, Some(&old)).unwrap();
    assert_eq!(a["comparison"]["reason"], "policy_changed");
    assert_eq!(a["comparison"]["uses"][0]["after"], -3);
    assert_eq!(a["uses"][0]["need"]["latest_start"], "2027-09-30");
    for (year, expected) in [
        (2030, "before_deprecation"),
        (2031, "deprecated"),
        (2035, "deprecated"),
        (2036, "disallowed"),
    ] {
        let a = run(&v, &format!("{year}-01-01T00:00:00Z"), None).unwrap();
        assert_eq!(a["uses"][0]["need"]["standard"], expected);
        assert_eq!(a["uses"][0]["need"]["urgency"], "past_deadline");
    }
    v["timing"][0]["preference"] = json!("2033-03");
    assert_eq!(assess(&v)["uses"][0]["need"]["margin_months"], -3);
    v["policies"][0]["standard"] = json!("table4");
    assert_eq!(assess(&v)["uses"][0]["need"]["standard"], "unknown");
    v["policies"][0]["needs_exchange"] = json!(true);
    assert!(assess(&v)["uses"][0]["need"]["deadline"].is_null());
}
#[test]
fn exposure_requires_exchange_and_explicit_months() {
    let mut v = input();
    v["uses"][0]["role"] = json!("establish");
    v["timing"] = json!([assertion(
        "time",
        json!({"enterprise_months":12,"confidentiality_months":60,"criterion":"org","classification":"long","horizons":[{"id":"a","months":48},{"id":"b","months":72},{"id":"c","months":108}]})
    )]);
    assert!(assess(&v)["uses"][0]["hndl"]["horizons"][0]["margin_months"].is_null());
    v["timing"][0]["exchange"] = json!("vulnerable");
    let a = assess(&v);
    let h = &a["uses"][0]["hndl"];
    assert_eq!(h["classification"], "long");
    for (i, n) in [-24, 0, 36].iter().enumerate() {
        assert_eq!(h["horizons"][i]["margin_months"], *n);
    }
    v["timing"][0]
        .as_object_mut()
        .unwrap()
        .remove("enterprise_months");
    assert!(assess(&v)["uses"][0]["hndl"]["horizons"][0]["margin_months"].is_null());
}
#[test]
fn trials_require_explicit_equivalence_and_do_not_prove_retirement() {
    let mut v = input();
    v["options"] = json!([assertion(
        "o",
        json!({"candidate":"next","method":"update","conditions":[{"name":"device","contact":"vendor","status":"blocked"}]})
    )]);
    v["trials"] = json!([assertion(
        "test1",
        json!({"option":"o","scope":"test","condition":"load","performed_at":"2026-12-01T00:00:00Z","passed":true})
    )]);
    let option = |v: &Value| assess(v)["uses"][0]["options"][0].clone();
    assert_eq!(option(&v)["tests"][0]["applicable"], false);
    v["equivalences"] = json!([assertion(
        "eq",
        json!({"trial":"test1","destination":"prod","condition":"load","difference":"reviewed"})
    )]);
    assert_eq!(option(&v)["tests"][0]["applicable"], true);
    assert_eq!(option(&v)["state"], "blocked");
    v["trials"][0]["passed"] = json!(false);
    assert_eq!(option(&v)["tests"][0]["applicable"], false);
    assert_eq!(
        assess(&v)["uses"][0]["operations"]["key_retired"],
        "unknown"
    );
    v["equivalences"][0]["condition"] = json!("rollback");
    assert!(run(&v, NOW, None).is_err());
}
#[test]
fn archive_permission_requires_both_reason_and_policy() {
    let mut v = input();
    v["uses"][0]["role"] = json!("verify_archive");
    v["records"].as_array_mut().unwrap().push(assertion(
        "archive",
        json!({"kind":"retention","value":"allowed","reason":"contract"}),
    ));
    assert_eq!(assess(&v)["uses"][0]["operations"]["retention"], "unknown");
    let mut p = policy();
    p["role"] = json!("verify_archive");
    p["requirement"] = json!("permitted");
    p.as_object_mut().unwrap().remove("deadline");
    v["policies"] = json!([p]);
    assert_eq!(assess(&v)["uses"][0]["operations"]["retention"], "allowed");
}
#[test]
fn reject_bad_references_foreign_inputs_and_inconsistent_history() {
    let v = input();
    let old = assess(&v);
    for (ptr, value) in [
        ("/input/sha256", json!("0".repeat(64))),
        ("/version", json!(3)),
        ("/locations/0/path", json!("../file")),
        ("/links/0/site", json!("e")),
        ("/uses/1/operation", json!("send")),
        ("/records/0/asserted_at", json!("2027-02-30T00:00:00Z")),
    ] {
        let mut w = v.clone();
        *w.pointer_mut(ptr).unwrap() = value;
        assert!(run(&w, NOW, None).is_err(), "{ptr}");
    }
    for (ptr, value) in [
        ("/uses/0/links/0/site", json!("invalid")),
        ("/scopes/0/sites", json!(3)),
        ("/sources/0/use", json!("b")),
    ] {
        let mut w = old.clone();
        *w.pointer_mut(ptr).unwrap() = value;
        assert!(run(&v, NOW, Some(&w)).is_err(), "{ptr}");
    }
    let mut w = v.clone();
    w["version"] = json!(1);
    w["policies"] = json!([]);
    assert!(run(&w, NOW, None).is_err());
}

#[test]
fn sc04_and_sc14_share_real_finding_ids_and_compare_only_reviewed_pairs() {
    use pqc_scan_core::identity::native_id;
    use sha2::{Digest, Sha256};
    let mut scan = fixture::inventory("RSA");
    let mut v = input();
    let mut ids = vec![];
    for i in 0..3 {
        let key = i.to_string();
        let mut obs = scan["observations"][0].clone();
        obs["id"] = json!(native_id("observation", &[&key]));
        obs["occurrence_key"] = json!(native_id("occurrence", &[&key]));
        let f = native_id("finding", &[&key]);
        let id = format!("e{i}");
        let evidence = json!({"id":id,"observation":obs["id"],"finding":f});
        ids.push(id);
        if i == 0 {
            v["evidence"][0] = evidence;
            scan["observations"][0] = obs.clone();
        } else {
            v["evidence"].as_array_mut().unwrap().push(evidence);
            scan["observations"]
                .as_array_mut()
                .unwrap()
                .push(obs.clone());
        }
        scan["legacy_associations"]
            .as_array_mut()
            .unwrap()
            .push(json!({"legacy_index":i,"legacy_id":f,"observation_ids":[obs["id"]]}));
    }
    for l in v["links"].as_array_mut().unwrap() {
        l["evidence"] = json!(ids);
    }
    let eval =
        |scan: &Value, mut v: Value, previous: Option<&[u8]>, previous_inventory: Option<&[u8]>| {
            let e = SavedEvidence::from_bytes_with_knowledge(
                scan.to_string().as_bytes(),
                InputFormat::InventoryV1,
                pqc_scan_knowledge::bundled_shared(),
                NOW,
            )
            .unwrap();
            let base = migration::evaluate_with_knowledge(&e, None, NOW).unwrap();
            v["input"] = uses::list(&e, 0, 1).unwrap()["input"].clone();
            uses::assess(
                &e,
                &base,
                UseInputs {
                    context: v.to_string().as_bytes(),
                    previous,
                    previous_inventory,
                },
            )
        };
    let old = eval(&scan, v.clone(), None, None).unwrap();
    assert_eq!(old["scopes"][0]["findings"], 3);
    assert_eq!(old["scopes"][0]["sites"], 1);
    assert_eq!(old["uses"][1]["links"][0]["evidence"], json!(ids));
    let inventory = scan.to_string();
    let bytes = old.to_string();
    let mut extra = scan["observations"][0].clone();
    extra["id"] = json!(native_id("observation", &["new"]));
    extra["occurrence_key"] = json!(native_id("occurrence", &["new"]));
    extra["rule_id"] = json!("NEW_RULE");
    scan["observations"].as_array_mut().unwrap().push(extra);
    scan["rules_digest"] = json!(native_id("rules", &["new"]));
    let compare = |v: Value| eval(&scan, v, Some(bytes.as_bytes()), Some(inventory.as_bytes()));
    assert_eq!(
        compare(v.clone()).unwrap()["comparison"]["reason"],
        "scope_unmatched"
    );
    v["matches"]=json!(["a","b"].map(|id|json!({"previous_result_sha256":hex::encode(Sha256::digest(bytes.as_bytes())),"reviewer":"reviewer","reviewed_at":NOW,"previous_use":id,"current_use":id})));
    let a = compare(v.clone()).unwrap();
    assert_eq!(a["comparison"]["reason"], "new_detections_with_rule_change");
    assert_eq!(a["comparison"]["added"], 1);
    assert_eq!(a["scopes"][0]["registered"], 2);
    v["matches"][0]["previous_use"] = json!("b");
    assert!(compare(v).is_err());
}

#[test]
fn exact_byte_use_and_expanded_link_limits() {
    let e = evidence(NOW);
    let base = migration::evaluate_with_knowledge(&e, None, NOW).unwrap();
    let eval = |bytes: &[u8]| {
        uses::assess(
            &e,
            &base,
            UseInputs {
                context: bytes,
                previous: None,
                previous_inventory: None,
            },
        )
    };
    let mut v = input();
    v["links"] =
        json!([{"use":"a","evidence":vec!["e";4096]},{"use":"b","evidence":vec!["e";4096]}]);
    let mut bytes = v.to_string().into_bytes();
    bytes.resize(uses::INPUT_LIMIT, b' ');
    assert!(eval(&bytes).is_ok());
    bytes.push(b' ');
    assert!(eval(&bytes).is_err());
    v["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"evidence":["e"]}));
    assert!(eval(v.to_string().as_bytes()).is_err());
    v["links"] = json!([]);
    for i in 2..=1024 {
        if i == 1024 {
            assert_eq!(assess(&v)["scopes"][0]["registered"], 1024);
        }
        let name = format!("id{i}");
        v["uses"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":name,"operation":name,"role":"verify","scope":"prod"}));
    }
    assert!(eval(v.to_string().as_bytes()).is_err());
}

#[test]
fn independent_peer_conditions_and_kind_scoped_ids() {
    let mut v = input();
    v["uses"][0]["peer"] = json!("partner");
    for party in ["partner", "archive"] {
        v["scopes"].as_array_mut().unwrap().push(json!({"id":party,"party":party,"system":"remote","configuration":"v1","environment":"prod"}));
        v["uses"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":party,"scope":party,"role":"verify","operation":"accept"}));
    }
    v["options"] = json!([assertion(
        "r",
        json!({"candidate":"next","method":"replace","peer_use":"partner","conditions":[{"name":"device","status":"supported","contact":"local"},{"name":"peer","status":"unknown","contact":"partner"}]})
    )]);
    v["records"][0]["valid_until"] = json!(NOW);
    let a = assess(&v);
    let u = &a["uses"][0];
    assert_eq!(u["confirmation"], "unknown");
    assert_eq!(u["options"][0]["state"], "supported");
    assert_eq!(u["options"][0]["dependencies"][0]["status"], "unknown");
    let partner = a["uses"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["id"] == "partner")
        .unwrap();
    assert_eq!(partner["confirmation"], "unknown");
    assert_eq!(partner["options"], json!([]));
    let mut retry = v["options"][0].clone();
    retry["use"] = json!("b");
    retry["id"] = json!("retry");
    retry.as_object_mut().unwrap().remove("peer_use");
    retry["conditions"] = json!([{"name":"device","status":"blocked","contact":"local"}]);
    v["options"].as_array_mut().unwrap().push(retry);
    let a = assess(&v);
    let retry = a["uses"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["id"] == "b")
        .unwrap();
    assert_eq!(retry["options"][0]["state"], "blocked");
    v["options"][0]["conditions"][0]["status"] = json!("blocked");
    let before = assess(&v);
    assert_eq!(before["uses"][0]["options"][0]["state"], "blocked");
    assert_eq!(a["uses"][0]["options"][0]["state"], "supported");
    let unchanged = before["uses"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["id"] == "b")
        .unwrap();
    assert_eq!(unchanged, retry);
    v["options"][0]["peer_use"] = json!("archive");
    assert!(run(&v, NOW, None).is_err());
}

#[test]
fn missing_evaluator_allows_reassessment_but_not_invalid_references() {
    let v = input();
    let mut old = assess(&v);
    old["basis"]["evaluator"] = json!("old");
    let result = run(&v, NOW, Some(&old)).unwrap();
    assert_eq!(result["comparison"]["replay"], "original_conditions_needed");
    old["uses"][0]["record_ids"] = json!(["missing"]);
    assert!(run(&v, NOW, Some(&old)).is_err());
}

#[test]
fn sc10_only_five_reviewed_archives_remain_permitted() {
    let mut v = input();
    for kind in [
        "deployment",
        "new_use",
        "old_signing_stopped",
        "interoperability",
    ] {
        v["records"]
            .as_array_mut()
            .unwrap()
            .push(assertion(kind, json!({"kind":kind,"value":"yes"})));
    }
    v["policies"] = json!([]);
    for i in 0..5 {
        let id = format!("history{i}");
        v["uses"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":id,"scope":"prod","role":"verify_archive","operation":id}));
        let mut record = assertion(
            &id,
            json!({"kind":"retention","value":"allowed","reason":"contract"}),
        );
        record["use"] = json!(id);
        v["records"].as_array_mut().unwrap().push(record);
        let mut p = policy();
        p["role"] = json!("verify_archive");
        p["id"] = json!(id);
        p["use"] = json!(id);
        p["requirement"] = json!("permitted");
        p.as_object_mut().unwrap().remove("deadline");
        v["policies"].as_array_mut().unwrap().push(p);
    }
    let a = assess(&v);
    assert_eq!(
        a["uses"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|u| u["operations"]["retention"] == "allowed")
            .count(),
        5
    );
    let u = &a["uses"][0];
    assert_eq!(u["operations"]["old_signing_stopped"], "yes");
    for action in ["confirm_key_retirement", "check_rollback_risk"] {
        assert!(u["next"].as_array().unwrap().contains(&json!(action)));
    }
    v["records"] = json!([]);
    assert_eq!(
        assess(&v)["uses"][0]["operations"]["old_signing_stopped"],
        "unknown"
    );
}
#[test]
fn overdue_without_estimate_and_earlier_start_with_enterprise_months() {
    let mut v = input();
    let mut p = policy();
    p["deadline"] = json!("2030-12-31");
    v["policies"] = json!([p]);
    let old = run(&v, "2031-01-01T00:00:00Z", None).unwrap();
    assert_eq!(old["uses"][0]["need"]["urgency"], "past_deadline");
    assert!(old["uses"][0]["need"]["margin_months"].is_null());
    v["timing"] = json!([assertion("t", json!({"enterprise_months":48}))]);
    let a = assess(&v);
    assert_eq!(a["uses"][0]["need"]["margin_months"], -12);
    assert_eq!(a["uses"][0]["need"]["latest_start"], "2026-12-31");
}

#[test]
fn calendar_day_uses_submitted_offset_but_record_freshness_uses_instant() {
    let mut v = input();
    v["policies"] = json!([policy()]);
    v["timing"] = json!([assertion("t", json!({"enterprise_months":9}))]);
    v["records"][0]["valid_until"] = json!("2027-12-30T15:00:01Z");
    let clock = "2027-12-31T00:00:00+09:00";
    let r = run(&v, clock, None).unwrap();
    assert_eq!(r["basis"]["as_of"], clock);
    assert_eq!(r["uses"][0]["need"]["margin_months"], -3);
    assert_eq!(r["uses"][0]["confirmation"], "active");
    assert_eq!(
        run(&v, clock, Some(&r)).unwrap()["comparison"]["replay"],
        "matched"
    );
    for (date, expected) in [
        ("2030-12-31T23:59:59-05:00", "before_deprecation"),
        ("2031-01-01T00:00:00+09:00", "deprecated"),
        ("2035-12-31T23:59:59-05:00", "deprecated"),
        ("2036-01-01T00:00:00+09:00", "disallowed"),
    ] {
        assert_eq!(
            run(&v, date, None).unwrap()["uses"][0]["need"]["standard"],
            expected
        );
    }
}

#[test]
fn separate_timing_records_only_withhold_disputed_fields() {
    let mut v = input();
    v["policies"] = json!([policy()]);
    v["options"] = json!([assertion(
        "plan",
        json!({"candidate":"next","method":"update","conditions":[{"name":"device","contact":"vendor","status":"supported"}]})
    )]);
    for (n, expected) in [(9, -3), (6, 0), (4, 2)] {
        v["timing"] = json!([
            assertion("a", json!({"enterprise_months":n})),
            assertion("b", json!({"preference":"2030-01"})),
            assertion("c", json!({"enterprise_months":n}))
        ]);
        let a = assess(&v);
        assert_eq!(a["uses"][0]["need"]["margin_months"], expected);
        assert_eq!(a["uses"][0]["need"]["preference"], "2030-01");
    }
    let before = assess(&v);
    v["timing"][1]["preference"] = json!("2028-02");
    let after = assess(&v);
    for k in [
        "deadline",
        "requirement",
        "margin_months",
        "latest_start",
        "urgency",
    ] {
        assert_eq!(before["uses"][0]["need"][k], after["uses"][0]["need"][k]);
    }
    assert_eq!(before["uses"][0]["options"][0]["state"], "supported");
    assert_eq!(before["uses"][0]["options"], after["uses"][0]["options"]);
    v["timing"][1]["preference"] = json!("2030-01");
    v["timing"][2]["enterprise_months"] = json!(9);
    let a = assess(&v);
    assert!(a["uses"][0]["need"]["margin_months"].is_null());
    assert_eq!(a["uses"][0]["need"]["preference"], "2030-01");
    assert!(a["uses"][0]["next"]
        .as_array()
        .unwrap()
        .contains(&json!("resolve_timing_conflict")));
}

#[test]
fn integer_representation_does_not_turn_a_duration_into_missing_input() {
    let mut v = input();
    v["policies"] = json!([policy()]);
    v["timing"] = json!([assertion("t", json!({"enterprise_months":9}))]);
    let e = evidence(NOW);
    let base = migration::evaluate_with_knowledge(&e, None, NOW).unwrap();
    let eval = |value: &str| {
        uses::assess(
            &e,
            &base,
            UseInputs {
                context: v
                    .to_string()
                    .replace(
                        "\"enterprise_months\":9",
                        &format!("\"enterprise_months\":{value}"),
                    )
                    .as_bytes(),
                previous: None,
                previous_inventory: None,
            },
        )
    };
    for n in ["9", "9.0", "9e0"] {
        assert_eq!(eval(n).unwrap()["uses"][0]["need"]["margin_months"], -3);
    }
    for n in ["9.5", "-1", "4294967296"] {
        assert!(eval(n).is_err());
    }
}

#[test]
fn display_paths_and_linked_reference_changes_are_scoped() {
    let mut v = input();
    v["locations"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"other","path":"日本/再送 処理.rs","line":42}));
    v["links"][1]["site"] = json!("other");
    let old = assess(&v);
    v["locations"][1]["line"] = json!(43);
    let now = run(&v, NOW, Some(&old)).unwrap();
    assert_eq!(now["comparison"]["uses"][0]["changed"], json!([]));
    assert_eq!(now["comparison"]["uses"][1]["changed"], json!(["links"]));
    for path in [
        "../secret",
        "/etc/file",
        "a/b/../c",
        "c:\\secret",
        "foo/ . /x",
        "a\nb",
        "a//b",
        "a/\u{202e}rs",
        "a/<script>",
    ] {
        v["locations"][1]["path"] = json!(path);
        assert!(run(&v, NOW, None).is_err(), "{path:?}");
    }
    let mut v = input();
    v["scopes"][1] = v["scopes"][0].clone();
    v["scopes"][1]["id"] = json!("alias");
    assert!(run(&v, NOW, None).is_err());
}

#[test]
fn sc13_explicit_horizons_and_qualitative_only_cases() {
    let mut v = input();
    v["uses"][0]["role"] = json!("establish");
    let mut p = policy();
    p["role"] = json!("establish");
    p["standard"] = json!("table4");
    v["policies"] = json!([p]);
    v["timing"] = json!([
        assertion(
            "life",
            json!({"confidentiality_months":120,"criterion":"cr","classification":"priority","exchange":"vulnerable"})
        ),
        assertion(
            "forecast",
            json!({"horizons":[{"id":"a","months":120},{"id":"b","months":144}]})
        ),
        assertion("later", json!({"horizons":[{"id":"c","months":180}]}))
    ]);
    let a = assess(&v);
    assert_eq!(a["uses"][0]["hndl"]["classification"], "priority");
    assert_eq!(a["uses"][0]["hndl"]["missing"], json!(["duration"]));
    v["timing"][1]["enterprise_months"] = json!(24);
    let a = assess(&v);
    for (i, n) in [-24, 0, 36].iter().enumerate() {
        assert_eq!(a["uses"][0]["hndl"]["horizons"][i]["margin_months"], *n);
    }
    v["timing"][2]["horizons"][0]["months"] = json!(168);
    let changed = assess(&v);
    assert_eq!(a["uses"][0]["need"]["margin_months"], -18);
    assert_eq!(a["uses"][0]["need"], changed["uses"][0]["need"]);
    assert_eq!(changed["uses"][0]["hndl"]["classification"], "priority");
    assert_eq!(
        changed["uses"][0]["hndl"]["horizons"][2]["margin_months"],
        24
    );
    v["timing"][0]
        .as_object_mut()
        .unwrap()
        .remove("confidentiality_months");
    let a = assess(&v);
    assert!(a["uses"][0]["hndl"]["classification"].is_null());
    assert_eq!(a["uses"][0]["hndl"]["missing"], json!(["lifetime"]));
}

#[test]
fn sc09_alternatives_preserve_deadline_and_distinguish_untested_conditions() {
    let mut v = input();
    v["policies"] = json!([policy()]);
    v["timing"] = json!([assertion("time", json!({"enterprise_months":9}))]);
    v["options"] = json!([
        assertion(
            "a1",
            json!({"candidate":"next","method":"update","alternative":"a2","conditions":[{"name":"device","contact":"vendor","status":"blocked"}]})
        ),
        assertion(
            "a2",
            json!({"candidate":"next","method":"replace","conditions":[{"name":"delivery","contact":"vendor","status":"unknown"},{"name":"peer","status":"blocked","contact":"partner"}]})
        )
    ]);
    let a = assess(&v);
    let u = &a["uses"][0];
    assert_eq!(u["need"]["urgency"], "shortfall");
    let options = &u["options"];
    assert_eq!(options[0]["state"], "blocked");
    assert_eq!(options[0]["alternative"], options[1]["id"]);
    assert_eq!(options[1]["state"], "unknown");
    assert_eq!(options[1]["missing"][0]["contact"], "vendor");
    assert_eq!(options[1]["tests"], json!([]));
    assert!(options[1]["next"]
        .as_array()
        .unwrap()
        .contains(&json!("test_interoperability")));
    v["options"][1]["conditions"][0]["status"] = json!("supported");
    v["trials"] = json!([assertion(
        "trial",
        json!({"option":"a2","scope":"prod","condition":"interoperability","passed":true,"performed_at":"2026-12-01T00:00:00Z"})
    )]);
    let a = assess(&v);
    let o = &a["uses"][0]["options"][1];
    assert_eq!(o["state"], "supported");
    assert_eq!(o["dependencies"][0]["status"], "blocked");
    assert_eq!(
        o["next"],
        json!(["test_load", "test_rollback", "ask_supplier"])
    );
    v["options"][1]["valid_until"] = json!(NOW);
    let a = assess(&v);
    let o = &a["uses"][0]["options"][1];
    assert_eq!(o["state"], "unknown");
    assert_eq!(o["supported"], json!([]));
    assert_eq!(o["dependencies"][0]["status"], "unknown");
    assert_eq!(o["tests"][0]["applicable"], false);
}

#[test]
fn sc06_role_boundaries_and_sc08_certificate_alone_cannot_prove_exchange() {
    let mut v = input();
    let mut p = policy();
    p.as_object_mut().unwrap().remove("deadline");
    v["policies"] = json!([p]);
    v["timing"] = json!([assertion(
        "t",
        json!({"confidentiality_months":120,"preference":"2030-01"})
    )]);
    let a = assess(&v);
    let u = &a["uses"][0];
    assert!(u["need"]["deadline"].is_null());
    assert!(u["next"]
        .as_array()
        .unwrap()
        .contains(&json!("confirm_key_establishment")));
    assert_eq!(u["hndl"]["missing"], json!(["key_establishment"]));
    for (role, algorithm, table, expected) in [
        ("encrypt", "AES", "table2", "outside_plan"),
        ("verify_archive", "RSA", "outside", "check_permission"),
        ("establish", "ECDH", "table4", "before_deprecation"),
    ] {
        v["uses"][0]["role"] = json!(role);
        v["policies"][0]["role"] = json!(role);
        v["policies"][0]["algorithm"] = json!(algorithm);
        v["policies"][0]["parameters"] = json!("P-256");
        v["policies"][0]["standard"] = json!(table);
        let a = assess(&v);
        assert_eq!(a["uses"][0]["need"]["standard"], expected);
    }
}

#[test]
fn sc05_confirmed_retired_and_unknown_do_not_share_evidence() {
    let mut v = input();
    v["uses"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"optional","operation":"optional","scope":"prod","role":"sign"}));
    let mut retired = assertion("retired", json!({"kind":"usage","value":"unused"}));
    retired["use"] = json!("b");
    v["records"].as_array_mut().unwrap().push(retired);
    let a = assess(&v);
    let s = &a["scopes"][0];
    assert_eq!(s["registered"], 3);
    for k in ["confirmed", "retired", "unknown"] {
        assert_eq!(s[k], 1);
    }
    assert_eq!(a["uses"][1]["links"][0]["evidence"][0], "e");
    v["records"][1]["source"] = json!("test");
    assert_eq!(assess(&v)["scopes"][0]["retired"], 0);
}
