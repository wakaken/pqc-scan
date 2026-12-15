pub type Result<T> = std::result::Result<T, Error>;
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("input_unavailable")]
    InputUnavailable,
    #[error("invalid_input")]
    InvalidInput,
    #[error("resource_limit")]
    ResourceLimit,
    #[error("unsupported_format")]
    UnsupportedFormat,
    #[error("unsupported_version")]
    UnsupportedVersion,
    #[error("invalid_reference")]
    InvalidReference,
    #[error("contradictory_saved_facts")]
    ContradictorySavedFacts,
    #[error("invalid_context_binding")]
    InvalidContextBinding,
    #[error("ambiguous_binding")]
    AmbiguousContextBinding,
    #[error("input_binding_mismatch")]
    InputBindingMismatch,
    #[error("invalid_time")]
    InvalidTime,
    #[error("unsafe_output")]
    UnsafeOutput,
}
