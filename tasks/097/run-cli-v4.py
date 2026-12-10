"""Freeze one built CLI and drive fixed current/old-KB/old-engine checks."""
from pathlib import Path
import hashlib,json,shutil,subprocess,sys
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/097/evidence/20261207-signatures-01'
sys.path.insert(0,str(ROOT/'scripts'));import evidence_identity
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
source=evidence_identity.source_identity(ROOT);build=json.loads((OUT/'all-build-v4.json').read_text());assert build['exit']==0 and build['sourceAfter']==source
binary=ROOT/'target/task095-clarity-builds/all/debug/pqc-scan';assert sha(binary)==build['binaryAfter']
dest=ROOT/'target/task097-binaries/final-all-v4';dest.parent.mkdir(exist_ok=True);assert not dest.exists();shutil.copy2(binary,dest);assert sha(dest)==sha(binary)
(OUT/'final-binary-v4.json').write_text(json.dumps({'source':source,'buildReceipt':'all-build-v4.json','buildReceiptSha256':sha(OUT/'all-build-v4.json'),'sourceBinary':str(binary),'retainedBinary':str(dest),'sha256':sha(dest),'configuration':'workspace --all-features, locked/offline, debug0/incremental0, Rust1.93.1'},indent=2)+'\n')
for kind in ['current','old-kb','assert']:
 r=subprocess.run(['python3','tasks/097/cli-check-v4.py',kind],cwd=ROOT);assert r.returncode==0
old=ROOT/'target/task096-binaries/final-all';bh=sha(old);argv=[str(old),'kb','validate',str(ROOT/'knowledge'),'--publishable'];r=subprocess.run(argv,capture_output=True,text=True,timeout=90)
(OUT/'old-engine-new-kb-v4.json').write_text(json.dumps({'command':argv,'exit':r.returncode,'stdout':r.stdout,'stderr':r.stderr,'binaryBefore':bh,'binaryAfter':sha(old),'kbManifestSha256':sha(ROOT/'knowledge/manifest.json'),'passed':r.returncode!=0 and 'knowledge_unsupported_capability' in r.stderr},indent=2)+'\n')
assert r.returncode!=0 and 'knowledge_unsupported_capability' in r.stderr and bh==sha(old)
print('Final CLI comparisons PASS')
