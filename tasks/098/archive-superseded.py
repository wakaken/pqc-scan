"""Losslessly retain new run-owned superseded snapshots, then retire raw copies."""
from pathlib import Path
import hashlib,json,tarfile,shutil,subprocess
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/098/evidence/20261207-openssl-01'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
rows=[]
for tag in ['final','final2']:
 capture=json.loads((OUT/f'capture-{tag}.json').read_text());directory=Path(capture['destination']);assert directory==ROOT/f'target/task098-final-{tag}' and directory.is_dir() and not directory.is_symlink()
 # The superseded batch children have exited; no active command uses this source.
 active=subprocess.check_output(['ps','-ax','-o','command='],text=True)
 assert not any(str(directory) in line for line in active.splitlines())
 paths=[p for p in directory.rglob('*') if p.is_file()];assert not any(p.is_symlink() for p in directory.rglob('*'))
 original={str(p.relative_to(directory)):sha(p) for p in paths}
 assert all(original.get(p)==h for p,h in capture['bindings'].items())
 archive=OUT/f'superseded-source-{tag}.tar.gz';assert not archive.exists()
 with tarfile.open(archive,'w:gz',compresslevel=6) as tar:
  for p in sorted(paths):tar.add(p,arcname=str(p.relative_to(directory)),recursive=False)
 with tarfile.open(archive,'r:gz') as tar:
  retained={m.name:hashlib.sha256(tar.extractfile(m).read()).hexdigest() for m in tar.getmembers() if m.isfile()}
 assert retained==original
 rows.append(dict(originalDirectory=str(directory),capture=f'capture-{tag}.json',archive=archive.name,sha256=sha(archive),files=len(original),allBytesVerified=True,logicalBytesBefore=sum(p.stat().st_size for p in paths),archiveBytes=archive.stat().st_size,cleanup='Only this new run-owned redundant raw snapshot removed after processes exited and every archived byte was verified. Earlier task histories/caches untouched.'))
 shutil.rmtree(directory)
with (OUT/'superseded-source-archives.json').open('x') as f:json.dump(rows,f,indent=2);f.write('\n')
print('Archived and verified',len(rows),'new run-owned superseded snapshots')
