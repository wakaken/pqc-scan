"""Final data acceptance through source-identical, already validated feature binaries."""
from pathlib import Path
import json,hashlib,subprocess,sys
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/095/evidence/20261206-examples-01';RUN=OUT/'feature-cli-v3-r2';RUN.mkdir(exist_ok=False)
sys.path.insert(0,str(ROOT/'scripts'));import evidence_identity
source=evidence_identity.source_identity(ROOT);cap=json.loads((OUT/'capture-v3.json').read_text());assert evidence_identity.same_source(source,cap['source'])
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest();commands=[]
reference=json.loads((OUT/'cli-v3/reports/en/report.json').read_text());reference.pop('generated_at',None)
for config in ['all','tls','ssh','kex','combined']:
 receipt=OUT/(f'v2-{config}-build.json' if config=='all' else f'v2-{config}-remediation.json');prior=json.loads(receipt.read_text());binary=ROOT/'target/task092-features'/config/'debug/pqc-scan';bh=sha(binary);assert bh==prior['cliSha256'] and prior['exit']==0 and prior['contentUnchanged']
 for name,args in [('info',['kb','info','--kb-dir',ROOT/'knowledge']),('validate',['kb','validate',ROOT/'knowledge','--publishable']),('scan',['scan',OUT/'cli-v3/inputs','--kb-dir',ROOT/'knowledge','--rules-dir',ROOT/'rules','--format','json','--inventory-json','--repository-scope','task095/reference','--out-dir',RUN/config])]:
  assert sha(binary)==bh;argv=[str(binary),*map(str,args)];p=subprocess.run(argv,capture_output=True,timeout=120)
  prefix=config+'-'+name;(RUN/(prefix+'.stdout')).write_bytes(p.stdout);(RUN/(prefix+'.stderr')).write_bytes(p.stderr)
  row={'configuration':config,'command':argv,'exit':p.returncode,'binaryBefore':bh,'binaryAfter':sha(binary),'buildReceipt':receipt.name,'buildReceiptSha256':sha(receipt),'stdout':prefix+'.stdout','stderr':prefix+'.stderr'};commands.append(row)
  assert p.returncode==0 and row['binaryAfter']==bh,(config,name,p.stderr.decode())
  if name=='info':assert json.loads(p.stdout)['records']['verified']==3557
 report=json.loads((RUN/config/'report.json').read_text());report.pop('generated_at',None);assert report==reference,config
assert evidence_identity.same_source(source,evidence_identity.source_identity(ROOT))
(OUT/'feature-cli-v3-r2.json').write_text(json.dumps({'source':source,'binarySource':'v2 Rust/Cargo/toolchain bytes are identical to final v3; each binary uses explicit final KB. Embedded v2 KB is not relabeled as v3.','finalKbManifestSha256':sha(ROOT/'knowledge/manifest.json'),'commands':commands,'assertions':{'fiveFeatureConfigurations':True,'allFinalDataPublishable':True,'sixRecipesAndAllJsonFieldsEqualFreshDefault':True},'artifacts':{str(p.relative_to(OUT)):sha(p) for p in RUN.rglob('*') if p.is_file()}},indent=2)+'\n');print('PASS 15 commands across all/tls/ssh/kex/combined')
