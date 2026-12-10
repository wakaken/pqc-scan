from pathlib import Path
from http.server import SimpleHTTPRequestHandler,ThreadingHTTPServer
import functools,json,os
OUT=Path(__file__).resolve().parent/'evidence/20261206-examples-01'
ROOT=OUT/'cli-v3/reports'
class Handler(SimpleHTTPRequestHandler):
 def end_headers(self):
  self.send_header('Content-Security-Policy',"default-src 'none'; style-src 'self' 'unsafe-inline'; script-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'none'; font-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'")
  super().end_headers()
server=ThreadingHTTPServer(('127.0.0.1',0),functools.partial(Handler,directory=str(ROOT)))
(OUT/'server-v3.json').write_text(json.dumps({'pid':os.getpid(),'port':server.server_port,'root':str(ROOT),'url':f'http://127.0.0.1:{server.server_port}/en/report.html','scope':'Only canonical generated reports; CSP blocks external resources/connections; no OS network disconnect.'},indent=2)+'\n')
print(f'http://127.0.0.1:{server.server_port}/en/report.html',flush=True)
server.serve_forever()
