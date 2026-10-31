#!/bin/bash
# Run the Repo Manager application
# Uses release build for best performance

cd "$(dirname "$0")"

if [ ! -f target/release/repo-manager ]; then
    echo "Building release version..."
    cargo build --release
fi

exec ./target/release/repo-manager "$@"
