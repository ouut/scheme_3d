#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PROFILE="${SCHEME3D_SERVE_PROFILE:-release}"

if ! rustup target list --installed | grep -q '^wasm32-unknown-unknown$'; then
  echo "[scheme_3d_serve] Installing Rust target wasm32-unknown-unknown..."
  rustup target add wasm32-unknown-unknown
fi

echo "[scheme_3d_serve] Step 1/2: Building scheme_3d_web.wasm (${PROFILE})..."
if [[ "$PROFILE" == "release" ]]; then
  cargo build --release --no-default-features --target wasm32-unknown-unknown --bin scheme_3d_web --manifest-path "$ROOT_DIR/Cargo.toml"
  WASM_PATH="$ROOT_DIR/target/wasm32-unknown-unknown/release/scheme_3d_web.wasm"
else
  cargo build --no-default-features --target wasm32-unknown-unknown --bin scheme_3d_web --manifest-path "$ROOT_DIR/Cargo.toml"
  WASM_PATH="$ROOT_DIR/target/wasm32-unknown-unknown/debug/scheme_3d_web.wasm"
fi

if command -v wasm-opt >/dev/null 2>&1 && [[ "$PROFILE" == "release" ]]; then
  echo "[scheme_3d_serve] Optimizing WASM with wasm-opt -Oz..."
  OPT_WASM="${WASM_PATH%.wasm}.opt.wasm"
  wasm-opt -Oz "$WASM_PATH" -o "$OPT_WASM"
  WASM_PATH="$OPT_WASM"
fi

echo "[scheme_3d_serve] Step 2/2: Building self-contained scheme_3d_serve binary (${PROFILE})..."
if [[ "$PROFILE" == "release" ]]; then
  SCHEME3D_WEB_WASM="$WASM_PATH" cargo build --release --features serve --bin scheme_3d_serve --manifest-path "$ROOT_DIR/Cargo.toml"
  BIN_PATH="$ROOT_DIR/target/release/scheme_3d_serve"
else
  SCHEME3D_WEB_WASM="$WASM_PATH" cargo build --features serve --bin scheme_3d_serve --manifest-path "$ROOT_DIR/Cargo.toml"
  BIN_PATH="$ROOT_DIR/target/debug/scheme_3d_serve"
fi

echo "[scheme_3d_serve] Done! Binary ready at: ${BIN_PATH}"
ls -lh "$BIN_PATH"
echo ""
echo "Run with:"
echo "  \"${BIN_PATH}\" ./examples/2d_engine --port 8080"
