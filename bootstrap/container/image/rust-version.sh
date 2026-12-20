#!/usr/bin/env sh
# Read the rust-toolchain record before Rust is available.
set -eu
awk -F'"' '
  /^\[\[records\]\]/ { rust = 0 }
  /^id *=/ { rust = ($2 == "rust-toolchain") }
  rust && /^version *=/ { version = $2; count++ }
  END {
    if (count != 1 || version !~ /^[0-9]+\.[0-9]+\.[0-9]+$/) exit 1
    print version
  }
' "$1"
