from pathlib import Path
import json,hashlib,copy
out=Path(__file__).resolve().parent/'evidence/20261206-examples-01';root=out/'cli-v3'
old=json.loads((root/'baseline/report.sarif').read_text());en=json.loads((root/'reports/en/report.sarif').read_text());ja=json.loads((root/'reports/ja/report.sarif').read_text());assert en==ja
findings=json.loads((root/'reports/en/report.json').read_text())['findings'];rows=[]
assert len(old['runs'][0]['results'])==len(en['runs'][0]['results'])==len(findings)
for prior,now,f in zip(old['runs'][0]['results'],en['runs'][0]['results'],findings):
 a=copy.deepcopy(prior);b=copy.deepcopy(now)
 for x in [a,b]:
  x['message']['text']=x['message']['text'].split(' | next_actions=',1)[0]
  x['properties'].pop('recommended_actions',None)
 assert a==b
 loc=now['locations'][0]['physicalLocation'];region=loc['region']
 assert f['rule_id']==now['ruleId'] and f['location']['file']==loc['artifactLocation']['uri'] and f['location']['line']==region['startLine']
 if 'startColumn' in region:assert f['location']['column']==region['startColumn']
 expected=[f"{a['title']} ({a['priority']})" for a in f.get('recommended_actions',[])[:4]]
 assert now['properties'].get('recommended_actions',[])==expected
 if now!=prior:rows.append({'ruleId':now['ruleId'],'location':loc,'change':'Existing next_actions text and first-four recommended_actions titles only; schema/identity/risk/locations unchanged'})
assert old['runs'][0]['tool']==en['runs'][0]['tool']
(out/'sarif-compat-v3.json').write_text(json.dumps({'localeInvariant':True,'legacySemanticsExceptApprovedGuidanceTitlesExact':True,'existingFirstFourTitleProjectionMatchesJson':True,'noFixesOrArtifactChanges':True,'changedGuidanceResults':rows,'scope':'Existing SARIF title projection; new full optional guidance properties remain task100.','sha256':{str(p.relative_to(out)):hashlib.sha256(p.read_bytes()).hexdigest() for p in [root/'baseline/report.sarif',root/'reports/en/report.sarif',root/'reports/ja/report.sarif']}},indent=2)+'\n')
missing=sorted(p.name for p in (out.parents[3]/'tasks').iterdir() if p.is_dir() and len(p.name)==3 and p.name.isdigit() and not (p/'task.yaml').exists());assert missing==['089','090']
(out/'original-task-ids-context.json').write_text(json.dumps({'missingDirectDefinitions':missing,'actualFailure':'v2-original-core-task-ids.json','wrongPackageInvocation':'v2-original-task-ids.json','disposition':'Preserved historical evidence-only task directories; unchanged accepted selected-source capture contains direct definitions, not historical records. No definitions invented, history removed or test weakened.'},indent=2)+'\n')
print('PASS SARIF guidance projection/legacy invariants',len(rows),'changed guidance results')
