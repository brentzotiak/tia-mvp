#!/bin/bash
set -euo pipefail
. "$HOME/.cargo/env"
cd /mnt/c/Users/brent/Projects/tia-mvp
cargo test -p kip-wasm --lib modules::gospel::tests modules::orchestrator::tests -- --test-threads=8
