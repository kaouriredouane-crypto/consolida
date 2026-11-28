#!/usr/bin/env bash
# Builds consolida-core to WebAssembly for the browser demo mode (MockBackend).
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build -p consolida-core --target wasm32-unknown-unknown --profile wasm
wasm-bindgen --target web --out-dir web/src/wasm/pkg --out-name consolida_core \
  target/wasm32-unknown-unknown/wasm/consolida_core.wasm
echo "WASM ready in web/src/wasm/pkg"
