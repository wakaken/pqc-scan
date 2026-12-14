"""Sequential final checks; each command has its own source-bound receipt."""
from pathlib import Path
import subprocess,sys
R=Path(__file__).resolve().parents[2];TAG='final5'
def run(name,config,args):
 code=subprocess.run(['python3','tasks/101/check.py','run',TAG,name+'-'+TAG,config,*args],cwd=R).returncode
 if code:raise SystemExit(code)
def suite(config,features):
 for name,args in [
  ('workspace',['cargo','test','--workspace',*features,'--locked']),
  ('build',['cargo','build','--workspace',*features,'--locked']),
 ]:run(config+'-'+name,config,args)
 if config=='default':run('fmt','default',['cargo','fmt','--all','--check'])
 else:run('all-clippy','all',['cargo','clippy','--workspace','--all-targets','--all-features','--locked','--','-D','warnings'])
def optional():
 for config,features in [('tls','probe-tls'),('ssh','probe-ssh'),('kex','probe-ssh-kex'),('combined','probe-tls,probe-ssh,probe-ssh-kex')]:
  run(config+'-tests',config,['cargo','test','-p','pqc_scan_cli','--features',features,'--test','probe_commands','--test','knowledge','--test','ast_occurrences','--locked'])
  run(config+'-build',config,['cargo','build','-p','pqc_scan_cli','--features',features,'--locked'])
  run(config+'-clippy',config,['cargo','clippy','-p','pqc_scan_cli','--all-targets','--features',features,'--locked','--','-D','warnings'])
if __name__=='__main__':{'default':lambda:suite('default',[]),'all':lambda:suite('all',['--all-features']),'optional':optional}[sys.argv[1]]()
