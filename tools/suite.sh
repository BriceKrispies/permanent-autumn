#!/bin/sh
# The routine test suite: release build, two jobs, a hard stop at two minutes of running. tools/suite.sh [filter]
root="$(cd "$(dirname "$0")/.." && pwd -W 2>/dev/null || pwd)"; export CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2
set -- "$@"; cargo test --release --workspace --manifest-path "$root/Cargo.toml" --no-run 2>&1 | grep -E "^(error|warning: unused)" -A7; mkdir -p "$root/tmp"
timeout 120 cargo test --release --workspace --no-fail-fast --manifest-path "$root/Cargo.toml" -- "$@" > "$root/tmp/suite.txt" 2>&1; code=$?
grep -E "^test .*FAILED|^test result|panicked at|^error" -A1 "$root/tmp/suite.txt" | cut -c1-300; echo "exit $code"; exit $code
