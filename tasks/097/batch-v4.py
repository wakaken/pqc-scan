"""Final selected-source checks with compatible sequential feature caches."""
from pathlib import Path
import subprocess,sys
ROOT=Path(__file__).resolve().parents[2]
def check(name,config,*args):
 print('START',name,flush=True)
 result=subprocess.run(['python3','tasks/097/check.py','run','v4',name+'-v4',config,*args],cwd=ROOT).returncode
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
