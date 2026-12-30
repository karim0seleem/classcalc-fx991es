#!/bin/sh
# Makes react/classcalc.wasm again after a change in core/ (rustup target add wasm32-unknown-unknown)
set -e
cd "$(dirname "$0")/.."
cargo build --profile web --target wasm32-unknown-unknown -p classcalc-es-web
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/web/classcalc_es_web.wasm" web/react/classcalc.wasm
