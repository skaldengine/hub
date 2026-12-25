import hashlib
import json
import sys
from functools import partial
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path


class Release(BaseHTTPRequestHandler):
    def __init__(self, package, port, *more):
        self.package, self.host = package, f"http://127.0.0.1:{port}"
        super().__init__(*more)

    def total(self):
        spoiled = (self.package.parent / "spoil").exists()
        return "0" * 64 if spoiled else hashlib.sha256(self.package.read_bytes()).hexdigest()

    def latest(self):
        name, size = self.package.name, self.package.stat().st_size
        assets = [
            {"name": name, "size": size, "browser_download_url": f"{self.host}/{name}"},
            {"name": "SHA256SUMS", "size": 99, "browser_download_url": f"{self.host}/SHA256SUMS"},
        ]
        return json.dumps({"tag_name": "v9.0.0", "html_url": "https://example.org", "assets": assets}).encode()

    def do_GET(self):
        answers = {
            "/repos/skaldengine/hub/releases/latest": self.latest,
            "/SHA256SUMS": lambda: f"{self.total()} *{self.package.name}\n".encode(),
            f"/{self.package.name}": self.package.read_bytes,
        }
        answer = answers.get(self.path)
        body = answer() if answer else b"nothing here"
        self.send_response(200 if answer else 404)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


def main():
    package, port = Path(sys.argv[1]), int(sys.argv[2])
    HTTPServer(("127.0.0.1", port), partial(Release, package, port)).serve_forever()


main()
