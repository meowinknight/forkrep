#!/usr/bin/env sh
# Builds jaxe. For Git Bash (or any shell with cargo on Windows). Same as Build.bat.
#
#   ./Build.sh            release build            -> target/release/jaxe.exe
#   ./Build.sh diag       diagnostics build        -> target/diag/jaxe.exe
#   ./Build.sh all        both
#   ./Build.sh test       the tests (jaxe-keys and the other platform-independent crates)
#   ./Build.sh run        release build, then starts it
set -eu
cd "$(dirname "$0")"

if ! command -v cargo >/dev/null 2>&1; then
    echo "cargo was not found. Install Rust (https://rustup.rs) and the MSVC build tools first." >&2
    exit 1
fi

release() { cargo build --locked --release -p jaxe; }
diag() { cargo build --locked --profile diag -p jaxe --features diagnostics; }

case "${1:-release}" in
    release) release ;;
    diag) diag ;;
    all) release; diag ;;
    test) cargo test --locked -p jaxe-keys -p jaxe-shader ;;
    run) release; exec ./target/release/jaxe.exe ;;
    *) sed -n '2,9p' "$0" | sed 's/^# \{0,1\}//'; exit 1 ;;
esac
