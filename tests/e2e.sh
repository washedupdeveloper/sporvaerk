#!/usr/bin/env bash
# Boots the packaged launcher on a fresh state dir, runs the end-to-end scenario script, then
# stops the launcher with SIGTERM and asserts no process it started survived.
#
# Args: LAUNCHER PYTHON E2E_SCRIPT FIXTURE
set -euo pipefail

LAUNCHER="$1"
PY="$2"
E2E="$3"
FIXTURE="$4"
PORT=3900

WORK="$(mktemp -d)"
DATA="$WORK/data"
LOG="$WORK/launcher.log"

"$LAUNCHER" --data-dir "$DATA" --port "$PORT" >"$LOG" 2>&1 &
LPID=$!

stop_launcher() {
  if kill -0 "$LPID" 2>/dev/null; then
    kill -TERM "$LPID" 2>/dev/null || true
    wait "$LPID" 2>/dev/null || true
  fi
}
trap 'stop_launcher' EXIT

ready=0
# The launcher prints "serving http://…" only after all three ports (nginx, uvicorn, Next)
# are open, so that line is the readiness signal; probing nginx alone races the backend's import.
for _ in $(seq 1 900); do
  if ! kill -0 "$LPID" 2>/dev/null; then
    echo "FAIL launcher exited during startup"
    cat "$LOG"
    exit 1
  fi
  if grep -q 'serving http://127.0.0.1' "$LOG" 2>/dev/null; then
    ready=1
    break
  fi
  sleep 0.2
done
if [ "$ready" -ne 1 ]; then
  echo "FAIL launcher did not report serving within 180s"
  cat "$LOG"
  exit 1
fi

rc=0
if "$PY" "$E2E" "$DATA" "http://127.0.0.1:$PORT" "$FIXTURE"; then
  rc=0
else
  rc=$?
fi

if [ "$rc" -ne 0 ]; then
  echo "--- launcher log (tail)"
  tail -60 "$LOG" || true
fi

stop_launcher
trap - EXIT

leftover=0
for _ in $(seq 1 25); do
  if ps -eo args | grep -E 'uvicorn app\.main|server\.js|nginx: master' | grep -v grep | grep -q .; then
    leftover=1
    sleep 0.2
    continue
  fi
  leftover=0
  break
done
if [ "$leftover" -ne 0 ]; then
  echo "FAIL children survived the launcher"
  ps -eo pid,args | grep -E 'uvicorn|server\.js|nginx' | grep -v grep || true
  exit 1
fi
echo "PASS no children survive the launcher"

# --host: the default config says 127.0.0.1, and --host 0.0.0.0 writes 0.0.0.0 into nginx and
# still answers on loopback (0.0.0.0 includes it). The sandbox has no other interface to dial,
# so the proof is the generated config, the serving line and the loopback probe.
grep -q "listen 127.0.0.1:$PORT;" "$DATA/nginx/nginx.conf" || {
  echo "FAIL default nginx config is not loopback-only"
  grep listen "$DATA/nginx/nginx.conf"
  exit 1
}
echo "PASS default nginx listens on 127.0.0.1 only"

LAN_PORT=$((PORT + 1))
LAN_LOG="$WORK/launcher-lan.log"
"$LAUNCHER" --data-dir "$DATA" --port "$LAN_PORT" --host 0.0.0.0 >"$LAN_LOG" 2>&1 &
LPID=$!
lan_ready=0
for _ in $(seq 1 900); do
  if ! kill -0 "$LPID" 2>/dev/null; then
    echo "FAIL launcher exited during the --host 0.0.0.0 startup"
    cat "$LAN_LOG"
    exit 1
  fi
  if grep -q "serving http://0.0.0.0:$LAN_PORT" "$LAN_LOG" 2>/dev/null; then
    lan_ready=1
    break
  fi
  sleep 0.2
done
if [ "$lan_ready" -ne 1 ]; then
  echo "FAIL --host 0.0.0.0 did not report serving within 180s"
  cat "$LAN_LOG"
  exit 1
fi
if ! grep -q "listen 0.0.0.0:$LAN_PORT;" "$DATA/nginx/nginx.conf"; then
  echo "FAIL nginx config does not listen on 0.0.0.0"
  grep listen "$DATA/nginx/nginx.conf"
  exit 1
fi
if ! "$PY" -c 'import sys, urllib.request; urllib.request.urlopen(sys.argv[1], timeout=5)' \
    "http://127.0.0.1:$LAN_PORT/health"; then
  echo "FAIL /health did not answer on loopback with --host 0.0.0.0"
  cat "$LAN_LOG"
  exit 1
fi
stop_launcher
trap - EXIT
sleep 1
if ps -eo args | grep -E 'uvicorn app\.main|server\.js|nginx: master' | grep -v grep | grep -q .; then
  echo "FAIL children survived the --host 0.0.0.0 launcher"
  ps -eo pid,args | grep -E 'uvicorn|server\.js|nginx' | grep -v grep || true
  exit 1
fi
echo "PASS --host 0.0.0.0 binds nginx on every interface, /health answers on loopback, nothing survives it"

exit "$rc"
