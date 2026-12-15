"""Final v3 bounded-guard checks, preserving prior full-suite evidence for review."""
from pathlib import Path
import subprocess,sys
ROOT=Path(__file__).resolve().parents[2]
TAG=sys.argv[2] if len(sys.argv)>2 else 'v4'
def run(name,config,*args):
 print('START',name,flush=True)
 r=subprocess.run(['python3','tasks/096/check.py','run',TAG,name+'-'+TAG,config,*args],cwd=ROOT).returncode
 if r:raise SystemExit(r)
def main(config):
 extra=['--all-features'] if config=='all' else []
 tests=['tls_remediation','occurrence_context','migration_policy','selective_source_privacy','reference_go_rustls','ast_occurrences','knowledge','recommendation056']
 targets=[a for t in tests for a in ['--test',t]]
 run(config+'-affected-compile',config,'cargo','test','--workspace',*extra,*targets,'--no-run','--locked')
 run(config+'-affected',config,'cargo','test','--workspace',*extra,*targets,'--locked')
 run(config+'-remediation',config,'cargo','test','-p','pqc_scan_cli',*extra,'--test','knowledge_data_updates','remediation','--locked')
 run(config+'-clippy',config,'cargo','clippy','--workspace','--all-targets',*extra,'--locked','--','-D','warnings')
 run(config+'-build',config,'cargo','build','--workspace',*extra,'--locked')
 if config=='default':run('fmt',config,'cargo','fmt','--all','--check')
if __name__=='__main__':main(sys.argv[1])
