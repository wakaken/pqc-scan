pub mod budget;
pub mod certificate_detector;
pub use budget::DetectorBudget;
mod comment_filter;
pub mod dependency_detector;
pub mod regex_detector;
mod source_facts;
pub use source_facts::graph::GraphCollector;
mod source_kind;
mod template_source;
pub mod tree_sitter_detector;

use std::sync::Arc;

use pqc_scan_core::Detector;

pub fn default_detectors() -> Vec<Arc<dyn Detector>> {
    vec![
        Arc::new(tree_sitter_detector::TreeSitterDetector),
        Arc::new(regex_detector::RegexDetector),
        Arc::new(dependency_detector::DependencyDetector),
        Arc::new(certificate_detector::clock_snapshot()),
    ]
}
