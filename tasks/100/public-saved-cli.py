"""Final production-binary saved report labels and canonical compatibility."""
from pathlib import Path
import json,subprocess,hashlib,datetime,os,sys,importlib.util
R=Path(__file__).resolve().parents[2];spec=importlib.util.spec_from_file_location('m',R/'tasks/100/public-cli-check.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m);E=m.E;I=E/'cli/en/scan.inventory.v1.json';instant=(datetime.datetime.fromisoformat(m.LOAD(I)['run']['generated_at'])+datetime.timedelta(seconds=10)).replace(microsecond=0).isoformat();source=m.evidence_identity.source_identity(R);rows=[]
for locale in ['en','ja']:
 for name,binary in [('saved-final-'+locale,m.B),('saved-final-'+locale+'-baseline100',m.OLD)]:
  out=E/'cli'/name;args=[str(binary),'assess',str(I),'--input-format','inventory-v1','--as-of',instant,'--kb-dir',str(R/'knowledge'),'--lang',locale,'--out-dir',str(out)]
  before=m.SHA(binary)
  p=subprocess.run(args,env=dict(os.environ,XDG_CACHE_HOME=str(R/'target/task100-knowledge-cache-public6')),capture_output=True,text=True,timeout=180);log=E/(name+'-public6.log');log.write_text(p.stdout+'\nSTDERR:\n'+p.stderr);assert p.returncode==0,(name,p.stderr)
  assert m.SHA(binary)==before
  rows.append(dict(command=args,exit=p.returncode,inputSha256=m.SHA(I),binaryBefore=before,binaryAfter=m.SHA(binary),logSha256=m.SHA(log),files={f.name:m.SHA(f) for f in out.iterdir() if f.is_file()}))
 out=E/'cli'/('saved-final-'+locale);old=E/'cli'/('saved-final-'+locale+'-baseline100');assert m.LOAD(out/'migration.assessment.v2.json')==m.LOAD(old/'migration.assessment.v2.json')
 md=(out/'migration.assessment.md').read_text();assert 'src:' not in md and 'Reference IDs' not in md and '照合用ID' not in md;assert ('Source 1' if locale=='en' else '出典 1') in md
assert m.evidence_identity.same_source(source,m.evidence_identity.source_identity(R));m.save('saved-markdown-verified-public6.json',dict(status='PASS',source=source,cases=rows,checks='Readable source edition/number labels; no private source keys or raw target/decision label in Markdown. Canonical saved-assessment JSON exactly equals old100 with same input, KB and as-of.'))
print('PASS production saved evidence Markdown EN/JA and canonical assessment equality')
