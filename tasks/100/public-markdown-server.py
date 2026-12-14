"""Test-only dedicated loopback report server; external subresources/connections denied."""
from http.server import ThreadingHTTPServer, SimpleHTTPRequestHandler
from pathlib import Path
import json
R=Path(__file__).resolve().parents[2]
FOLDER=R/'tasks/100/evidence/20261208-public-guidance-01/final-build/browser/markdown'
POLICY="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; font-src data:; connect-src 'none'; base-uri 'none'; frame-src 'none'; object-src 'none'"
class Handler(SimpleHTTPRequestHandler):
 def __init__(self,*args,**kwargs):super().__init__(*args,directory=str(FOLDER),**kwargs)
 def do_GET(self):
  print(json.dumps({"path":self.path,"userAgent":self.headers.get("User-Agent")}),flush=True)
  return super().do_GET()
 def end_headers(self):
  self.send_header('Content-Security-Policy',POLICY);super().end_headers()
 def guess_type(self,path):return 'text/plain; charset=utf-8'
ThreadingHTTPServer(('127.0.0.1',62204),Handler).serve_forever()
