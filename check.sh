#!/bin/sh

#: Checks formatting, compilation, linting, documentation, and tests.

set -eu

export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }-D warnings"
export RUSTDOCFLAGS="${RUSTDOCFLAGS:+$RUSTDOCFLAGS }-D warnings"

./format.sh --check
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo doc --no-deps
cargo test
