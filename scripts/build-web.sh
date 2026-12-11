#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
cargo build --locked --release --target wasm32-unknown-unknown --target-dir target

mkdir -p dist
cp -- web/index.html web/host.js target/wasm32-unknown-unknown/release/bloco-leve.wasm dist/
