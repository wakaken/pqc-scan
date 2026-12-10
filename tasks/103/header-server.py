#!/usr/bin/env python3
"""Read-only loopback server: final report HTML/rule pages plus no-script route."""
import hashlib
import json
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[2] / 'tasks/103/evidence/header-01/reports'
CONTENT = {f'/{lang}/{name}': (ROOT / lang / name).read_bytes()
           for lang in ('en', 'ja') for name in ('report.html', 'report.rules.html')}
CSP = "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; font-src data:; connect-src 'none'; base-uri 'none'; frame-src 'none'; object-src 'none'"


class Report(BaseHTTPRequestHandler):
    def do_GET(self):
        route = urlsplit(self.path).path
        nojs = route.startswith('/nojs/')
        path = route[5:] if nojs else route
        if path not in CONTENT:
            self.send_error(404)
            return
        data = CONTENT[path]
        self.send_response(200)
        self.send_header('Content-Type', 'text/html; charset=utf-8')
        self.send_header('Content-Length', str(len(data)))
        self.send_header('Content-Security-Policy', CSP.replace("script-src 'unsafe-inline'", "script-src 'none'") if nojs else CSP)
        self.send_header('Cache-Control', 'no-store')
        self.end_headers()
        self.wfile.write(data)
        print(json.dumps({'route': route, 'ua': self.headers.get('User-Agent'), 'sha256': hashlib.sha256(data).hexdigest(), 'nojs': nojs}), flush=True)

    def log_message(self, *args):
        pass


server = ThreadingHTTPServer(('127.0.0.1', 62228), Report)
print('Final header report ready at http://127.0.0.1:62228/ja/report.html', flush=True)
try:
    server.serve_forever()
finally:
    server.server_close()
