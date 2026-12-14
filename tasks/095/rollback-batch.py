from pathlib import Path
import subprocess, sys
ROOT=Path(__file__).resolve().parents[2]
def check(name,config,*args,expected=0):
    name += '-v2'
    print('START',name,flush=True)
    code=subprocess.run(['python3','tasks/095/rollback-check.py','run','v2',name,config,*args],cwd=ROOT).returncode
    if code!=expected:raise SystemExit(code or 125)
def default():
    check('default-workspace','default','cargo','test','--workspace','--locked')
    check('default-clippy','default','cargo','clippy','--workspace','--all-targets','--locked','--','-D','warnings')
    check('default-build','default','cargo','build','--workspace','--locked')
    check('fmt','default','cargo','fmt','--all','--check')
def all_features():
    check('all-workspace','all','cargo','test','--workspace','--all-features','--locked')
    check('all-clippy','all','cargo','clippy','--workspace','--all-targets','--all-features','--locked','--','-D','warnings')
    check('all-build','all','cargo','build','--workspace','--all-features','--locked')
def optional():
    for config,feature in [('tls','probe-tls'),('ssh','probe-ssh'),('kex','probe-ssh-kex'),('combined','probe-tls,probe-ssh,probe-ssh-kex')]:
        check(config+'-startup',config,'cargo','test','-p','pqc_scan_cli','--features',feature,'--test','probe_commands','--test','knowledge','--test','ast_occurrences','--locked')
        check(config+'-remediation',config,'cargo','test','-p','pqc_scan_cli','--features',feature,'--test','knowledge_data_updates','remediation','--locked')
def smoke():
    check('smoke','original','python3','.agents/skills/verify-pqc-scan/scripts/verify.py','smoke')
    check('original-task-ids','original','cargo','test','-p','pqc_scan_core','--test','task_ids','--locked',expected=101)
def affected_default():
    check('default-clippy','default','cargo','clippy','--workspace','--all-targets','--locked','--','-D','warnings')
    check('default-build','default','cargo','build','--workspace','--locked')
    check('fmt','default','cargo','fmt','--all','--check')

if __name__=='__main__':{'default':default,'all':all_features,'optional':optional,'smoke':smoke,'affected-default':affected_default}[sys.argv[1]]()
