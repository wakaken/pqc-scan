"""Scan only previously reviewed owned static inputs for the earlier families."""
from pathlib import Path
import importlib.util,json,re
R=Path(__file__).resolve().parents[2]
spec=importlib.util.spec_from_file_location('public_cli',R/'tasks/100/public-cli-check.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
rows=[];pattern=re.compile(r'(?i)task\d{3}|tasks/\d{3}/|\b(?:cap|src|guidance|action):[A-Za-z0-9_.:-]+')
for family,source in [('java-node','tasks/095/evidence/20261206-examples-01/cli-v3/inputs'),('go-rust','tasks/096/evidence/20261207-tls-01/cli-v2/inputs'),('python-dotnet','tasks/097/evidence/20261207-signatures-01/cli/inputs'),('openssl-ruby','tasks/098/evidence/20261207-openssl-01/cli/inputs')]:
 m.INPUT=R/source;assert m.INPUT.is_dir()
 old=m.drive(family+'-baseline100',m.OLD,R/'knowledge')
 for locale in ['en','ja']:
  dest=m.drive(family+'-'+locale,m.B,R/'knowledge',locale)
  assert m.stripped(m.LOAD(dest/'report.json'))==m.stripped(m.LOAD(old/'report.json'))
  assert m.sarif_stripped(m.LOAD(dest/'report.sarif'))==m.sarif_stripped(m.LOAD(old/'report.sarif'))
  for name in ['cbom.json','dependency-sbom.json']:assert m.LOAD(dest/name)==m.LOAD(old/name)
  assert m.native(m.LOAD(dest/'scan.inventory.v1.json'))==m.native(m.LOAD(old/'scan.inventory.v1.json'))
  payload=m.LOAD(dest/'report.json');metadata=[a['remediation'] for f in payload['findings'] for a in f.get('recommended_actions',[]) if 'remediation' in a]
  assert metadata,(family,locale)
  assert not pattern.search(json.dumps(metadata)),(family,locale)
  assert not pattern.search((dest/'scan.knowledge.v2.json').read_text()),(family,locale)
  rows.append(dict(family=family,locale=locale,metadataCount=len(metadata),input=source,receipt='cli-'+family+'-'+locale+'.json',checks='Exact legacy fields/SARIF title-message/CBOM/native equality; no internal IDs in new metadata or receipt. Source literals and user names are preserved.'))
 left=m.LOAD(m.E/'cli'/(family+'-en')/'report.json');right=m.LOAD(m.E/'cli'/(family+'-ja')/'report.json');left['generated_at']=None;right['generated_at']=None;assert left==right
 assert m.LOAD(m.E/'cli'/(family+'-en')/'report.sarif')==m.LOAD(m.E/'cli'/(family+'-ja')/'report.sarif')
 print('PASS earlier families',family,flush=True)
m.save('earlier-family-cli-public6.json',dict(status='PASS',source=m.evidence_identity.source_identity(R),binarySha256=m.SHA(m.B),cases=rows))
