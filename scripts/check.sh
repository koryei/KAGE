#!/usr/bin/env bash
# Runs every quality check for KAGE in one command.
#
# The order matters: formatting is the quickest to fix, so it fails first,
# then lints, then the tests (the slowest step).
set -euo pipefail

# Always run from the repository root, so the script works from any folder.
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

echo "==> cargo fmt --all -- --check"
cargo fmt --all -- --check

echo "==> cargo clippy --workspace --all-targets -- -D warnings"
cargo clippy --workspace --all-targets -- -D warnings

echo "==> cargo test --workspace"
cargo test --workspace

echo "All checks passed."
