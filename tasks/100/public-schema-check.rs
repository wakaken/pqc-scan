//! Fixed offline schema verifier for actual task100 CLI artifacts.
use serde_json::Value;
use std::{env,fs,path::Path};
fn check_tree(path:&Path,metadata:&jsonschema::Validator,sarif:&jsonschema::Validator,knowledge:&jsonschema::Validator)->usize {
 let mut count=0;
 for entry in fs::read_dir(path).unwrap() {
  let p=entry.unwrap().path();
  if p.is_dir() { count+=check_tree(&p,metadata,sarif,knowledge); continue; }
  if p.file_name().unwrap()=="scan.knowledge.v2.json" {
   let value:Value=serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
   knowledge.validate(&value).unwrap();count+=1;
  } else if p.file_name().unwrap()=="report.sarif" {
   let value:Value=serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
   if let Err(error)=sarif.validate(&value) {panic!("{}: {}",p.display(),error);}
   for run in value["runs"].as_array().unwrap() {
    for result in run["results"].as_array().unwrap() {
     assert!(result.get("fixes").is_none() && result.get("artifactChanges").is_none());
     for action in result["properties"].get("guidance").and_then(Value::as_array).into_iter().flatten() {
      if let Some(meta)=action.get("remediation") {if meta["schema_version"]==2 {metadata.validate(meta).unwrap();count+=1;}}
     }
    }
   }
  } else if p.file_name().unwrap()=="report.json" {
   let value:Value=serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
   for finding in value["findings"].as_array().unwrap() {
    for action in finding.get("recommended_actions").and_then(Value::as_array).into_iter().flatten() {
     if let Some(meta)=action.get("remediation") {if meta["schema_version"]==2 {metadata.validate(meta).unwrap();count+=1;}}
    }
   }
  }
 }
 count
}
fn main() {
 let args:Vec<_>=env::args().collect();assert_eq!(args.len(),5);
 let metadata:Value=serde_json::from_slice(&fs::read(&args[1]).unwrap()).unwrap();
 let sarif:Value=serde_json::from_slice(&fs::read(&args[2]).unwrap()).unwrap();
 let metadata=jsonschema::options().should_validate_formats(true).build(&metadata).unwrap();
 let sarif=jsonschema::options().should_validate_formats(true).build(&sarif).unwrap();
 let knowledge:Value=serde_json::from_slice(&fs::read(&args[4]).unwrap()).unwrap();
 let knowledge=jsonschema::options().should_validate_formats(true).build(&knowledge).unwrap();
 let count=check_tree(Path::new(&args[3]),&metadata,&sarif,&knowledge);
 assert!(count>0);println!("PASS: {count} actual JSON/SARIF remediation objects; SARIF 2.1.0 schema and no patches");
}
