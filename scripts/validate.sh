#!/usr/bin/env bash
# Fixed validation command: engineering checks, then release gates. Any failure fails the command,
# and CI deploys only when it succeeds. `engineering` or `gates` runs one half for development.
set -euo pipefail
cd "$(dirname "$0")/.."

engineering() {
  cargo fmt --all --check
  cargo clippy --workspace --all-targets --all-features -- -D warnings
  cargo test --workspace --all-features
  cargo build --workspace --release
  cargo package --workspace --allow-dirty
  RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
  ! grep -rnE '\bunsafe\b' crates/*/src
  cargo audit
  cargo run -q -p bs-wasm --example contract | diff - web/src/contract.sample.json
  for svg in docs/assets/*.svg; do xmllint --noout "$svg"; done
  cd web
  npm ci
  npm run wasm
  npm run typecheck
  npm run lint
  npm test
  npm run build
  npm audit --omit=dev
  npx playwright test
  cd ..
  python3 -I scripts/inventory.py
}

gates() {
  python3 -I scripts/gates.py
}

case "${1:-all}" in
  engineering) engineering ;;
  gates) gates ;;
  all) engineering; gates ;;
  *) echo "usage: validate.sh [engineering|gates|all]" >&2; exit 2 ;;
esac
