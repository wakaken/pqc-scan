"""Task102 report-only loopback surface; no KB, source tree or directory listing."""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import hashlib, json, mimetypes
R=Path(__file__).resolve().parents[2]
E=R/'tasks/102/evidence/20261208-integrated-01'
ROOTS={
    'normal-en':E/'safety-final/safety-reports/en',
    'normal-ja':E/'safety-final/safety-reports/ja',
    'kb-en':E/'safety-kb-data/reports-en',
    'kb-ja':E/'safety-kb-data/reports-ja',
}
NAMES={'report.html','report.rules.html','report.md'}
class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        path=self.path.split('?',1)[0].split('/')
        if len(path)!=3 or path[1] not in ROOTS or path[2] not in NAMES:
            self.send_error(404);return
        p=ROOTS[path[1]]/path[2]
        if not p.is_file() or p.is_symlink():self.send_error(404);return
        body=p.read_bytes()
        print(json.dumps(dict(path=self.path, userAgent=self.headers.get('User-Agent'),
                              file=str(p.relative_to(R)), bytes=len(body),
                              sha256=hashlib.sha256(body).hexdigest())),flush=True)
        self.send_response(200)
        self.send_header('Content-Type',(mimetypes.guess_type(str(p))[0] or 'text/plain')+'; charset=utf-8')
        self.send_header('Content-Length',str(len(body)))
        self.send_header('Content-Security-Policy',"default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src 'self' data:; connect-src 'none'; base-uri 'none'; form-action 'none'")
        self.send_header('Cache-Control','no-store');self.end_headers();self.wfile.write(body)
    def log_message(self,format,*args): print(format%args,flush=True)
ThreadingHTTPServer(('127.0.0.1',62211),Handler).serve_forever()
