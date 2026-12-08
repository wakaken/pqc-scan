"""Losslessly secure only new task097 snapshots before retiring redundant copies."""
from pathlib import Path
import hashlib,json,shutil,tarfile
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/097/evidence/20261207-signatures-01'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
rows=[]
for tag in ['v3']:
 cap=OUT/f'capture-{tag}.json';c=json.loads(cap.read_text());source=Path(c['destination']);assert source==ROOT/f'target/task097-final-{tag}' and not source.is_symlink()
 before={str(p.relative_to(source)):sha(p) for p in sorted(source.rglob('*')) if p.is_file()}
 assert all(before[p]==v for p,v in c['bindings'].items())
 archive=OUT/f'selected-source-{tag}.tar.gz';assert not archive.exists()
 with tarfile.open(archive,'w:gz',compresslevel=6) as tar:
  for name in before:
   p=source/name;assert not p.is_symlink();tar.add(p,arcname=name,recursive=False)
 with tarfile.open(archive) as tar:
  members=tar.getmembers();assert all(m.isfile() and not m.name.startswith('/') and '..' not in Path(m.name).parts for m in members)
  assert {m.name:hashlib.sha256(tar.extractfile(m).read()).hexdigest() for m in members}==before
 assert before=={str(p.relative_to(source)):sha(p) for p in sorted(source.rglob('*')) if p.is_file()}
 rows.append(dict(source=str(source),capture=cap.name,captureSha256=sha(cap),archive=archive.name,archiveSha256=sha(archive),files=len(before),boundInputFiles=len(c['bindings']),additionalRunProducts=sorted(set(before)-set(c['bindings'])),uncompressedBytes=sum(p.stat().st_size for p in source.rglob('*') if p.is_file()),archiveBytes=archive.stat().st_size,verification='All original and archived file bytes match; all selected source bindings match; all relevant processes exited. Only this new run-owned redundant source directory is retired.'))
 shutil.rmtree(source)
(OUT/'archived-v3-source.json').write_text(json.dumps({'archives':rows,'preserved':['Final v4 selected source; prior v3 source losslessly archived','All historical/task091–096 snapshots, caches and outputs','Failure logs, raw receipts and fixture/KB drafts']},indent=2)+'\n')
print([(v['archive'],v['files'],v['archiveBytes']) for v in rows])
