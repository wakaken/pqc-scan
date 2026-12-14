"""Production CLI against exact retained pre-remediation knowledge packages."""
from pathlib import Path
import importlib.util,re
R=Path(__file__).resolve().parents[2];spec=importlib.util.spec_from_file_location('m',R/'tasks/100/public-cli-check.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m);rows=[]
for name,kb in [('legacy-kb',R/'tasks/100/evidence/20261207-projection-01/legacy-kb'),('old-kb',R/'target/task098-final-final5/knowledge')]:
 assert kb.is_dir();out=m.drive(name,m.B,kb);old=m.drive(name+'-baseline100',m.OLD,kb)
 assert m.stripped(m.LOAD(out/'report.json'))==m.stripped(m.LOAD(old/'report.json'))
 assert m.sarif_stripped(m.LOAD(out/'report.sarif'))==m.sarif_stripped(m.LOAD(old/'report.sarif'))
 for f in m.LOAD(out/'report.json')['findings']:assert all('remediation' not in a for a in f.get('recommended_actions',[]))
 for f in ['cbom.json','dependency-sbom.json']:assert m.LOAD(out/f)==m.LOAD(old/f)
 assert m.native(m.LOAD(out/'scan.inventory.v1.json'))==m.native(m.LOAD(old/'scan.inventory.v1.json'))
 assert not re.search(r'(?i)task\d{3}|tasks/\d{3}/|\b(?:cap|src|guidance|action):[A-Za-z0-9_.:-]+',(out/'scan.knowledge.v2.json').read_text())
 rows.append(dict(case=name,kbManifestSha256=m.SHA(kb/'manifest.json'),checks='Old KB accepted; optional middleware metadata omitted; original canonical fields/message/CBOM/native preserved; public provenance hides private KB identifiers.'))
m.save('old-kb-compatibility-public6.json',dict(status='PASS',source=m.evidence_identity.source_identity(R),cases=rows));print('PASS production with old KB and pre-remediation legacy KB')
