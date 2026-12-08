#!/bin/sh

#: Formats the source or checks formatting with --check.

set -eu
cd "$(dirname "$0")"

cargo fmt -- --config group_imports=StdExternalCrate --config imports_granularity=Crate "$@"
nixfmt "$@" flake.nix
