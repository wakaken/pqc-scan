mod repository_context;
pub use repository_context::RepositoryContext;
pub mod file_selection;
pub use file_selection::{FileSelection, ScanSelection};
pub mod application;
pub mod assessment;
pub mod classifier;
pub mod compat;
pub mod crypto_graph;
mod detector;
pub use detector::Detector;
pub mod diagnostic;
pub mod diff;
mod domain;
pub mod error;
pub mod identity;
pub mod inventory;
pub mod knowledge;
pub mod migration;
pub mod model;
pub mod observation;
pub mod pipeline;
pub mod policy;
pub mod privacy;
pub mod probe;
pub mod recommendation;
pub mod risk;
pub mod safe_output;
mod safe_read;
pub mod target_policy;
mod text_encoding;
pub mod walker;

pub use diagnostic::{
    CoverageSummary, DetectorOutcome, DetectorStatus, DiagnosticCode, DiagnosticDisposition,
    DiagnosticStage, DiagnosticsReport, InspectionScope, InspectionStatus, ScanDiagnostic,
    ScanDocument,
};
pub use inventory::{NativeOptions, NativeScan};
pub use model::{
    CbomEntry, CodeExample, DependencySbomEntry, Detection, Evidence, Finding, Location,
    RecommendedAction, ScanConfig, ScanResult, ScanSummary, ScannableFile, SourceSnippet,
    SourceSnippetLine,
};
pub use observation::{ObservationDraft, ObservationMethod, PublicCertificateFacts};
pub use pipeline::{scan_repository, scan_repository_detailed, scan_repository_native};

#[cfg(feature = "probe-transport")]
pub mod probe_transport;
