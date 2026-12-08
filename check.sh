#!/bin/sh

#: Checks formatting, compilation, linting, documentation, and tests.

set -eu
cd "$(dirname "$0")"

export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }-D warnings"
export RUSTDOCFLAGS="${RUSTDOCFLAGS:+$RUSTDOCFLAGS }-D warnings"

./format.sh --check
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo doc --no-deps
./test.sh
