//! Immutable offline cryptographic knowledge. No network or executable records.
mod cache;
mod conditions;
mod loader;
mod messages;
mod migration;
pub use migration::{
    migration_plan, migration_role, DeclaredVersion, MigrationPlan, MigrationRole,
};
mod model;
mod protocol;
mod remediation;
mod selection;
pub use selection::{recipe_digest, GuidanceApplicability, RecipeSelection};
mod validation;
mod yaml;

pub use conditions::condition_dependencies;
pub use loader::KnowledgeSnapshot;
pub use messages::message_dependencies;
pub use model::*;
pub use protocol::{ProtocolIdentity, SourceProjection};
pub use remediation::source_context_dependencies;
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

static BUNDLED_SNAPSHOT: std::sync::OnceLock<std::sync::Arc<KnowledgeSnapshot>> =
    std::sync::OnceLock::new();

/// Isolated regression observers only; never initializes or selects a snapshot.
#[cfg(feature = "test-support")]
#[doc(hidden)]
pub fn bundled_is_initialized() -> bool {
    BUNDLED_SNAPSHOT.get().is_some()
}

fn bundled_handle() -> &'static std::sync::Arc<KnowledgeSnapshot> {
    BUNDLED_SNAPSHOT.get_or_init(|| {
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

/// Optional private derived-cache loading; ordinary bundled APIs remain memory-only.
pub fn bundled_cached(cache_dir: &std::path::Path) -> Result<std::sync::Arc<KnowledgeSnapshot>> {
    KnowledgeSnapshot::from_files_cached(
        BUNDLED_FILES
            .iter()
            .map(|(p, b)| ((*p).to_owned(), b.to_vec()))
            .collect(),
        cache_dir,
    )
    .map(std::sync::Arc::new)
}

fn cache_engine_id() -> &'static str {
    static ID: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ID.get_or_init(|| {
        let mut bytes = CACHE_ENGINE_ID.as_bytes().to_vec();
        bytes.extend(loader::cache_codec_signature());
        sha256(&bytes)
    })
}
