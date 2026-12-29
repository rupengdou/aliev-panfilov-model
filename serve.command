# To build app: trunk build --release
#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

if [[ ! -d dist ]]; then
    echo "Error: dist/ directory not found in $(pwd)"
    exit 1
fi

PORT=8000
while lsof -iTCP:"$PORT" -sTCP:LISTEN -t >/dev/null 2>&1; do
    PORT=$((PORT + 1))
done

URL="http://localhost:${PORT}"
LAN_IP=$(ipconfig getifaddr en0 2>/dev/null || ipconfig getifaddr en1 2>/dev/null || true)
echo "Serving dist/ at ${URL}"
if [[ -n "$LAN_IP" ]]; then
    echo "Local network: http://${LAN_IP}:${PORT}"
fi
echo "(press Ctrl+C to stop)"

/usr/bin/python3 -m http.server "$PORT" --directory dist >/dev/null 2>&1 &
SERVER_PID=$!
trap 'kill "$SERVER_PID" 2>/dev/null || true' EXIT INT TERM

# Wait briefly until the server accepts connections
for _ in {1..20}; do
    if lsof -iTCP:"$PORT" -sTCP:LISTEN -t >/dev/null 2>&1; then
        break
    fi
    sleep 0.1
done

open "$URL"
wait "$SERVER_PID"
