#!/usr/bin/env sh
# Builds jaxe. For Git Bash (or any shell with cargo on Windows). Same as Build.bat.
#
#   ./Build.sh            release build            -> target/release/jaxe.exe
#   ./Build.sh diag       diagnostics build        -> target/diag/jaxe.exe
#   ./Build.sh all        both
#   ./Build.sh test       the tests (jaxe-keys and the other platform-independent crates)
#   ./Build.sh run EXE    release build, then plays: EXE is your own copy's game executable
#   ./Build.sh launcher   the GUI launcher (needs the .NET 8 SDK) -> dist/launcher
#
# jaxe.exe itself is a command-line tool: started alone (double-click) it only prints its help and closes.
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
    run)
        [ $# -ge 2 ] || { echo "usage: ./Build.sh run EXE" >&2; exit 1; }
        release
        exec powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/play.ps1 -Exe "$2" -Build release
        ;;
    launcher) dotnet publish tools/launcher/JaxeLauncher.csproj -c Release -r win-x64 -o dist/launcher ;;
    *) sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'; exit 1 ;;
esac
