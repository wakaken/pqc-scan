import subprocess,sys
from pathlib import Path
root=Path(__file__).resolve().parent;config=sys.argv[1]
if config in ['default','all']:
 extra=['--all-features'] if config=='all' else []
 jobs=[(f'v2-{config}-affected-test',['cargo','test','-p','pqc_scan_knowledge','-p','pqc_scan_core','-p','pqc_scan_report',*extra,'--locked']),(f'v2-{config}-knowledge',['cargo','test','-p','pqc_scan_cli','--test','knowledge',*extra,'--locked']),(f'v2-{config}-remediation',['cargo','test','-p','pqc_scan_cli','--test','knowledge_data_updates','remediation',*extra,'--locked']),(f'v2-{config}-clippy',['cargo','clippy','--workspace','--all-targets',*extra,'--locked','--','-D','warnings']),(f'v2-{config}-build',['cargo','build','--workspace',*extra,'--locked'])]
 if config=='default':jobs.append(('v2-format',['cargo','fmt','--all','--','--check']))
else:
 f={'tls':'probe-tls','ssh':'probe-ssh','kex':'probe-ssh-kex','combined':'probe-tls,probe-ssh,probe-ssh-kex'}[config]
 jobs=[(f'v2-{config}-startup',['cargo','test','-p','pqc_scan_cli','--features',f,'--test','probe_commands','--test','knowledge','--test','ast_occurrences','--locked']),(f'v2-{config}-remediation',['cargo','test','-p','pqc_scan_cli','--features',f,'--test','knowledge_data_updates','remediation','--locked'])]
for name,args in jobs:
 code=subprocess.run([sys.executable,str(root/'check-v2.py'),'run',name,config,*args]).returncode
 if code:raise SystemExit(code)
