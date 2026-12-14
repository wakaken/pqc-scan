#!/usr/bin/env python3
"""Build with compatible workspace feature graph, execute all report test artifacts."""
import hashlib,json,subprocess,sys
from pathlib import Path
argv=['cargo','test','--workspace','--locked','--no-run','--message-format=json-render-diagnostics']+sys.argv[1:]
print('build argv:',argv,flush=True)
child=subprocess.run(argv,stdout=subprocess.PIPE,text=True)
if child.returncode:raise SystemExit(child.returncode)
artifacts=[]
for line in child.stdout.splitlines():
 row=json.loads(line)
 if row.get('reason')=='compiler-artifact' and 'pqc_scan_report' in row['package_id'] and row['profile']['test'] and row.get('executable'):artifacts.append(row)
assert artifacts
for row in artifacts:
 path=Path(row['executable']);print('report test:',row['target']['name'],'sha256:',hashlib.sha256(path.read_bytes()).hexdigest(),flush=True)
 code=subprocess.run([str(path),'--test-threads=2']).returncode
 if code:raise SystemExit(code)
print('All report test executables passed:',len(artifacts))
