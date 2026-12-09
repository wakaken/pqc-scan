#!/usr/bin/env python3
"""Exact intended source/preview deltas; no broad output normalization or writes on import."""
import copy,hashlib,json,re
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
BASE=ROOT/'tasks/103/evidence/followup-compat-v6/reports'
OUT=ROOT/'tasks/103/evidence/selective-compat-01'
INPUT=ROOT/'target/verification/remediation-5uy8k5pq/inputs'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
MANIFESTS={'Cargo.toml','Cargo.lock','Gemfile','Gemfile.lock','gems.rb','gems.locked','pom.xml','package.json','package-lock.json','pnpm-lock.yaml','requirements.txt','go.mod','composer.json','composer.lock','Pipfile.lock','poetry.lock','build.gradle','build.gradle.kts','gradle.lockfile','Directory.Packages.props','Directory.Build.props','packages.config','packages.lock.json','global.json','vcpkg.json','vcpkg-configuration.json','conanfile.txt','conan.lock','CMakeLists.txt'}
def source_body(snippet):
 if not snippet:return ''
 return ''.join('    '+('>' if r['highlighted'] else ' ')+' '+str(r['line'])+' '+r['text'].replace('\r\n','\n').replace('\r','\n').replace('\n','\n    ')+'\n' for r in snippet['lines'])
