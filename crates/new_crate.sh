#!/bin/bash


cargo-bazel() {
  cargo new "$@" || return
  local dir="${!#}"
  cat << EOF > "$dir/BUILD.bazel"
load("@rules_rust//rust:defs.bzl", "rust_binary")

rust_binary(
    name = "$1",
    srcs = ["src/main.rs"],
    deps = [],
)
EOF
}

cargo-bazel "$@"