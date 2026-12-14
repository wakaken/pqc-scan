"""Fixed, offline task095 runner. No KB/scanned command or dependency inputs."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT=Path(__file__).resolve().parents[3]
FIX=Path(__file__).resolve().parent
OUT=ROOT/'tasks/095/evidence/20261206-examples-01'
JAVA='sha256:e8b5a3d3f6b6ec50695085851332e73bb7e9042c1e3418285bb0fefdf9ad7169'
NODE='sha256:234b2cd925508f5011545b63389bd4e2952b1ba4c5753bf4bda79650600f09c9'
JAR=Path('/tmp/pqc-task091-f6bk_hr3/bcprov-jdk18on-1.85.jar')
JAR_HASH='20af26bf6060bb8005cc2389916812c1e0e998dc48d2ced7131b89461b54cff7'
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()

def commands():
    base=['docker','run','--rm','-i','--network','none','--read-only','--cap-drop=ALL','--security-opt=no-new-privileges','--pids-limit=64','--memory=512m','--cpus=2','--tmpfs','/work:rw,exec,size=32m','--label','pqc.task=095','--mount',f'type=bind,src={FIX},dst=/inputs,readonly']
    rows=[]
    for case in ['jca','bc']:
        flavor='Jca' if case=='jca' else 'Bc'
        cp='/work:/bcprov.jar' if case=='bc' else '/work'
        args=base[:]
        if case=='bc': args+=['--mount',f'type=bind,src={JAR},dst=/bcprov.jar,readonly']
        script=f'''set -eu
java -version
sha256sum /opt/java/openjdk/bin/java /opt/java/openjdk/bin/javac
cd /work
javac -cp {cp} -d /work /inputs/Before{flavor}.java /inputs/After{flavor}.java /inputs/Test{flavor}.java
java -cp {cp} Test{flavor}
'''
        if case=='bc':
            script+='''sha256sum /bcprov.jar
set +e
java -cp /work AfterBc > /work/absent.log 2>&1
code=$?
set -e
test "$code" -ne 0
grep 'NoClassDefFoundError: org/bouncycastle' /work/absent.log
printf 'PASS absent BC jar rejected exit=%s\\n' "$code"
'''
        rows.append(dict(fixture_id='java-'+case,command=args+[JAVA,'sh','-s'],stdin=script,timeout=90,expected_exit=0,expected=['public-only verifier','PASS message tamper','PASS signature tamper','PASS wrong public key','PASS missing provider rejected','PASS wrong provider rejected','PASS RSA private key reuse rejected']+(['PASS absent BC jar rejected'] if case=='bc' else [])))
    for kind in ['crypto','webcrypto']:
        for lang in ['js','ts']:
            script='''set -eu
cd /work
node -p 'JSON.stringify({node:process.versions.node,openssl:process.versions.openssl})'
sha256sum /usr/local/bin/node /probe/package-lock.json
node -e "if(process.versions.node!=='25.9.0'||process.versions.openssl!=='3.5.5')process.exit(1)"
cp /inputs/test-node.cjs .
'''
            if lang=='ts':
                script+=f'''ln -s /probe/node_modules node_modules
node -p "require('/probe/node_modules/typescript/package.json').version + ' / ' + require('/probe/node_modules/@types/node/package.json').version"
cp /inputs/{kind}-before.ts /inputs/{kind}-after.ts .
/probe/node_modules/.bin/tsc --strict --target es2022 --module node16 --moduleResolution node16 --types node --outDir dist {kind}-before.ts {kind}-after.ts
cp test-node.cjs dist/
node dist/test-node.cjs {kind} js
'''
                if kind=='webcrypto':
                    script+='''cp /inputs/typing-negative.ts .
set +e
/probe/node_modules/.bin/tsc --strict --noEmit --target es2022 --module node16 --moduleResolution node16 --types node typing-negative.ts > typing.log 2>&1
code=$?
set -e
test "$code" -ne 0
grep "Property 'privateKey' does not exist" typing.log
printf 'PASS unchecked pair compile rejected exit=%s\\n' "$code"
'''
            else:
                script+=f'cp /inputs/{kind}-before.cjs /inputs/{kind}-after.cjs .\nnode test-node.cjs {kind} cjs\n'
            rows.append(dict(fixture_id='node-'+kind+'-'+lang,command=base+[NODE,'sh','-s'],stdin=script,timeout=90,expected_exit=0,expected=['public-only verifier','PASS public transfer / original / message tamper / signature tamper / wrong key','PASS wrong digest rejected' if kind=='crypto' else 'PASS checked key-pair guard rejects invalid shape']+(['PASS unchecked pair compile rejected'] if kind=='webcrypto' and lang=='ts' else [])))
    return rows

def freeze():
    rows=commands()
    contract={'fixtures':rows,'files':{p.name:sha(p) for p in sorted(FIX.iterdir()) if p.is_file()},'bc_jar':{'path':str(JAR),'sha256':JAR_HASH},'source_environments':'tasks/091/evidence/20261206-api-freeze-01/fixture-contracts.json','display':'Entire Before/After .java and before/after .cjs/.ts files, byte for byte; test harness separate. Keys/signatures only ephemeral memory, never logged.','negative_outcomes':'Tamper/wrong key false; JCA provider/API/RSA key exceptions explicitly caught; wrong Node digest ERR_OSSL_INVALID_DIGEST; missing jar nonzero+NoClassDefFoundError; unchecked TS key-pair access diagnostic+nonzero.'}
    target=OUT/'fixture-contract-v6.json'
    target.write_text(json.dumps(contract,indent=2)+'\n')

def run():
    contract=json.loads((OUT/'fixture-contract-v6.json').read_text())
    assert contract['files']=={p.name:sha(p) for p in sorted(FIX.iterdir()) if p.is_file()}, 'fixture changed after freeze'
    assert sha(JAR)==JAR_HASH
    for row in contract['fixtures']:
        receipt=OUT/(row['fixture_id']+'-v6.json')
        assert not receipt.exists(), 'preserve historical run'
        proc=subprocess.run(row['command'],input=row['stdin'],text=True,capture_output=True,timeout=row['timeout'])
        result=dict(row,exit_code=proc.returncode,stdout=proc.stdout,stderr=proc.stderr)
        result['assertions']={s:s in proc.stdout for s in row['expected']}
        result['passed']=proc.returncode==row['expected_exit'] and all(result['assertions'].values())
        receipt.write_text(json.dumps(result,indent=2)+'\n')
        print(row['fixture_id'],result['passed'],flush=True)
        if not result['passed']: print(proc.stdout,proc.stderr); sys.exit(1)
if __name__=='__main__':
    if sys.argv[1:]==['freeze']: freeze()
    elif sys.argv[1:]==['run']: run()
    else: raise SystemExit('freeze or run')