def assess():
 receipts=[]
 for locale in ('en','ja','comments'):
  oldroot,newroot=BASE/locale,OUT/'reports'/locale
  for name in ('cbom.json','dependency-sbom.json','report.sarif'):
   assert (oldroot/name).read_bytes()==(newroot/name).read_bytes(),name
  old,new=load(oldroot/'report.json'),load(newroot/'report.json')
  timestamp=dict(before=old['generated_at'],after=new['generated_at']);old['generated_at']=new['generated_at']
  changes=[];md_pairs=set()
  assert len(old['findings'])==len(new['findings'])
  for a,b in zip(old['findings'],new['findings']):
   assert a['finding_id']==b['finding_id'] and a['location']==b['location']
   if a.get('source_snippet')==b.get('source_snippet') and a['evidence']['snippet_preview']==b['evidence']['snippet_preview']:continue
   location=a['location'];file=Path(location['file']);assert file.name in MANIFESTS or file.suffix in ('.gemspec','.csproj','.cmake'),file
   source=b.get('source_snippet')
   if source:
    # pipeline.rs497-510 replaces producer previews with this exact protected
    # source-window projection, after identity/native construction.
    expected_preview=' '.join(row['text'] for row in source['lines'])[:240]
   else:
    meta=a['evidence']['metadata'];kind=a['evidence']['type'];assert kind in ('dependency','dependency_inventory','sbom_dependency'),kind
    expected_preview=meta['dep_ecosystem']+' '+meta['dep_name']
    if kind!='dependency_inventory':expected_preview+=' '+meta['dep_version']
    expected_preview=expected_preview.strip();expected_preview=expected_preview if len(expected_preview)<=20 else expected_preview[:8]+'***'+expected_preview[-6:]
   assert b['evidence']['snippet_preview']==expected_preview,('Unexpected preview',file)
   assert a['evidence']['snippet_preview']=='[masked-sensitive-file-content]'
   raw=(INPUT/('comments' if locale=='comments' else 'positive')/file).read_text().splitlines()
   source=b.get('source_snippet');hit=location['line']
   if source:
    expected=list(range(max(1,hit-2),min(len(raw),hit+2)+1));assert [r['line'] for r in source['lines']]==expected
    for row in source['lines']:
     # Changed canonical manifests are public fixtures. The exact inspected raw
     # lines, including the established240character display bound, are required.
     literal=raw[row['line']-1].replace('\r','');literal=literal[:240]+'...' if len(literal)>240 else literal
     assert row['text']==literal,(file,row)
     assert row['highlighted']==(row['line']==hit)
   else:assert hit==0
   md_pairs.add((source_body(a.get('source_snippet')),source_body(source)))
   changes.append(dict(finding_id=a['finding_id'],location=location,before_source=a.get('source_snippet'),after_source=source,before_preview=a['evidence']['snippet_preview'],after_preview=b['evidence']['snippet_preview'],reason='Explicit user-authorized protected inspected manifest source; exact public fixture lines and original coordinates verified'))
   a['source_snippet']=copy.deepcopy(source);a['evidence']['snippet_preview']=b['evidence']['snippet_preview']
  assert old==new,'Report changed outside exact source/preview/generated_at paths'
  oldd,newd=load(oldroot/'diagnostics.json'),load(newroot/'diagnostics.json');oldd['generated_at']=newd['generated_at'];assert oldd==newd
  oldinv,newinv=load(oldroot/'scan.inventory.v1.json'),load(newroot/'scan.inventory.v1.json');mapping={}
  assert len(oldinv['observations'])==len(newinv['observations'])
  for a,b in zip(oldinv['observations'],newinv['observations']):
   aa=copy.deepcopy(a);aa['id']=b['id'];assert aa==b,'Nonvolatile native payload/order changed'
   assert re.fullmatch('observation-v1-[0-9a-f]{64}',a['id']) and re.fullmatch('observation-v1-[0-9a-f]{64}',b['id']);mapping[a['id']]=b['id']
  assert len(set(mapping.values()))==len(mapping)==len(oldinv['observations'])
  check=copy.deepcopy(oldinv);check['run']['id']=newinv['run']['id'];check['run']['generated_at']=newinv['run']['generated_at']
  for row in check['observations']:row['id']=mapping[row['id']]
  for row in check['legacy_associations']:row['observation_ids']=[mapping[k] for k in row['observation_ids']]
  check['unassociated_observation_ids']=[mapping[k] for k in check['unassociated_observation_ids']]
  for row in check['legacy_loss_records']:row['observation_id']=mapping[row['observation_id']]
  assert check==newinv,'Native change outside exact run IDs and associated reference paths'
  ids=set(mapping.values());assert all(k in ids for row in newinv['legacy_associations'] for k in row['observation_ids']);assert set(newinv['unassociated_observation_ids'])<=ids
  mdold,mdnew=(oldroot/'report.md').read_text(),(newroot/'report.md').read_text()
  replacements=[]
  for a,b in mapping.items():
   count=mdold.count(a)
   if count:mdold=mdold.replace(a,b);replacements.append(dict(old_id=a,new_id=b,count=count))
  pattern=r'(?m)^(?:Generated|作成日時): .+$';oldt=re.findall(pattern,mdold);newt=re.findall(pattern,mdnew);assert len(oldt)==len(newt)==1;mdold=mdold.replace(oldt[0],newt[0],1)
  block=re.compile(r'(<a id="source-(\d+)"></a>\n\n### [^\n]+\n\n)((?:    [^\n]*\n)+)')
  before_blocks={m[1]:m for m in block.findall(mdold)};after_blocks={m[1]:m for m in block.findall(mdnew)};assert before_blocks.keys()==after_blocks.keys()
  changed_blocks=[]
  def update(m):
   header,key,body=m.groups();after=after_blocks[key];assert header==after[0]
   if body!=after[2]:assert (body,after[2]) in md_pairs,'Unexplained Markdown source block';changed_blocks.append(key)
   return header+after[2]
  mdold=block.sub(update,mdold);assert mdold==mdnew,'Markdown changed outside exact identified source blocks/run labels/timestamp'
  oldk,newk=load(oldroot/'scan.knowledge.v2.json'),load(newroot/'scan.knowledge.v2.json')
  assert oldk['artifacts']['files'].keys()==newk['artifacts']['files'].keys()
  for root,k in ((oldroot,oldk),(newroot,newk)):
   for name,binding in k['artifacts']['files'].items():
    assert set(binding)=={'bytes','sha256'}
    assert sha(root/name)==binding['sha256'] and (root/name).stat().st_size==binding['bytes']
  kcheck=copy.deepcopy(oldk);kcheck['artifacts']['files']=newk['artifacts']['files'];assert kcheck==newk
  receipts.append(dict(locale=locale,source_changes=changes,report_generated_at=timestamp,native_observations=len(mapping),exact_native_bijection=mapping,all_other_finding_and_native_facts_unchanged=True,markdown_changed_source_blocks=changed_blocks,markdown_exact_observation_replacements=replacements,markdown_generated_before=oldt,markdown_generated_after=newt,knowledge_artifact_bindings_verified=True))
 return dict(status='passed',raw_comparison_sha256=sha(OUT/'raw-comparison.json'),receipts=receipts,scope='Original raw exports/deltas retained. Exact explicitly authorized source/preview changes and run volatility only; no detection/ID/risk/order/selection/schema change.')
if __name__=='__main__':
 result=assess();path=OUT/'assessed-comparison.json'
 if path.exists():raise SystemExit('Refuse assessment overwrite')
 path.write_text(json.dumps(result,indent=2)+'\n');print('All source-only display refinements and run-bound deltas exactly verified.')
