//! Produce immutable review bindings for bundled compact-copy inputs.
use pqc_scan_knowledge::{Body,bundled,sha256};
fn main(){
    let mut bindings=std::collections::BTreeMap::new();
    for record in bundled().records(){
        let relevant=match &record.body {
            Body::Message{fields,..}=>fields.get("output_id").is_some_and(|id|id.starts_with("reference.")),
            Body::Capability{..}=>true,
            _=>false,
        };
        if relevant {bindings.insert(record.id.clone(),sha256(&serde_json::to_vec(&record.body).unwrap()));}
    }
    println!("{}",serde_json::to_string_pretty(&bindings).unwrap());
}
