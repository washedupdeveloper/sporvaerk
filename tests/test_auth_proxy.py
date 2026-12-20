"""The loopback auth proxy used for keyed bench-assistant runs (scripts/auth-proxy.py).

Spawns the proxy against a stub OpenAI-compatible upstream on loopback and checks:
- the upstream receives `Authorization: Bearer <key>` (a client-supplied header is replaced),
- the request path and body are forwarded unchanged, /v1 is not doubled,
- an SSE response streams back chunk by chunk intact,
- the key never appears in the proxy's own log output,
- a missing key stops the proxy at startup.
"""

from __future__ import annotations

import http.client
import os
import socket
import subprocess
import sys
import threading
import time
import urllib.error
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PROXY = ROOT / "scripts" / "auth-proxy.py"


class Upstream(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.0"
    seen: dict = {}

    def do_POST(self) -> None:  # noqa: N802
        n = int(self.headers.get("Content-Length") or 0)
        Upstream.seen["auth"] = self.headers.get("Authorization")
        Upstream.seen["path"] = self.path
        Upstream.seen["body"] = self.rfile.read(n)
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.end_headers()
        for i in range(4):
            self.wfile.write(f"data: chunk-{i}\n\n".encode())
            self.wfile.flush()
            time.sleep(0.02)

    def do_GET(self) -> None:  # noqa: N802
        Upstream.seen["auth"] = self.headers.get("Authorization")
        Upstream.seen["get_path"] = self.path
        body = b'{"object":"list","data":[{"id":"m"}]}'
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, fmt: str, *args: object) -> None:
        pass


def free_port() -> int:
    s = socket.socket()
    s.bind(("127.0.0.1", 0))
    port = s.getsockname()[1]
    s.close()
    return port


def wait_port(port: int, timeout: float = 10.0) -> None:
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        try:
            with socket.create_connection(("127.0.0.1", port), timeout=0.5):
                return
        except OSError:
            time.sleep(0.1)
    raise TimeoutError(f"proxy did not listen on {port}")


def test_proxy_adds_the_bearer_key_and_streams_sse() -> None:
    upstream = ThreadingHTTPServer(("127.0.0.1", 0), Upstream)
    up_port = upstream.server_address[1]
    threading.Thread(target=upstream.serve_forever, daemon=True).start()

    port = free_port()
    env = dict(os.environ)
    env["TEST_PROXY_KEY"] = "testkey-0123456789"
    proc = subprocess.Popen(
        [sys.executable, str(PROXY), "--upstream", f"http://127.0.0.1:{up_port}", "--key-env", "TEST_PROXY_KEY", "--port", str(port)],
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        text=True,
    )
    try:
        wait_port(port)

        # POST: the client sends a wrong key; the proxy must replace it
        conn = http.client.HTTPConnection("127.0.0.1", port, timeout=10)
        body = b'{"model":"m","messages":[{"role":"user","content":"hi"}]}'
        conn.request("POST", "/v1/chat/completions", body=body, headers={"Authorization": "Bearer client-wrong", "Content-Type": "application/json"})
        resp = conn.getresponse()
        streamed = resp.read().decode()
        conn.close()

        assert resp.status == 200
        assert Upstream.seen["auth"] == "Bearer testkey-0123456789"
        assert Upstream.seen["path"] == "/v1/chat/completions"  # no doubled /v1
        assert Upstream.seen["body"] == body
        assert streamed == "data: chunk-0\n\ndata: chunk-1\n\ndata: chunk-2\n\ndata: chunk-3\n\n"

        # GET passes through too (model discovery)
        with urllib.request.urlopen(f"http://127.0.0.1:{port}/v1/models", timeout=10) as r:
            doc = r.read().decode()
        assert r.status == 200 and '"m"' in doc
        assert Upstream.seen["get_path"] == "/v1/models"
    finally:
        proc.terminate()
        try:
            _, err = proc.communicate(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill()
            _, err = proc.communicate()
        upstream.shutdown()

    # the key is never written to the proxy's logs
    assert "testkey-0123456789" not in (err or "")


def test_proxy_refuses_to_start_without_a_key() -> None:
    env = {k: v for k, v in os.environ.items() if k != "TEST_PROXY_KEY"}
    r = subprocess.run(
        [sys.executable, str(PROXY), "--upstream", "https://example.invalid", "--key-env", "TEST_PROXY_KEY", "--port", str(free_port())],
        env=env,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert r.returncode != 0
    assert "no key" in (r.stderr + r.stdout)


def test_proxy_reads_the_key_from_an_env_file(tmp_path: Path) -> None:
    envfile = tmp_path / ".env"
    envfile.write_text('# comment\nOTHER=1\nTEST_PROXY_KEY="from-file"\n')
    upstream = ThreadingHTTPServer(("127.0.0.1", 0), Upstream)
    up_port = upstream.server_address[1]
    threading.Thread(target=upstream.serve_forever, daemon=True).start()
    port = free_port()
    env = {k: v for k, v in os.environ.items() if k != "TEST_PROXY_KEY"}
    proc = subprocess.Popen(
        [sys.executable, str(PROXY), "--upstream", f"http://127.0.0.1:{up_port}", "--key-env", "TEST_PROXY_KEY", "--env-file", str(envfile), "--port", str(port)],
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    try:
        wait_port(port)
        conn = http.client.HTTPConnection("127.0.0.1", port, timeout=10)
        conn.request("POST", "/v1/chat/completions", body=b"{}", headers={"Content-Type": "application/json"})
        resp = conn.getresponse()
        resp.read()
        conn.close()
        assert Upstream.seen["auth"] == "Bearer from-file"
    finally:
        proc.terminate()
        proc.wait(timeout=5)
        upstream.shutdown()
