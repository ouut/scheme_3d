#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PROJECT_DIR="${1:-examples/engine_2d}"
OUT_DIR="${2:-$ROOT_DIR/dist/wasm}"
PROFILE="${SCHEME3D_WASM_PROFILE:-release}"

if ! rustup target list --installed | grep -q '^wasm32-unknown-unknown$'; then
  echo "[scheme_3d] Installing Rust target wasm32-unknown-unknown..."
  rustup target add wasm32-unknown-unknown
fi

echo "[scheme_3d] Building WASM bundle for project: ${PROJECT_DIR} (profile: ${PROFILE})"
if [[ "$PROFILE" == "release" ]]; then
  SCHEME3D_WASM_PROJECT="$PROJECT_DIR" cargo build --release --target wasm32-unknown-unknown --manifest-path "$ROOT_DIR/Cargo.toml"
  WASM_BIN="$ROOT_DIR/target/wasm32-unknown-unknown/release/scheme_3d.wasm"
else
  SCHEME3D_WASM_PROJECT="$PROJECT_DIR" cargo build --target wasm32-unknown-unknown --manifest-path "$ROOT_DIR/Cargo.toml"
  WASM_BIN="$ROOT_DIR/target/wasm32-unknown-unknown/debug/scheme_3d.wasm"
fi

mkdir -p "$OUT_DIR"
cp "$WASM_BIN" "$OUT_DIR/scheme_3d.wasm"
cp "$ROOT_DIR/web/index.html" "$OUT_DIR/index.html"
cp "$ROOT_DIR/web/mq_js_bundle.js" "$OUT_DIR/mq_js_bundle.js"
cp "$ROOT_DIR/web/wbindgen_shim.js" "$OUT_DIR/wbindgen_shim.js"

echo "[scheme_3d] WASM bundle ready in: ${OUT_DIR}"
ls -lh "$OUT_DIR"
echo ""
echo "Serve locally with:"
echo "  python3 -m http.server 8080 --directory \"${OUT_DIR}\""
