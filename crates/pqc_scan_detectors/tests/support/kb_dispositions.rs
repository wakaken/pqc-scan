//! Preserve frozen inputs and original labels while applying exact reviewed corrections.
use serde_json::Value;
pub fn expectation(case: &Value, bytes: &[u8]) -> Value {
    assert_eq!(
        pqc_scan_knowledge::sha256(bytes),
        case["sha256"].as_str().unwrap()
    );
    let dispositions: Value = serde_json::from_str(include_str!(
        "../fixtures/v06-frozen-source-dispositions.json"
    ))
    .unwrap();
    let Some(row) = dispositions["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["case_id"] == case["id"])
    else {
        return case["expectation"].clone();
    };
    assert_eq!(row["path"], case["path"]);
    assert_eq!(row["source_sha256"], case["sha256"]);
    assert_eq!(row["original_expectation"], case["expectation"]);
    row["updated_expectation"].clone()
}
