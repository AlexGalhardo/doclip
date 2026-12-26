#!/usr/bin/env bash
# The checks of CI for one machine, one crate at a time. Stops at the first failure.
# Usage: scripts/verify.sh [web|desktop|mobile]
set -euo pipefail
cd "$(dirname "$0")/.."

run() {
    local folder=$1
    shift
    printf '\n==> %s: %s\n' "$folder" "$*"
    (cd "$folder" && "$@")
}

check_crate() {
    # The web binary embeds the bundle, so without it the crate does not compile.
    if [ "$1" = web ]; then
        run web bun install --frozen-lockfile
        run web bun run typecheck
        run web bun run test
        run web bun run build
    fi
    run "$1" cargo fmt --check
    run "$1" cargo clippy --locked -j 1 --all-targets -- -D warnings
    run "$1" cargo test --locked -j 1
}

case "${1:-all}" in
    all)
        for crate in web desktop mobile; do check_crate "$crate"; done
        ;;
    web | desktop | mobile) check_crate "$1" ;;
    *)
        echo "Usage: scripts/verify.sh [web|desktop|mobile]" >&2
        exit 2
        ;;
esac
printf '\nAll checks passed.\n'
