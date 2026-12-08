#!/usr/bin/env python3
"""Serve only report pages on loopback, with real browser restriction controls."""
import argparse
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
from urllib.parse import urlsplit

CSP = "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; font-src data:; connect-src 'none'; base-uri 'none'; frame-src 'none'; object-src 'none'"
PASTE = b'<!doctype html><meta charset="utf-8"><title>Owned copy verification</title><label>Owned copy verification<textarea aria-label="Owned copy verification"></textarea></label>'


def pages(root):
    if root.is_symlink() or not root.is_dir():
        raise ValueError('Use a regular generated reports directory')
    result = {}
    for lang in ('en', 'ja'):
        directory = root / lang
        if directory.is_symlink():
            raise ValueError('Linked report directories are forbidden')
        for name in ('report.html', 'report.rules.html', 'report.md'):
            path = directory / name
            if path.is_symlink() or not path.is_file():
                raise ValueError(f'Missing or linked report: {lang}/{name}')
            data = path.read_bytes()
            result[f'/{lang}/{name}'] = data
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reports', type=Path, required=True)
    parser.add_argument('--port', type=int, default=8765)
    args = parser.parse_args()
    content = pages(args.reports)

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            path = urlsplit(self.path).path
            denied = path.startswith('/denied/')
            sandboxed = path.startswith('/sandbox/')
            route = path[len('/denied'):] if denied else path[len('/sandbox'):] if sandboxed else path
            data = PASTE if route == '/clipboard-check.html' else content.get(route)
            if data is None:
                self.send_error(404)
                return
            self.send_response(200)
            self.send_header('Content-Type', 'text/markdown; charset=utf-8' if route.endswith('.md') else 'text/html; charset=utf-8')
            self.send_header('Content-Length', str(len(data)))
            self.send_header('Content-Security-Policy', CSP + ('; sandbox allow-scripts' if sandboxed else ''))
            self.send_header('Cache-Control', 'no-store')
            if denied:
                self.send_header('Permissions-Policy', 'clipboard-write=(), clipboard-read=()')
            self.end_headers()
            self.wfile.write(data)
            print(json.dumps({'route': path, 'user_agent': self.headers.get('User-Agent'),
                              'bytes': len(data), 'sha256': hashlib.sha256(data).hexdigest(),
                              'clipboard_policy_denied': denied, 'sandboxed': sandboxed}), flush=True)

        def log_message(self, *args):
            pass

    server = ThreadingHTTPServer(('127.0.0.1', args.port), Handler)
    print(f'Report server ready: http://127.0.0.1:{args.port}/en/report.html', flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()


if __name__ == '__main__':
    main()
