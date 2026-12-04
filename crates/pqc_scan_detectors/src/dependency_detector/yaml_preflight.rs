//! Share the bounded YAML node-property guard with knowledge loading.
use super::decode::Failure;

pub(super) fn inspect(text: &str) -> Result<(), Failure> {
    pqc_scan_knowledge::validate_yaml(text).map_err(|error| match error {
        pqc_scan_knowledge::Error::ResourceLimit => Failure::Limit,
        _ => Failure::Unsupported,
    })
}
