#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
case "${1:-}" in
  provision|seed|verify)
    if [[ "${CORTEX_DISPOSABLE_ORIGIN:-}" != http://127.0.0.1:4591 ]]; then
      echo "Set CORTEX_DISPOSABLE_ORIGIN to the loopback fixture URL" >&2
      exit 2
    fi ;;
  report) cat evidence/demo.json; exit ;;
  *) echo "Expected provision, seed, verify or report" >&2; exit 2 ;;
esac
if [[ $1 == provision ]]; then
  bash scripts/fixture.sh demo
  exit
fi
cargo build --locked
python3 scripts/demo.py "$1"
