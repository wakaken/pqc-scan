#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputReceipt {
    pub path: std::path::PathBuf,
    pub sha256: String,
    pub bytes: u64,
}
