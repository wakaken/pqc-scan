"""Synthetic Matched UI-state control; never working-example/deployment admission."""
from pathlib import Path
import hashlib,json,os,subprocess,sys
R=Path(__file__).resolve().parents[2];E=R/'tasks/101/evidence/20261208-guidance-01'
sys.path.insert(0,str(R/'scripts'));import evidence_identity
sha=lambda b:hashlib.sha256(b).hexdigest()
kb=E/'synthetic-ui-kb-v2';kb.mkdir(exist_ok=False)
manifest=json.loads((R/'knowledge/manifest.json').read_text());files={x['path']:(R/'knowledge'/x['path']).read_bytes() for x in manifest['files']}
parsed={name:json.loads(raw) for name,raw in files.items() if name.startswith('curated/')}
messages=[row for rows in parsed.values() for row in rows if row['body']['kind']=='message' and row['body']['fields'].get('output_id')=='reference.node-crypto-js']
caps={v for msg in messages for k,v in msg['body']['fields'].items() if k.startswith('remediation.capability.')}
receipt_id='src:synthetic-ui-state-only'
cap_map={name:'cap:synthetic-ui-'+str(i) for i,name in enumerate(sorted(caps))}
receipt=None
for rows in parsed.values():
 extras=[]
 for row in rows:
  if row['body']['kind']=='source' and row['body'].get('authority')=='implementation_evidence' and row['body'].get('document')=='Remediation execution receipt v1' and receipt is None:
   receipt=json.loads(json.dumps(row))
  if row['id'] in caps:
   cloned=json.loads(json.dumps(row));cloned['id']=cap_map[row['id']]
   cloned['reviewed_by']='Synthetic renderer state control only; not real operation admission'
   cloned['body']['when']=[{'operator':'equal','field':'project.runtime.node.declared_version','value':'25.9.0'}]
   extras.append(cloned)
 rows.extend(extras)
assert receipt is not None
receipt.update(id=receipt_id,reviewed_by='Synthetic renderer state control only; not real operation admission',reviewed_at='2026-12-08',supersedes=[],evidence=[])
receipt['body'].update(publisher='Owned synthetic UI-state fixture',edition='test-only UI state 1',uri='https://example.invalid/synthetic-ui-state-only',sha256=sha(b'Synthetic UI-state control; not working-example/deployment admission'),retrieved_at='2026-12-08')
# Keep the validated receipt source shape while assigning a new test-only identity.
next(rows for rows in parsed.values() if any(r['body']['kind']=='source' for r in rows)).append(receipt)
for msg in messages:
 fields=msg['body']['fields'];lang=msg['body']['language']
 for key in list(fields):
  if key.startswith('remediation.migration.'):del fields[key]
 fields['title']='Synthetic UI-state control; not working-example/deployment admission' if lang=='en' else '表示状態の検証用データです。実例の動作承認・配備対応を示すものではありません。'
 fields['rationale']=fields['title']
 for key in list(fields):
  if key.startswith('remediation.capability.'):fields[key]=cap_map[fields[key]]
 values=[msg['body']['action_id']]+[fields[k] for k in ['remediation.kind','example.language','example.before','example.after']]
 for key in sorted(k for k in fields if k.startswith('remediation.capability.')):values.extend([key,fields[key]])
 digest=sha(json.dumps(values,ensure_ascii=False,separators=(',',':')).encode())
 msg['evidence']=[e for e in msg['evidence'] if not e['scope'].startswith('remediation.execution.v1:')]
 msg['evidence'].append({'source_ref':receipt_id,'locator':'Synthetic renderer state only; not operation proof','scope':'remediation.execution.v1:'+digest})
for name,rows in parsed.items():files[name]=json.dumps(rows,ensure_ascii=False,separators=(',',':')).encode()
for entry in manifest['files']:entry['sha256']=sha(files[entry['path']])
for name,raw in files.items():
 p=kb/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(raw)
(kb/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
source=E/'synthetic-ui-input-v2';source.mkdir();(source/'app.cjs').write_bytes((E/'focused-inputs/java-node/crypto-js/app.cjs').read_bytes());(source/'package.json').write_text('{"engines":{"node":"25.9.0"}}')
binary=R/'target/task101-binaries/final5-default-build';bh=sha(binary.read_bytes());before=evidence_identity.source_identity(R);rows=[]
for lang in ['en','ja']:
 out=E/'reports'/('synthetic-matched-v2-'+lang)
 argv=[str(binary),'scan',str(source),'--rules-dir',str(R/'rules'),'--kb-dir',str(kb),'--format','all','--lang',lang,'--out-dir',str(out)]
 p=subprocess.run(argv,cwd=R,env=dict(os.environ,XDG_CACHE_HOME=str(R/'target/task101-synthetic-ui-cache-v2')),capture_output=True,text=True,timeout=120)
 rows.append(dict(command=argv,exit=p.returncode,stdout=p.stdout,stderr=p.stderr,files={q.name:sha(q.read_bytes()) for q in out.iterdir() if q.is_file()} if out.exists() else {}))
 if p.returncode:
  (E/'synthetic-ui-control-v2-failure.json').write_text(json.dumps(rows,indent=2)+'\n')
 assert p.returncode==0,p.stderr
 payload=json.loads((out/'report.json').read_text());actions=[a for f in payload['findings'] for a in f.get('recommended_actions',[]) if a['action_id']=='reference.node-crypto-js'];assert actions and all(a['remediation']['applicability']=='matched' for a in actions),actions
assert bh==sha(binary.read_bytes()) and evidence_identity.same_source(before,evidence_identity.source_identity(R))
(E/'synthetic-ui-control-v2.json').write_text(json.dumps(dict(purpose='Synthetic renderer state only, not working-example/deployment admission. New test-only receipt and predicate; production KB/code and historical operation evidence unchanged.',source=before,binarySha256=bh,kbManifestSha256=sha((kb/'manifest.json').read_bytes()),capabilityIds=sorted(caps),syntheticReceiptId=receipt_id,cases=rows),indent=2,ensure_ascii=False)+'\n')
print('Synthetic matched ENJA control PASS')
