"""Required final configurations; compatible Cargo caches are used sequentially."""
from pathlib import Path
import subprocess,sys,json,hashlib
ROOT=Path(__file__).resolve().parents[2]
TAG=sys.argv[2] if len(sys.argv)>2 else 'public1'
def run(name,config,args):
    out=ROOT/'tasks/100/evidence/20261208-public-guidance-01/final'
    prior=out/(config+'-clippy-preflight-'+TAG+'.json')
    if '-clippy-' in name and prior.exists():
        r=json.loads(prior.read_text());cap=json.loads((out/('capture-'+TAG+'.json')).read_text())
        assert r['exit']==0 and r['contentUnchanged'] and r['sourceAfter']==cap['source'] and r['command']==args and r['configuration']==config and r['cwd']==cap['destination']
        assert hashlib.sha256(prior.with_suffix('.log').read_bytes()).hexdigest()==r['logSha256']
        print('REUSE applicable',prior.name,flush=True);return
    result=subprocess.run(['python3','tasks/100/public-check.py','run',TAG,name,config,*args],cwd=ROOT).returncode
    if result:raise SystemExit(result)
def suite(config,features):
    for name,args in [
        ('clippy',['cargo','clippy','--workspace','--all-targets',*features,'--locked','--','-D','warnings']),
        ('compile-tests',['cargo','test','--workspace',*features,'--no-run','--locked']),
        ('workspace',['cargo','test','--workspace',*features,'--locked']),
        ('build',['cargo','build','--workspace',*features,'--locked']),
    ]:run(config+'-'+name+'-'+TAG,config,args)
    if config=='default':run('fmt-'+TAG,config,['cargo','fmt','--all','--check'])
def optional():
    for config,feature in [('tls','probe-tls'),('ssh','probe-ssh'),('kex','probe-ssh-kex'),('combined','probe-tls,probe-ssh,probe-ssh-kex')]:
        common=['cargo','test','-p','pqc_scan_cli','--features',feature]
        run(config+'-compile-tests-'+TAG,config,common+['--test','probe_commands','--test','knowledge','--test','ast_occurrences','--test','knowledge_data_updates','--no-run','--locked'])
        run(config+'-startup-'+TAG,config,common+['--test','probe_commands','--test','knowledge','--test','ast_occurrences','--locked'])
        run(config+'-remediation-'+TAG,config,common+['--test','knowledge_data_updates','remediation','--locked'])
        run(config+'-build-'+TAG,config,['cargo','build','-p','pqc_scan_cli','--bin','pqc-scan','--features',feature,'--locked'])
if __name__=='__main__':{'default':lambda:suite('default',[]),'all':lambda:suite('all',['--all-features']),'optional':optional}[sys.argv[1]]()
