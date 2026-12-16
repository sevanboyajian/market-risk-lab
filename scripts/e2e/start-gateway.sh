#!/bin/bash
cd "$(dirname "$0")/../../services/ai-gateway"
export WRANGLER_SEND_METRICS=false
nohup npx wrangler dev --local --ip 127.0.0.1 --port 8787 > "${TMPDIR:-/tmp}/mrl-gateway-dev.log" 2>&1 &
for i in $(seq 1 60); do curl -s 127.0.0.1:8787/v1/health >/dev/null && exit 0; sleep 1; done
echo "gateway did not start"; exit 1
