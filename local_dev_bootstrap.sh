#!/bin/bash

if ! command -v curl >/dev/null 2>&1; then
    sudo apt update && sudo apt install curl -y
fi
if ! dpkg -s build-essential &> /dev/null; then
    sudo apt update && sudo apt install build-essential -y
fi
if ! command -v bazel >/dev/null 2>&1; then
    curl -fLo bazelisk https://github.com/bazelbuild/bazelisk/releases/latest/download/bazelisk-linux-amd64 && chmod +x bazelisk && sudo mv bazelisk /usr/local/bin/bazel
fi
if ! command -v rustc >/dev/null 2>&1; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
fi
if ! command -v cargo >/dev/null 2>&1; then
    source "$HOME/.cargo/env"
fi
