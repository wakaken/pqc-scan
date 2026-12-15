"""Task-owned report-only loopback server, including explicit failure controls."""
from http.server import ThreadingHTTPServer,SimpleHTTPRequestHandler
from pathlib import Path
from urllib.parse import urlsplit
import json
R=Path(__file__).resolve().parents[2];D=R/'tasks/101/evidence/20261208-guidance-01/reports'
CSP="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; font-src data:; connect-src 'none'; base-uri 'none'; frame-src 'none'; object-src 'none'"
class Handler(SimpleHTTPRequestHandler):
 def __init__(self,*args,**kwargs):super().__init__(*args,directory=str(D),**kwargs)
 def do_GET(self):
  print(json.dumps({'path':self.path,'userAgent':self.headers.get('User-Agent')}),flush=True)
  self.case='normal'
  for case in ['denied','sandbox']:
   if urlsplit(self.path).path.startswith('/'+case+'/'):
    self.case=case;self.path=self.path[len(case)+1:];break
  super().do_GET()
 def end_headers(self):
  policy=CSP+("; sandbox allow-scripts" if self.case=='sandbox' else '')
  self.send_header('Content-Security-Policy',policy)
  if self.case=='denied':self.send_header('Permissions-Policy','clipboard-write=(), clipboard-read=()')
  super().end_headers()
ThreadingHTTPServer(('127.0.0.1',62210),Handler).serve_forever()
