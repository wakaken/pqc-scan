"""Serve only task097's canonical generated reports on loopback."""
from pathlib import Path
from http.server import ThreadingHTTPServer,SimpleHTTPRequestHandler
import json,os,sys,datetime
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/097/evidence/20261207-signatures-01';REPORTS=OUT/'cli-v4/reports'
assert REPORTS.is_dir() and not REPORTS.is_symlink()
class Handler(SimpleHTTPRequestHandler):
 def __init__(self,*a,**k):super().__init__(*a,directory=str(REPORTS),**k)
 def log_message(self,format,*args):
  if len(sys.argv)>2: return  # Delivery mode leaves frozen browser evidence immutable.
  with (OUT/'browser-http.log').open('a') as f:f.write(json.dumps(dict(at=datetime.datetime.now(datetime.timezone.utc).isoformat(),message=format%args,userAgent=self.headers.get('User-Agent')))+'\n')
server=ThreadingHTTPServer(('127.0.0.1',int(sys.argv[1])),Handler)
receipt=dict(pid=os.getpid(),address='127.0.0.1',port=server.server_port,directory=str(REPORTS),url=f'http://127.0.0.1:{server.server_port}/en/report.html',scope='Generated reports only; existing report servers and tabs remain untouched.')
with (OUT/('browser-server-v4'+('-'+sys.argv[2] if len(sys.argv)>2 else '')+'.json')).open('x') as f:json.dump(receipt,f,indent=2);f.write('\n')
print(json.dumps(receipt),flush=True)
server.serve_forever()
