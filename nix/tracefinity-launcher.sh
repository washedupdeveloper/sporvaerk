# Tracefinity launcher — runs the packaged app against a state directory in the foreground.
# The TRACEFINITY_* variables are exported by the wrapper this file is embedded in.
VERSION="${TRACEFINITY_VERSION:?}"
FRONTEND="${TRACEFINITY_FRONTEND:?}"
BACKEND_SRC="${TRACEFINITY_BACKEND:?}"
PYTHON="${TRACEFINITY_PYTHON:?}"
NGINX="${TRACEFINITY_NGINX:?}"
NODE="${TRACEFINITY_NODE:?}"
MODELS="${TRACEFINITY_MODELS:?}"

DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/sporvaerk"
PORT=3000
HOST=127.0.0.1
BACKEND_PORT=8000
FRONTEND_PORT=3001
# Order matters: Tracefinity's primary/default tracer is the first id (available_tracers[0]),
# used when a trace request names none and preselected by the UI.
TRACERS="birefnet-lite,isnet"

usage() {
  cat <<EOF
sporvaerk tracefinity ${VERSION} — Tracefinity (photos to traced tool outlines) in the foreground

Usage: tracefinity [OPTION]...

Options:
  --data-dir DIR   state directory (default: \${XDG_DATA_HOME:-~/.local/share}/sporvaerk)
  --port N         port the UI is served on (default: 3000)
  --host ADDR      IPv4 address nginx binds (default: 127.0.0.1, this machine only;
                   0.0.0.0 serves every interface, for a phone on the same Wi-Fi)
  -h, --help       show this help and exit
      --version    print the version and exit

State layout under DIR:
  storage/   Tracefinity storage: tool library, photos, exports, accounts
  .u2net/    model weights seeded from the pinned derivations
  numba/     numba cache
  home/      HOME for the processes (caches, temp files)
  app/       writable copy of the Next.js server
  nginx/     generated config and temp directories

Processes started: uvicorn on 127.0.0.1:${BACKEND_PORT}, the Next.js server on 127.0.0.1:${FRONTEND_PORT},
nginx on HOST:PORT. uvicorn and Next stay on loopback whatever HOST is: nginx is the only
listener that faces the network. Ctrl-C stops all three.
EOF
}

while [ $# -gt 0 ]; do
  case "$1" in
    -h | --help)
      usage
      exit 0
      ;;
    --version)
      printf 'tracefinity %s\n' "$VERSION"
      exit 0
      ;;
    --data-dir)
      [ $# -ge 2 ] || { echo "tracefinity: --data-dir needs a value" >&2; exit 2; }
      DATA_DIR="$2"
      shift 2
      ;;
    --data-dir=*)
      DATA_DIR="${1#*=}"
      shift
      ;;
    --port)
      [ $# -ge 2 ] || { echo "tracefinity: --port needs a value" >&2; exit 2; }
      PORT="$2"
      shift 2
      ;;
    --port=*)
      PORT="${1#*=}"
      shift
      ;;
    --host)
      [ $# -ge 2 ] || { echo "tracefinity: --host needs a value" >&2; exit 2; }
      HOST="$2"
      shift 2
      ;;
    --host=*)
      HOST="${1#*=}"
      shift
      ;;
    *)
      printf 'tracefinity: unknown argument: %s\n' "$1" >&2
      printf "Run 'tracefinity --help'.\n" >&2
      exit 2
      ;;
  esac
done

case "$PORT" in
  '' | *[!0-9]*)
    echo "tracefinity: --port must be a number" >&2
    exit 2
    ;;
esac

