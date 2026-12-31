#!/bin/sh
# Build the browser frontend and serve it locally.
#
# Usage: ./scripts/serve-rvemu-web.sh [port]
# Then open http://localhost:8000/ in a browser.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
PORT=${1:-${PORT:-8000}}
cd "$ROOT"

"$ROOT/scripts/build-rvemu-web.sh" >&2
echo "Serving riscvrogue at http://localhost:$PORT/ (Ctrl-C to stop)" >&2
exec python3 -m http.server "$PORT" --directory "$ROOT/web"
