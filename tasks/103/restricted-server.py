#!/usr/bin/env python3
"""Run-owned report-only CSP/no-script controls and a loopback cross-origin trap."""
import base64,hashlib,json,threading
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit
ROOT=Path(__file__).resolve().parents[2]/'target/verification/remediation-x6oq1643/reports'
CONTENT={f'/{lang}/{name}':(ROOT/lang/name).read_bytes() for lang in ('en','ja') for name in ('report.html','report.rules.html')}
CSP="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; font-src data:; connect-src 'none'; base-uri 'none'; frame-src 'none'; object-src 'none'"
PNG=base64.b64decode('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=')
class Trap(BaseHTTPRequestHandler):
 def do_GET(self):
  print(json.dumps(dict(event='trap-request',path=self.path,ua=self.headers.get('User-Agent'))),flush=True)
  self.send_response(200);self.send_header('Content-Type','image/png');self.send_header('Content-Length',str(len(PNG)));self.end_headers();self.wfile.write(PNG)
 def log_message(self,*args):pass
class Report(BaseHTTPRequestHandler):
 def do_GET(self):
  path=urlsplit(self.path).path
  prefix='/nojs' if path.startswith('/nojs/') else '/restricted' if path.startswith('/restricted/') else '/positive' if path.startswith('/positive/') else None
  if prefix is None or path[len(prefix):] not in CONTENT:self.send_error(404);return
  original=CONTENT[path[len(prefix):]]
  data=original
  policy=CSP
  if prefix in ('/restricted','/positive') and path.endswith('report.html'):
   data=data.replace(b'</body>',b'<img alt="Cross-origin restriction control" src="http://127.0.0.1:62218/trap.png"></body>')
  if prefix=='/positive':policy=CSP.replace('img-src data:', 'img-src data: http://127.0.0.1:62218')
  if prefix=='/nojs':policy=CSP.replace("script-src 'unsafe-inline'","script-src 'none'")
  self.send_response(200);self.send_header('Content-Type','text/html; charset=utf-8');self.send_header('Content-Length',str(len(data)));self.send_header('Content-Security-Policy',policy);self.send_header('Cache-Control','no-store');self.end_headers();self.wfile.write(data)
  print(json.dumps(dict(event='report',path=path,ua=self.headers.get('User-Agent'),original_sha256=hashlib.sha256(original).hexdigest(),served_sha256=hashlib.sha256(data).hexdigest(),csp=policy)),flush=True)
 def log_message(self,*args):pass
trap=ThreadingHTTPServer(('127.0.0.1',62218),Trap)
threading.Thread(target=trap.serve_forever,daemon=True).start()
server=ThreadingHTTPServer(('127.0.0.1',62217),Report)
print('Owned CSP/no-script controls ready on 62217; trap62218',flush=True)
try:server.serve_forever()
finally:server.server_close();trap.shutdown();trap.server_close()
