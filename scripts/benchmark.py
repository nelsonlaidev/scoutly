"""Measure the release CLI against a deterministic loopback site on macOS or Linux."""

import json
import re
import subprocess
import sys
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from time import perf_counter

BINARY = Path(__file__).resolve().parents[1] / "target/release/scoutly"


class BenchmarkSite(ThreadingHTTPServer):
    request_queue_size = 128

    def __init__(self, pages):
        self.requests = []
        self.links = "".join(f'<a href="/{i}">{i}</a>' for i in range(1, pages))
        super().__init__(("127.0.0.1", 0), BenchmarkRequest)


class BenchmarkRequest(BaseHTTPRequestHandler):
    def do_GET(self):
        self.server.requests.append(self.path)
        if self.path == "/shared.png":
            body = b"fixture"
            media = "image/png"
        else:
            links = self.server.links if self.path == "/" else ""
            body = (
                f'<title>Page {self.path}</title><meta name="description" content="Fixture">'
                f'<h1>Page</h1>{links}<img src="/shared.png" alt="Logo">'
            ).encode()
            media = "text/html"
        self.send_response(200)
        self.send_header("Content-Type", media)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


if __name__ == "__main__":
    mac = sys.platform == "darwin"
    print("pages,concurrency,run,requests,seconds,peak_rss_mib")
    for pages in (100, 500):
        with BenchmarkSite(pages) as site:
            threading.Thread(target=site.serve_forever, daemon=True).start()
            for concurrency in (1, 10):
                for run in range(1, 4):
                    site.requests.clear()
                    start = perf_counter()
                    result = subprocess.run(
                        [
                            "/usr/bin/time", "-l" if mac else "-v", BINARY,
                            f"http://127.0.0.1:{site.server_port}/",
                            "--no-config", "--no-sitemaps", "--no-respect-robots",
                            "--format=json", "--progress=never",
                            f"--max-pages={pages}", f"--concurrency={concurrency}",
                        ],
                        capture_output=True, text=True, check=True, env={"LC_ALL": "C"},
                    )
                    elapsed = perf_counter() - start
                    summary = json.loads(result.stdout)["summary"]
                    assert summary["pages"] == pages and summary["issues"]["total"] == 0
                    assert len(site.requests) == 2 * pages
                    assert site.requests.count("/shared.png") == 1
                    pattern = (r"(\d+)\s+maximum resident set size" if mac else
                               r"Maximum resident set size \(kbytes\):\s+(\d+)")
                    peak = int(re.search(pattern, result.stderr).group(1))
                    mib = peak / (1024 ** 2 if mac else 1024)
                    print(f"{pages},{concurrency},{run},{len(site.requests)},{elapsed:.3f},{mib:.1f}", flush=True)
            site.shutdown()
