#!/usr/bin/env python3
"""Loopback OpenAI-compatible proxy that adds the bearer key to upstream requests.

Some clients (SolidCraft's `bench-assistant`, v0.68.0) cannot send an API key to an
OpenAI-compatible endpoint: the agent it adds through the control channel is created with
`key = false` (the app only reads keys from its OS keychain for agents the user added in the
UI), so requests go out unauthenticated. Point the client at this proxy instead:

    solidcraft-cli bench-assistant --connect 127.0.0.1:9271 \
        --base-url http://127.0.0.1:8787/v1 --model deepseek-v4.1-flash-1214 ...

The proxy forwards /v1/* to the upstream, replacing any Authorization header with
`Bearer <key>`, and streams the response (SSE responses pass through chunk by chunk). It
binds 127.0.0.1 only, logs method/path/status (never headers or the key), and reads the key
from an environment variable or from a KEY=VALUE file such as a dotenv `.env`.

Usage:
  auth-proxy.py --upstream https://api.surplusintelligence.ai \
      --key-env SURPLUS_API_KEY [--env-file ~/.env] [--port 8787]
"""

from __future__ import annotations

import argparse
import http.client
import os
import ssl
import sys
import urllib.parse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HOP_BY_HOP = {
    "connection",
    "keep-alive",
    "proxy-authenticate",
    "proxy-authorization",
    "te",
    "trailers",
    "transfer-encoding",
    "upgrade",
    "content-length",
    "accept-encoding",
}


def read_env_file(path: str) -> dict[str, str]:
    values: dict[str, str] = {}
    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            line = line.strip()
            if not line or line.startswith("#") or "=" not in line:
                continue
            k, _, v = line.partition("=")
            values[k.strip()] = v.strip().strip('"').strip("'")
    return values


def resolve_key(key_env: str, env_file: str | None) -> str:
    value = os.environ.get(key_env, "")
    if not value and env_file:
        value = read_env_file(env_file).get(key_env, "")
    if not value:
        raise SystemExit(f"auth-proxy: no key: {key_env} is empty in the environment and in {env_file or '(no --env-file)'}")
    return value


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.0"  # close-delimited response: SSE streams until upstream ends
    upstream = ""
    key = ""
    _up_target = None

    def _proxy(self, method: str) -> None:
        length = int(self.headers.get("Content-Length") or 0)
        body = self.rfile.read(length) if length else None
        target = self._up_target
        headers: dict[str, str] = {}
        for k, v in self.headers.items():
            lk = k.lower()
            if lk in HOP_BY_HOP or lk == "authorization" or lk == "host":
                continue
            headers[k] = v
        headers["Authorization"] = f"Bearer {self.key}"
        headers["Host"] = target.netloc
        if body is not None:
            headers["Content-Length"] = str(len(body))

        base_path = target.path.rstrip("/")
        path = self.path if self.path.startswith("/") else "/" + self.path
        if target.scheme == "https":
            conn: http.client.HTTPConnection = http.client.HTTPSConnection(
                target.hostname, target.port or 443, timeout=1800, context=ssl.create_default_context()
            )
        else:
            conn = http.client.HTTPConnection(target.hostname, target.port or 80, timeout=1800)
        try:
            conn.request(method, base_path + path, body=body, headers=headers)
            resp = conn.getresponse()
            self.send_response(resp.status, resp.reason)
            for k, v in resp.getheaders():
                if k.lower() in HOP_BY_HOP or k.lower() == "content-encoding":
                    continue
                self.send_header(k, v)
            self.send_header("Connection", "close")
            self.end_headers()
            while True:
                chunk = resp.read1(65536)
                if not chunk:
                    break
                self.wfile.write(chunk)
                self.wfile.flush()
            sys.stderr.write(f"auth-proxy: {method} {path} -> {resp.status}\n")
        except Exception as exc:  # noqa: BLE001 - report and close
            sys.stderr.write(f"auth-proxy: {method} {path} failed: {exc}\n")
            try:
                self.send_error(502, "upstream failed")
            except Exception:  # noqa: BLE001
                pass
        finally:
            conn.close()

    def do_GET(self) -> None:  # noqa: N802
        self._proxy("GET")

    def do_POST(self) -> None:  # noqa: N802
        self._proxy("POST")

    def log_message(self, fmt: str, *args: object) -> None:
        sys.stderr.write("auth-proxy: " + (fmt % args) + "\n")


def main(argv: list[str]) -> int:
    p = argparse.ArgumentParser(description="Loopback OpenAI-compatible proxy that adds a bearer key")
    p.add_argument("--upstream", required=True, help="upstream base URL, e.g. https://api.surplusintelligence.ai")
    p.add_argument("--key-env", default="SURPLUS_API_KEY", help="environment variable holding the key")
    p.add_argument("--env-file", default=None, help="KEY=VALUE file to read the key from if the variable is unset")
    p.add_argument("--port", type=int, default=8787, help="loopback port to listen on (default 8787)")
    p.add_argument("--bind", default="127.0.0.1", help="address to bind (loopback only by default)")
    args = p.parse_args(argv[1:])

    Handler.key = resolve_key(args.key_env, args.env_file)
    Handler.upstream = args.upstream
    Handler._up_target = urllib.parse.urlsplit(args.upstream)
    if Handler._up_target.scheme not in ("http", "https") or not Handler._up_target.hostname:
        raise SystemExit(f"auth-proxy: bad --upstream {args.upstream!r}")

    server = ThreadingHTTPServer((args.bind, args.port), Handler)
    sys.stderr.write(
        f"auth-proxy: forwarding http://{args.bind}:{args.port}/v1 -> {args.upstream}/v1 "
        f"with {args.key_env} ({len(Handler.key)} chars)\n"
    )
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
