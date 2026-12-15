#!/usr/bin/env python3
"""Small actual CLI source/canary report; never executes source or resolves packages."""
import hashlib,json,shutil,subprocess,os
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/103/evidence/selective-private-01';OUT.mkdir(exist_ok=True)
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
expected=json.loads((ROOT/'tasks/103/evidence/selective-compat-01/raw-comparison.json').read_text())['binary_sha256']
producer=ROOT/'target/task095-clarity-builds/default/debug/deps/pqc_scan-a5b46806ec2ff1ee';assert sha(producer)==expected
assert shutil.disk_usage(ROOT).free-80*1024**2>5*1024**3
copy=OUT/'temporary-normal-cli';assert not copy.exists();shutil.copy2(producer,copy);assert sha(copy)==expected
inputs=OUT/'inputs';inputs.mkdir(exist_ok=True)
files={
 'pom.xml':'<project><password>XML_SELECTIVE_AUTH_CANARY</password><dependencies><dependency><groupId>org.bouncycastle</groupId><artifactId>bcprov-jdk18on</artifactId><version>1.78.1</version></dependency></dependencies></project>',
 'Gemfile':"source 'https://user:RUBY_SELECTIVE_AUTH_CANARY@gems.example.invalid'\ngem 'openssl', '=4.0.0'\n",
 'requirements.txt':'--index-url https://user:PY_SELECTIVE_AUTH_CANARY@packages.example.invalid/simple\ncryptography==48.0.0\n',
}
for name,text in files.items():p=inputs/name;assert not p.exists();p.write_text(text)
commands=[]
for lang in ('en','ja'):
 argv=[str(copy),'scan',str(inputs),'--rules-dir',str(ROOT/'rules'),'--kb-dir',str(ROOT/'knowledge'),'--format','html','--lang',lang,'--out-dir',str(OUT/'reports'/lang)]
 assert sha(copy)==expected
 with (OUT/(lang+'.log')).open('xb') as log:child=subprocess.run(argv,cwd=ROOT,stdout=log,stderr=subprocess.STDOUT)
 commands.append(dict(argv=argv,exit_code=child.returncode,binary_sha256=sha(copy)));assert child.returncode==0 and sha(copy)==expected
 for p in (OUT/'reports'/lang).iterdir():
  data=p.read_text();assert 'SELECTIVE_AUTH' not in data and '_CANARY' not in data
 report=(OUT/'reports'/lang/'report.html').read_text();assert all(s in report for s in ('org.bouncycastle','1.78.1','cryptography','48.0.0','4.0.0','masked-sensitive-value'))
copy.unlink()
(OUT/'manifest.json').write_text(json.dumps(dict(source_receipt='../selective-01/build-final-03.json',canonical_producer=expected,producer_path=str(producer),commands=commands,inputs={n:sha(inputs/n) for n in files},artifacts={str(p.relative_to(OUT)):sha(p) for p in (OUT/'reports').rglob('*') if p.is_file()},canaries_absent=True,public_names_versions_present=True,transient_copy_disposition='Only positively new temporary-normal-cli copy removed after both processes exited, hashes/public+canary assertions secured; original normal/deps caches untouched.'),indent=2)+'\n')
print('Actual final normal CLI private-source/public-neighbor report verified; temporary copy retired.')
