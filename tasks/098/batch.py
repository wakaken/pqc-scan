"""Final selected-source checks with compatible sequential feature caches."""
from pathlib import Path
import subprocess,sys,json,hashlib
ROOT=Path(__file__).resolve().parents[2]
TAG=sys.argv[2] if len(sys.argv)>2 else 'final2'
def check(name,config,*args):
 receipt=ROOT/'tasks/098/evidence/20261207-openssl-01'/f'{name}-{TAG}.json'
 if receipt.exists():
  r=json.loads(receipt.read_text());cap=json.loads((receipt.parent/f'capture-{TAG}.json').read_text())
  assert r['exit']==0 and r['contentUnchanged'] and r['sourceAfter']==cap['source'] and r['command']==list(args)
  log=receipt.with_suffix('.log');assert hashlib.sha256(log.read_bytes()).hexdigest()==r['logSha256']
  print('REUSE applicable',name,flush=True);return
 print('START',name,flush=True)
 result=subprocess.run(['python3','tasks/098/check.py','run',TAG,name+'-'+TAG,config,*args],cwd=ROOT).returncode
 if result:raise SystemExit(result)
def suite(config,extra):
 check(config+'-compile-tests',config,'cargo','test','--workspace',*extra,'--no-run','--locked')
 check(config+'-workspace',config,'cargo','test','--workspace',*extra,'--locked')
 check(config+'-clippy',config,'cargo','clippy','--workspace','--all-targets',*extra,'--locked','--','-D','warnings')
 check(config+'-build',config,'cargo','build','--workspace',*extra,'--locked')
 if config=='default':check('fmt',config,'cargo','fmt','--all','--check')
def optional():
 for config,feature in [('tls','probe-tls'),('ssh','probe-ssh'),('kex','probe-ssh-kex'),('combined','probe-tls,probe-ssh,probe-ssh-kex')]:
  check(config+'-compile-tests',config,'cargo','test','-p','pqc_scan_cli','--features',feature,'--test','probe_commands','--test','knowledge','--test','ast_occurrences','--test','knowledge_data_updates','--no-run','--locked')
  check(config+'-startup',config,'cargo','test','-p','pqc_scan_cli','--features',feature,'--test','probe_commands','--test','knowledge','--test','ast_occurrences','--locked')
  check(config+'-remediation',config,'cargo','test','-p','pqc_scan_cli','--features',feature,'--test','knowledge_data_updates','remediation','--locked')
if __name__=='__main__':{'default':lambda:suite('default',[]),'all':lambda:suite('all',['--all-features']),'optional':optional}[sys.argv[1]]()