# nginx resolves `listen` at startup, so a hostname would make the bind depend on DNS.
# An IPv4 literal is the whole surface: 127.0.0.1 (default) or 0.0.0.0 (every interface).
valid_host() {
  local addr="$1" octet
  local IFS=.
  # shellcheck disable=SC2086 # split on the IFS above, that is the point
  set -- $addr
  [ $# -eq 4 ] || return 1
  for octet in "$@"; do
    case "$octet" in '' | *[!0-9]*) return 1 ;; esac
    [ $((10#$octet)) -le 255 ] || return 1
  done
}
if ! valid_host "$HOST"; then
  echo "tracefinity: --host must be an IPv4 address, e.g. 127.0.0.1 or 0.0.0.0" >&2
  exit 2
fi

mkdir -p "$DATA_DIR"/{storage,.u2net/models,numba,home,app,nginx}
DATA_DIR="$(realpath "$DATA_DIR")"

seed_model() {
  local name="$1" src="$MODELS/$1.onnx" dir="$DATA_DIR/.u2net/models/$1" dst flat
  mkdir -p "$dir"
  dst="$dir/$name.onnx"
  if ! cmp -s "$src" "$dst" 2>/dev/null; then
    install -m 0644 "$src" "$dst"
  fi
  # The legacy flat layout rembg also resolves against.
  flat="$DATA_DIR/.u2net/$name.onnx"
  if [ ! -e "$flat" ]; then
    ln -s "$dst" "$flat"
  fi
}
for model in u2netp isnet-general-use birefnet-general-lite; do
  seed_model "$model"
done

# Next writes cache files under its own .next at run time; the store copy is read-only, so the
# server runs from a writable copy that is refreshed whenever the packaged store path changes.
if [ ! -f "$DATA_DIR/frontend.store-path" ] || [ "$(cat "$DATA_DIR/frontend.store-path")" != "$FRONTEND" ]; then
  rm -rf "$DATA_DIR/app"
  mkdir -p "$DATA_DIR/app"
  cp -r --no-preserve=mode "$FRONTEND"/. "$DATA_DIR/app/"
  printf '%s\n' "$FRONTEND" >"$DATA_DIR/frontend.store-path"
fi

mkdir -p "$DATA_DIR/nginx"/{client_body,proxy,fastcgi,uwsgi,scgi}
cat >"$DATA_DIR/nginx/nginx.conf" <<EOF
daemon off;
worker_processes 1;
pid ${DATA_DIR}/nginx/nginx.pid;
error_log stderr warn;
events { worker_connections 256; }
http {
  access_log off;
  default_type application/octet-stream;
  client_body_temp_path ${DATA_DIR}/nginx/client_body;
  proxy_temp_path ${DATA_DIR}/nginx/proxy;
  fastcgi_temp_path ${DATA_DIR}/nginx/fastcgi;
  uwsgi_temp_path ${DATA_DIR}/nginx/uwsgi;
  scgi_temp_path ${DATA_DIR}/nginx/scgi;
  server {
    listen ${HOST}:${PORT};
    client_max_body_size 25m;
    location = /health {
      proxy_pass http://127.0.0.1:${BACKEND_PORT};
      proxy_set_header Host \$host;
    }
    location /api/ {
      proxy_pass http://127.0.0.1:${BACKEND_PORT};
      proxy_read_timeout 120s;
      proxy_connect_timeout 10s;
      proxy_send_timeout 30s;
      proxy_set_header Host \$host;
      proxy_set_header X-Real-IP \$remote_addr;
    }
    location /storage/ {
      proxy_pass http://127.0.0.1:${BACKEND_PORT};
      proxy_set_header Host \$host;
    }
    location / {
      proxy_pass http://127.0.0.1:${FRONTEND_PORT};
      proxy_http_version 1.1;
      proxy_set_header Upgrade \$http_upgrade;
      proxy_set_header Connection "upgrade";
      proxy_set_header Host \$host;
    }
  }
}
EOF

export STORAGE_PATH="$DATA_DIR/storage"
export U2NET_HOME="$DATA_DIR/.u2net"
export TRANSPARENT_BACKGROUND_FILE_PATH="$DATA_DIR"
export NUMBA_CACHE_DIR="$DATA_DIR/numba"
export HOME="$DATA_DIR/home"
export TMPDIR="$DATA_DIR/home/tmp"
export TRACEFINITY_ONNX_PROVIDER=cpu
export TRACERS
# The NixOS module overrides AUTH_MODE (open = no login, single loopback user; native = login).
export AUTH_MODE="${AUTH_MODE:-native}"
export STL_GENERATION_CONCURRENCY=1
export NEXT_TELEMETRY_DISABLED=1
export PYTHONDONTWRITEBYTECODE=1
export PYTHONUNBUFFERED=1
export APP_VERSION="$VERSION"
mkdir -p "$TMPDIR"

pids=()
# shellcheck disable=SC2329 # invoked only through the EXIT trap
cleanup() {
  local pid
  for pid in "${pids[@]}"; do
    kill "$pid" 2>/dev/null || true
  done
  wait 2>/dev/null || true
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

(
  cd "$BACKEND_SRC"
  exec "$PYTHON" -m uvicorn app.main:app --host 127.0.0.1 --port "$BACKEND_PORT"
) &
pids+=($!)

(
  cd "$DATA_DIR/app"
  exec env PORT="$FRONTEND_PORT" HOSTNAME=127.0.0.1 "$NODE" server.js
) &
pids+=($!)

"$NGINX" -c "$DATA_DIR/nginx/nginx.conf" -p "$DATA_DIR/nginx" -e stderr &
pids+=($!)

ready=0
port_open() {
  (exec 3<>/dev/tcp/127.0.0.1/"$1") 2>/dev/null
}
for _ in $(seq 1 600); do
  for pid in "${pids[@]}"; do
    if ! kill -0 "$pid" 2>/dev/null; then
      printf 'tracefinity: a process exited during startup\n' >&2
      exit 1
    fi
  done
  # Backend first: uvicorn binds only after the app imported (which loads the u2netp weights
  # and the numba cache), so it is the slow one. Every port is checked before reporting ready.
  if port_open "$PORT" && port_open "$BACKEND_PORT" && port_open "$FRONTEND_PORT"; then
    ready=1
    break
  fi
  sleep 0.2
done
if [ "$ready" -ne 1 ]; then
  echo "tracefinity: the processes did not open 127.0.0.1:$PORT, $BACKEND_PORT and $FRONTEND_PORT within 120s" >&2
  exit 1
fi

if [ "$HOST" = "127.0.0.1" ]; then
  printf 'tracefinity %s serving http://127.0.0.1:%s (data: %s)\n' "$VERSION" "$PORT" "$DATA_DIR"
else
  printf 'tracefinity %s serving http://%s:%s (open http://<this machine address>:%s from another device) (data: %s)\n' \
    "$VERSION" "$HOST" "$PORT" "$PORT" "$DATA_DIR"
fi

set +e
wait -n "${pids[@]}"
status=$?
set -e
printf 'tracefinity: a process exited with status %s, stopping the rest\n' "$status" >&2
exit "$status"
