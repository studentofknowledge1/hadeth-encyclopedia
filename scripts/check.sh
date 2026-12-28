#!/usr/bin/env bash
# Every linter and the fast test layers. Stops at the first failure. They need no data, but a folder app/ui/dist, which is made
# empty here where the window was never built (the app's crate names it).
#   scripts/check.sh                 # all
#   scripts/check.sh rust|ui|e2e     # one part, as .github/workflows/check.yml runs them side by side
set -euo pipefail
cd "$(dirname "$0")/.."
part="${1:-all}"
case "$part" in all | rust | ui | e2e) ;; *) echo "usage: scripts/check.sh [rust|ui|e2e]" >&2; exit 2 ;; esac
runs() { [ "$part" = all ] || [ "$part" = "$1" ]; }

if runs rust; then
  echo "== rust: fmt, clippy, tests"
  mkdir -p app/ui/dist
  cargo fmt --all --check
  cargo clippy --workspace --all-targets --all-features -- -D warnings
  cargo test --workspace --all-features
fi

if ! runs ui; then
  :
elif [ -f app/ui/package.json ] && [ -d app/ui/node_modules ]; then
  echo "== ui: openapi.ts up to date, eslint, vue-tsc, vitest"
  (cd app/ui && npm run api:check && npm run lint && npm run typecheck && npm test)
else
  echo "== ui: SKIPPED (app/ui/node_modules missing)"; [ -n "${CHECK_STRICT:-}" ] && exit 1
fi

if runs e2e; then
  ROBOCOP=$( [ -x "$PWD/.venv/bin/robocop" ] && echo "$PWD/.venv/bin/robocop" || command -v robocop || true )
  if [ -n "$ROBOCOP" ]; then
    echo "== e2e: robocop"
    (cd e2e && "$ROBOCOP" check .)
  else
    echo "== e2e: SKIPPED (robocop not installed)"; [ -n "${CHECK_STRICT:-}" ] && exit 1
  fi
fi
