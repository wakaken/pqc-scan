"""Preserve rejected098 source/binary/drafts losslessly, retire only raw duplicates."""
from pathlib import Path
import gzip,hashlib,json,tarfile,shutil,subprocess
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/098/evidence/20261207-openssl-01';sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
active=subprocess.check_output(['ps','-ax','-o','command='],text=True);entries=[]
for tag in ['final4','final4all']:
 cap=json.loads((OUT/f'capture-{tag}.json').read_text());directory=Path(cap['destination']);assert directory==ROOT/f'target/task098-final-{tag}' and not directory.is_symlink()
 assert not any(str(directory) in line for line in active.splitlines())
 paths=[p for p in directory.rglob('*') if p.is_file()];assert not any(p.is_symlink() for p in directory.rglob('*'))
 original={str(p.relative_to(directory)):sha(p) for p in paths};assert all(original.get(p)==h for p,h in cap['bindings'].items())
 archive=OUT/f'superseded-source-{tag}.tar.gz';assert not archive.exists()
 with tarfile.open(archive,'w:gz',compresslevel=6) as tar:
  for p in sorted(paths):tar.add(p,arcname=str(p.relative_to(directory)),recursive=False)
 with tarfile.open(archive,'r:gz') as tar:retained={m.name:hashlib.sha256(tar.extractfile(m).read()).hexdigest() for m in tar.getmembers() if m.isfile()}
 assert retained==original
 entries.append(dict(originalDirectory=str(directory),capture=f'capture-{tag}.json',archive=archive.name,sha256=sha(archive),fileCount=len(original),allBytesVerified=True));shutil.rmtree(directory)
binary=ROOT/'target/task098-binaries/final-default';assert binary.is_file() and not binary.is_symlink();bh=sha(binary);assert json.loads((OUT/'final-default-binary-final4.json').read_text())['sha256']==bh
compressed=OUT/'superseded-default-final4.gz';assert not compressed.exists()
with binary.open('rb') as f,gzip.open(compressed,'wb',compresslevel=6) as g:shutil.copyfileobj(f,g)
with gzip.open(compressed,'rb') as g:assert hashlib.file_digest(g,'sha256').hexdigest()==bh
entries.append(dict(originalPath=str(binary),originalSha256=bh,archive=compressed.name,sha256=sha(compressed),allBytesVerified=True));binary.unlink()
drafts=[OUT/f'knowledge-draft-v{i}' for i in range(1,5)];paths=[p for d in drafts for p in d.rglob('*') if p.is_file()];assert all(not p.is_symlink() for p in paths)
original={str(p.relative_to(OUT)):sha(p) for p in paths};archive=OUT/'superseded-knowledge-drafts-v1-v4.tar.gz';assert not archive.exists()
with tarfile.open(archive,'w:gz',compresslevel=6) as tar:
 for p in sorted(paths):tar.add(p,arcname=str(p.relative_to(OUT)),recursive=False)
with tarfile.open(archive,'r:gz') as tar:retained={m.name:hashlib.sha256(tar.extractfile(m).read()).hexdigest() for m in tar.getmembers() if m.isfile()}
assert retained==original
entries.append(dict(originalDirectories=[str(d) for d in drafts],archive=archive.name,sha256=sha(archive),fileCount=len(original),allBytesVerified=True))
for d in drafts:shutil.rmtree(d)
with (OUT/'superseded-candidate4-archives.json').open('x') as f:json.dump(dict(status='PASS',entries=entries,cleanup='Only new run-owned rejected-candidate raw copies removed after processes exited and every archived byte was verified; histories retained losslessly.'),f,indent=2);f.write('\n')
for name in ['reports','old-kb']:
 p=OUT/'cli'/name;assert p.is_dir();p.rename(OUT/'cli'/(name+'-final4'))
print('Rejected candidate source/binary/drafts preserved and verified')
