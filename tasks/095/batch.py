import subprocess,sys
from pathlib import Path
root=Path(__file__).resolve().parent
config=sys.argv[1]
jobs={
'default':[('final-default-test',['cargo','test','--workspace','--locked']),('final-default-clippy',['cargo','clippy','--workspace','--all-targets','--locked','--','-D','warnings']),('final-format',['cargo','fmt','--all','--','--check'])],
'all':[('final-all-test',['cargo','test','--workspace','--all-features','--locked']),('final-all-clippy',['cargo','clippy','--workspace','--all-targets','--all-features','--locked','--','-D','warnings']),('final-all-build',['cargo','build','--workspace','--all-features','--locked'])]}
if config not in jobs:
 feature={'tls':'probe-tls','ssh':'probe-ssh','kex':'probe-ssh-kex','combined':'probe-tls,probe-ssh,probe-ssh-kex'}[config]
 jobs[config]=[(f'final-{config}-startup',['cargo','test','-p','pqc_scan_cli','--features',feature,'--test','probe_commands','--test','knowledge','--test','ast_occurrences','--locked']),(f'final-{config}-remediation',['cargo','test','-p','pqc_scan_cli','--features',feature,'--test','knowledge_data_updates','remediation','--locked'])]
for name,args in jobs[config]:
 code=subprocess.run([sys.executable,str(root/'check.py'),'run',name,config,*args]).returncode
 if code:raise SystemExit(code)
