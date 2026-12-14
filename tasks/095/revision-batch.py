"""Fixed final-source checks; each command retains its own source-bound receipt."""
from pathlib import Path
import subprocess, sys

ROOT = Path(__file__).resolve().parents[2]

def check(name, config, *argv, expected=0):
    print('START', name, flush=True)
    command = ['python3', 'tasks/095/revision-check.py', 'run', 'v2', name, config, *argv]
    code = subprocess.run(command, cwd=ROOT).returncode
    if code != expected:
        raise SystemExit(code or 125)

def default():
    check('final-fmt', 'default', 'cargo', 'fmt', '--all', '--check')
    check('final-default-clippy', 'original', 'cargo', 'clippy', '--workspace', '--all-targets', '--locked', '--', '-D', 'warnings')
    check('final-default-build-r2', 'original', 'cargo', 'build', '--workspace', '--locked')
    check('final-smoke', 'original', 'python3', '.agents/skills/verify-pqc-scan/scripts/verify.py', 'smoke')
    check('final-original-task-ids', 'original', 'cargo', 'test', '-p', 'pqc_scan_core', '--test', 'task_ids', '--locked', expected=101)

def all_features():
    check('final-all-workspace', 'all', 'cargo', 'test', '--workspace', '--all-features', '--locked')
    check('final-all-clippy', 'all', 'cargo', 'clippy', '--workspace', '--all-targets', '--all-features', '--locked', '--', '-D', 'warnings')
    check('final-all-build', 'all', 'cargo', 'build', '--workspace', '--all-features', '--locked')

def optional():
    for config, feature in [('tls', 'probe-tls'), ('ssh', 'probe-ssh'), ('kex', 'probe-ssh-kex'), ('combined', 'probe-tls,probe-ssh,probe-ssh-kex')]:
        check(f'final-{config}-startup', config, 'cargo', 'test', '-p', 'pqc_scan_cli', '--features', feature, '--test', 'probe_commands', '--test', 'knowledge', '--test', 'ast_occurrences', '--locked')
        check(f'final-{config}-remediation', config, 'cargo', 'test', '-p', 'pqc_scan_cli', '--features', feature, '--test', 'knowledge_data_updates', 'remediation', '--locked')

if __name__ == '__main__':
    {'default': default, 'all': all_features, 'optional': optional}[sys.argv[1]]()
