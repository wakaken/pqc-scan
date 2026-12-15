//! Shared access to validated assessment input and identity checks.
use super::{Error, Result};
use serde_json::Value;
use std::collections::BTreeMap;
pub(super) fn rows<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}
pub(super) fn field<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or_default()
}
pub(super) fn check(ok: bool) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(Error::InvalidReference)
    }
}
pub(super) fn id_map<'a>(v: &'a Value, k: &str) -> Result<BTreeMap<&'a str, &'a Value>> {
    let mut map = BTreeMap::new();
    for x in rows(v, k) {
        check(map.insert(field(x, "id"), x).is_none())?;
    }
    Ok(map)
}
