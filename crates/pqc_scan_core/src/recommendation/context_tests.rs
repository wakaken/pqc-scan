use super::*;
use crate::{Evidence, Location, ScannableFile};
fn detection(path: &str, text: &str, start: usize, end: usize) -> Detection {
    let (line, column) = crate::model::line_col_for_offset(text, start);
    Detection {
        rule_id: "TEST".into(),
        location: Location {
            file: path.into(),
            line,
            column,
        },
        evidence: Evidence {
            r#type: "ast".into(),
            r#match: text[start..end].into(),
            snippet_preview: String::new(),
            metadata: BTreeMap::new(),
        },
    }
}
fn finding(d: &Detection) -> Finding {
    Finding {
        finding_id: "finding".into(),
        rule_id: d.rule_id.clone(),
        category: "CryptoAPI".into(),
        risk: pqc_scan_rules::Risk::QuantumVulnerable,
        severity: pqc_scan_rules::Severity::High,
        confidence: 0.9,
        description: String::new(),
        migration_hint: String::new(),
        location: d.location.clone(),
        evidence: d.evidence.clone(),
        recommended_actions: vec![],
        source_snippet: None,
    }
}
#[test]
fn metadata_does_not_mint_call_context_and_conflicting_spans_stay_unknown() {
    let mut d = detection("input.js", "RSA", 0, 3);
    d.evidence
        .metadata
        .insert("occurrence.kind".into(), "api_call_reference".into());
    let f = finding(&d);
    let facts = bind(
        Path::new("."),
        vec![],
        std::slice::from_ref(&f),
        &mut BTreeSet::new(),
    );
    assert_eq!(facts["finding"]["occurrence.kind"], "unknown");
    let a = SourceOccurrence::syntax(&d, (0, 3), "javascript", SourceKind::ApiCall);
    assert_eq!(a.premises()["occurrence.kind"], "unknown");
    let mut b = a.clone();
    b.span = (0, 4);
    let facts = bind(Path::new("."), vec![a, b], &[f], &mut BTreeSet::new());
    assert_eq!(facts["finding"]["occurrence.binding"], "conflict");
    assert!(!facts["finding"].contains_key("occurrence.operation"));
}
#[test]
fn inspected_snapshot_validation_handles_unicode_and_many_same_line_occurrences() {
    let text = format!("é{}", " RSA".repeat(4096));
    let path = "input.js";
    let file = ScannableFile::from_bytes(path.into(), text.as_bytes().to_vec());
    let mut values: Vec<_> = text
        .match_indices("RSA")
        .map(|(start, _)| {
            SourceOccurrence::syntax(
                &detection(path, &text, start, start + 3),
                (start, start + 3),
                "javascript",
                SourceKind::NameLiteral,
            )
        })
        .collect();
    let mut forged = values[0].clone();
    forged.file = "elsewhere.js".into();
    values.push(forged);
    validate_file(&file, &mut values);
    assert_eq!(values.len(), 4096);
    let range = 0..text.len();
    values[0].mark_display(std::slice::from_ref(&range));
    assert_eq!(values[0].premises()["occurrence.kind"], "display_text");
}
