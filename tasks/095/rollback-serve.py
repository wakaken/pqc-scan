from pathlib import Path
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from functools import partial
import json, os, sys
OUT=Path(__file__).resolve().parent/'evidence/20261207-display-rollback-05'
ROOT=OUT/'cli/reports-build'
class Handler(SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header('Content-Security-Policy',"default-src 'none'; style-src 'self' 'unsafe-inline'; script-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none'")
        super().end_headers()
port=int(sys.argv[1]) if len(sys.argv)>1 else 0
receipt=sys.argv[2] if len(sys.argv)>2 else 'browser-server-v1.json'
assert receipt in ['browser-server-v1.json','browser-server-resumed-v1.json','browser-server-final-v2.json']
server=ThreadingHTTPServer(('127.0.0.1',port),partial(Handler,directory=str(ROOT)))
with (OUT/receipt).open('x') as f:json.dump(dict(pid=os.getpid(),port=server.server_port,root=str(ROOT),url=f'http://127.0.0.1:{server.server_port}/ja/report.html'),f,indent=2)
print(f'http://127.0.0.1:{server.server_port}/ja/report.html',flush=True)
server.serve_forever()
