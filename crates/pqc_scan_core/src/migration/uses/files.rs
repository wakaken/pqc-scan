//! Bounded file adapter for the CLI. The browser supplies the same inputs as byte slices.
use super::{bounded, InputFormat, Result, INPUT_LIMIT, RESULT_LIMIT};
use std::path::Path;

pub fn read_context(path: &Path) -> Result<Vec<u8>> {
    Ok(bounded::read(path, INPUT_LIMIT)?.0)
}
pub fn read_previous(path: &Path) -> Result<Vec<u8>> {
    Ok(bounded::read(path, RESULT_LIMIT)?.0)
}
pub fn read_inventory(path: &Path) -> Result<Vec<u8>> {
    Ok(bounded::read(path, InputFormat::InventoryV1.byte_limit())?.0)
}
