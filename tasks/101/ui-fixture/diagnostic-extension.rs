// Test-only extension appended to diagnostic.rs in a disposable source copy.
// Never compiled into the product or used to admit a recipe/deployment.
impl ScanDocument {
    pub fn task101_synthetic_matched_renderer_control(&mut self) -> usize {
        let targets: Vec<_> = self.legacy.findings.iter().flat_map(|finding| {
            assert_eq!(finding.location.file, "app.cjs");
            finding.recommended_actions.iter()
                .filter(|action| action.action_id == "reference.node-crypto-js")
                .map(|action| (finding.finding_id.clone(), action.clone()))
        }).collect();
        assert!(!targets.is_empty());
        for (finding_id, action) in &targets {
            assert!(action.title.contains("Synthetic UI-state control"));
            let bound = self.remediation_guidance.get_mut(&(finding_id.clone(), action.action_id.clone())).expect("selected private binding");
            assert!(bound.matches(action));
            assert!(bound.migration.is_none());
            assert_eq!(bound.guidance.applicability, pqc_scan_knowledge::GuidanceApplicability::Conditional);
            assert_eq!(bound.guidance.unresolved_conditions, std::collections::BTreeSet::from(["target.deployment".to_string()]));
            bound.guidance.unresolved_conditions.clear();
            bound.guidance.applicability = pqc_scan_knowledge::GuidanceApplicability::Matched;
        }
        targets.len()
    }
}
