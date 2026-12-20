#!/usr/bin/env python3
"""MCP smoke test for `solidcraft-cli mcp --headless` over stdio.

Speaks JSON-RPC 2.0 (one JSON object per line) directly: initialize, the initialized
notification, then tools/list. Prints `TOOLS: <name>` per tool and exits 0 only when every
expected default tool is listed. Stdlib only, so the sandbox check needs no python packages.

Usage: solidcraft_probe.py <path-to-solidcraft-cli> [--expect name ...] [--list-only]
"""

from __future__ import annotations

import json
import os
import select
import subprocess
import sys
import time

PROTOCOL = "2025-06-18"
EXPECTED = [
    "find_commands",
    "call_command",
    "batch",
    "measure",
    "inspect_design",
]
TIMEOUT_S = 60.0


def read_message(proc: subprocess.Popen, deadline: float) -> dict | None:
    """Read one JSON-RPC message (one line) from stdout, or None on timeout/EOF."""
    buf = b""
    while True:
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            return None
        ready, _, _ = select.select([proc.stdout], [], [], min(remaining, 1.0))
        if not ready:
            if proc.poll() is not None:
                return None
            continue
        chunk = proc.stdout.readline()
        if not chunk:
            return None
        buf += chunk
        line = buf.strip()
        if line:
            try:
                return json.loads(line.decode("utf-8", "replace"))
            except json.JSONDecodeError:
                buf = b""
                continue


def send(proc: subprocess.Popen, msg: dict) -> None:
    proc.stdin.write((json.dumps(msg) + "\n").encode("utf-8"))
    proc.stdin.flush()


def main(argv: list[str]) -> int:
    if len(argv) < 2:
        print(__doc__, file=sys.stderr)
        return 2
    cli = argv[1]
    expected = EXPECTED[:]
    list_only = "--list-only" in argv
    if "--expect" in argv:
        i = argv.index("--expect")
        expected = argv[i + 1 :]

    env = dict(os.environ)
    env["DO_NOT_TRACK"] = "1"
    env["SOLIDCRAFT_NO_TELEMETRY"] = "1"
    env["SOLIDCRAFT_UPDATE_CHECK"] = "0"

    proc = subprocess.Popen(
        [cli, "mcp", "--headless"],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        env=env,
        text=False,
        bufsize=0,
    )
    try:
        deadline = time.monotonic() + TIMEOUT_S
        send(
            proc,
            {
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {
                    "protocolVersion": PROTOCOL,
                    "capabilities": {},
                    "clientInfo": {"name": "sporvaerk-probe", "version": "1"},
                },
            },
        )
        init = None
        while time.monotonic() < deadline:
            msg = read_message(proc, deadline)
            if msg is None:
                break
            if msg.get("id") == 1:
                init = msg
                break
        if init is None or "error" in init:
            err = proc.stderr.read1(4096).decode("utf-8", "replace") if proc.stderr else ""
            print(f"FAIL initialize: {init!r} stderr={err[:500]}", file=sys.stderr)
            return 1
        server = (init.get("result") or {}).get("serverInfo") or {}
        print(f"SERVER: {server.get('name')} {server.get('version')} protocol={(init.get('result') or {}).get('protocolVersion')}")

        send(proc, {"jsonrpc": "2.0", "method": "notifications/initialized"})
        send(proc, {"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}})

        tools: list[str] = []
        deadline = time.monotonic() + TIMEOUT_S
        while time.monotonic() < deadline:
            msg = read_message(proc, deadline)
            if msg is None:
                break
            if msg.get("id") == 2:
                for t in (msg.get("result") or {}).get("tools") or []:
                    tools.append(t.get("name", "?"))
                break
        if not tools:
            print("FAIL tools/list returned no tools", file=sys.stderr)
            return 1
        for name in tools:
            print(f"TOOL: {name}")
        print(f"TOOLS: {len(tools)}")
        missing = [n for n in expected if n not in tools]
        if missing and not list_only:
            print(f"FAIL missing expected tools: {missing}", file=sys.stderr)
            return 1
        print("PASS mcp handshake and tool list")
        return 0
    finally:
        try:
            proc.stdin.close()
        except Exception:
            pass
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill()


if __name__ == "__main__":
    sys.exit(main(sys.argv))
