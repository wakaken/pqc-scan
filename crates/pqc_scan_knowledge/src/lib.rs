//! Immutable offline cryptographic knowledge. No network or executable records.
mod conditions;
mod loader;
mod messages;
mod model;
mod validation;
mod yaml;

pub use conditions::condition_dependencies;
pub use loader::KnowledgeSnapshot;
pub use messages::message_dependencies;
pub use model::*;
pub use yaml::validate_yaml;

use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("knowledge_input_unavailable")]
    InputUnavailable,
    #[error("knowledge_invalid_data")]
    InvalidData,
    #[error("knowledge_resource_limit")]
    ResourceLimit,
    #[error("knowledge_unsupported_capability")]
    UnsupportedCapability,
    #[error("knowledge_invalid_reference")]
    InvalidReference,
    #[error("knowledge_conflicting_records")]
    Conflict,
    #[error("knowledge_digest_mismatch")]
    DigestMismatch,
    #[error("knowledge_unsupported_platform")]
    UnsupportedPlatform,
}

pub type Result<T> = std::result::Result<T, Error>;

pub fn sha256(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

pub fn bundled() -> &'static KnowledgeSnapshot {
    bundled_handle().as_ref()
}

pub fn bundled_shared() -> std::sync::Arc<KnowledgeSnapshot> {
    std::sync::Arc::clone(bundled_handle())
}

fn bundled_handle() -> &'static std::sync::Arc<KnowledgeSnapshot> {
    static SNAPSHOT: std::sync::OnceLock<std::sync::Arc<KnowledgeSnapshot>> =
        std::sync::OnceLock::new();
    SNAPSHOT.get_or_init(|| {
        std::sync::Arc::new(
            KnowledgeSnapshot::from_files(
                BUNDLED_FILES
                    .iter()
                    .map(|(p, b)| ((*p).to_owned(), b.to_vec()))
                    .collect(),
            )
            .expect("validated bundled knowledge"),
        )
    })
}

include!(concat!(env!("OUT_DIR"), "/bundle.rs"));

#[cfg(test)]
mod tests;
