"""Preserve the rejected source/binary losslessly before removing redundant raw copies."""
from pathlib import Path
import gzip,hashlib,json,tarfile,shutil,subprocess
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/098/evidence/20261207-openssl-01'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
cap=json.loads((OUT/'capture-final3.json').read_text());directory=Path(cap['destination']);assert directory==ROOT/'target/task098-final-final3' and not directory.is_symlink()
active=subprocess.check_output(['ps','-ax','-o','command='],text=True);assert not any(str(directory) in line for line in active.splitlines())
paths=[p for p in directory.rglob('*') if p.is_file()];assert not any(p.is_symlink() for p in directory.rglob('*'))
original={str(p.relative_to(directory)):sha(p) for p in paths};assert all(original.get(p)==h for p,h in cap['bindings'].items())
archive=OUT/'superseded-source-final3.tar.gz';assert not archive.exists()
with tarfile.open(archive,'w:gz',compresslevel=6) as tar:
 for p in sorted(paths):tar.add(p,arcname=str(p.relative_to(directory)),recursive=False)
with tarfile.open(archive,'r:gz') as tar:retained={m.name:hashlib.sha256(tar.extractfile(m).read()).hexdigest() for m in tar.getmembers() if m.isfile()}
assert retained==original
binary=ROOT/'target/task098-binaries/final-default';assert binary.is_file() and not binary.is_symlink();bh=sha(binary)
assert json.loads((OUT/'final-default-binary.json').read_text())['sha256']==bh
compressed=OUT/'superseded-default-final3.gz';assert not compressed.exists()
with binary.open('rb') as f,gzip.open(compressed,'wb',compresslevel=6) as g:shutil.copyfileobj(f,g)
with gzip.open(compressed,'rb') as g:assert hashlib.file_digest(g,'sha256').hexdigest()==bh
receipt=dict(status='PASS',source=dict(originalDirectory=str(directory),capture='capture-final3.json',archive=archive.name,sha256=sha(archive),fileCount=len(original),allBytesVerified=True),binary=dict(originalPath=str(binary),originalSha256=bh,archive=compressed.name,sha256=sha(compressed),allBytesVerified=True),cleanup='Only these superseded098 raw copies removed after owned child processes exited and every byte was verified in lossless archives. All other tasks, histories and caches untouched.')
with (OUT/'superseded-final3-archives.json').open('x') as f:json.dump(receipt,f,indent=2);f.write('\n')
shutil.rmtree(directory);binary.unlink()
print('Verified source and binary lossless archives; retired098 redundant raw copies')
