#!/usr/bin/env python3
"""Explain exact raw differences; never modify or overwrite exported evidence."""
import copy,hashlib,json,re
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
BASE=ROOT/'target/verification/remediation-5uy8k5pq/reports'
OUT=ROOT/'tasks/103/evidence/followup-compat-v6'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
receipts=[]
for locale in ('en','ja','comments'):
 oldroot,newroot=BASE/locale,OUT/'reports'/locale
 for name in ('cbom.json','dependency-sbom.json','report.sarif'):
  assert (oldroot/name).read_bytes()==(newroot/name).read_bytes(),name
 for name in ('report.json','diagnostics.json'):
  old,new=load(oldroot/name),load(newroot/name)
  timestamp=dict(before=old['generated_at'],after=new['generated_at'])
  old['generated_at']=new['generated_at']
  assert old==new,name
  receipts.append(dict(locale=locale,file=name,only_difference='/generated_at',values=timestamp))
 old,new=load(oldroot/'scan.inventory.v1.json'),load(newroot/'scan.inventory.v1.json')
 assert len(old['observations'])==len(new['observations'])
 mapping={}
 for a,b in zip(old['observations'],new['observations']):
  aa=copy.deepcopy(a);aa['id']=b['id'];assert aa==b,'Nonvolatile observation payload/order changed'
  assert re.fullmatch('observation-v1-[0-9a-f]{64}',a['id']) and re.fullmatch('observation-v1-[0-9a-f]{64}',b['id'])
  mapping[a['id']]=b['id']
 assert len(set(mapping.values()))==len(mapping)==len(old['observations'])
 explicit=copy.deepcopy(old)
 explicit['run']['id']=new['run']['id'];explicit['run']['generated_at']=new['run']['generated_at']
 for row in explicit['observations']:row['id']=mapping[row['id']]
 for row in explicit['legacy_associations']:row['observation_ids']=[mapping[k] for k in row['observation_ids']]
 explicit['unassociated_observation_ids']=[mapping[k] for k in explicit['unassociated_observation_ids']]
 for row in explicit['legacy_loss_records']:row['observation_id']=mapping[row['observation_id']]
 assert explicit==new,'Native changes outside exact run/observation/ref paths'
 ids=set(mapping.values())
 assert all(k in ids for r in new['legacy_associations'] for k in r['observation_ids'])
 assert set(new['unassociated_observation_ids'])<=ids
 mdold,mdnew=(oldroot/'report.md').read_text(),(newroot/'report.md').read_text()
 edits=[]
 for a,b in mapping.items():
  count=mdold.count(a)
  if count:mdold=mdold.replace(a,b);edits.append(dict(old_id=a,new_id=b,occurrences=count))
 pattern=r'(?m)^(?:Generated|作成日時): .+$'
 oldtime=re.findall(pattern,mdold);newtime=re.findall(pattern,mdnew)
 assert len(oldtime)==len(newtime)==1
 mdold=mdold.replace(oldtime[0],newtime[0],1)
 assert mdold==mdnew,'Markdown difference outside documented timestamp/run-bound observation labels'
 oldk,newk=load(oldroot/'scan.knowledge.v2.json'),load(newroot/'scan.knowledge.v2.json')
 for root,k in ((oldroot,oldk),(newroot,newk)):
  for name,binding in k['artifacts']['files'].items():
   assert sha(root/name)==binding['sha256'] and (root/name).stat().st_size==binding['bytes'],name
 kcheck=copy.deepcopy(oldk);kcheck['artifacts']['files']=newk['artifacts']['files']
 assert kcheck==newk,'Knowledge receipt semantic/source change'
 receipts.append(dict(locale=locale,native_observations=len(mapping),exact_bijection=mapping,stable_occurrence_keys_and_all_other_facts=True,all_reference_paths_checked=True,run_before=old['run'],run_after=new['run'],run_identity_basis='Unchanged inventory.rs::build: generated_at + process ID + per-process ordinal; observation IDs include that run',markdown_timestamp_before=oldtime,markdown_timestamp_after=newtime,markdown_exact_observation_replacements=edits,knowledge_artifact_bindings_recomputed=True))
(OUT/'assessed-comparison.json').write_text(json.dumps(dict(status='passed',raw_comparison_sha256=sha(OUT/'raw-comparison.json'),receipts=receipts,scope='Exact raw deltas retained; no report bytes normalized or overwritten. No Finding/asset/order/risk/evidence/schema changes.'),indent=2)+'\n')
print('All fixed-input non-HTML differences are explicitly explained and reference-consistent.')
