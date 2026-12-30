#!/usr/bin/env bash
# Fixed validation command. `engineering` must pass to deploy; `gates` reports publication eligibility.
# With no argument both run and any failure fails the command.
set -euo pipefail
cd "$(dirname "$0")/.."

engineering() {
  cargo fmt --all --check
  cargo clippy --workspace --all-targets --all-features -- -D warnings
  cargo test --workspace --all-features
  cargo build --workspace --release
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
  local failed=0
  cargo run -q --release -p bs-eval || { echo "GATE FAILED: held-out threshold (see docs/preregistration.md)"; failed=1; }
  echo "GATE FAILED: no qualifying same-week frontier method"; failed=1
  echo "GATE FAILED: qualifying integrations are 1/3 enterprise and 2/3 Ruvnet"
  python3 -I scripts/inventory.py --strict || failed=1
  return $failed
}

case "${1:-all}" in
  engineering) engineering ;;
  gates) gates ;;
  all) engineering; gates ;;
  *) echo "usage: validate.sh [engineering|gates|all]" >&2; exit 2 ;;
esac
